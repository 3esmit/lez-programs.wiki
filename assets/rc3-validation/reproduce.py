"""Run the actor research fixtures from committed source in two local Git repositories."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
RESULTS = json.loads((HERE / "results.json").read_text())
PACKAGES = ("programs/amm", "programs/amm/core", "programs/token", "programs/token/core")
OLD_RUNTIME = ('git = "https://github.com/logos-blockchain/logos-execution-zone.git", '
               'rev = "616256b9c9efd2c28d4f7683b7b5d2348df7314e"')
WORKSPACE = """[workspace]
resolver = "3"
members = ["programs/amm", "programs/amm/core", "programs/token", "programs/token/core"]
[workspace.lints.rust]
[patch.crates-io]
keccak = { git = "https://github.com/logos-blockchain/sponges", rev = "3a56e99771beedf04946eab21a4a62adc2951377" }
"""


def git(repo, *args):
    return subprocess.check_output(["git", "-C", repo, *args])


def export(repo, commit, work, paths=()):
    work.mkdir()
    archive = work / "sources.tar"
    git(repo, "archive", "--format=tar", "-o", archive, commit, *paths)
    subprocess.run(["tar", "-xf", archive, "-C", work], check=True)
    archive.unlink()


def from_git(repo, commit, path):
    return git(repo, "show", f"{commit}:{path}").decode()


def install_fixture(repo, runtime, work, variant):
    commit = variant["commit"]
    paths = [f"{pkg}/{part}" for pkg in PACKAGES for part in ("Cargo.toml", "src")]
    export(repo, commit, work, paths)
    (work / "Cargo.toml").write_text(WORKSPACE)
    shutil.copyfile(HERE / "fixture.lock", work / "Cargo.lock")
    for pkg in PACKAGES:
        manifest = work / pkg / "Cargo.toml"
        text = manifest.read_text()
        if OLD_RUNTIME not in text:
            raise ValueError(f"Missing historical runtime pin in {pkg}")
        new_path = os.path.relpath(runtime / "lee/state_machine/core", manifest.parent)
        text = text.replace(OLD_RUNTIME, "path = " + json.dumps(Path(new_path).as_posix()))
        if pkg == "programs/amm":
            # The historical manifest ends with [dev-dependencies].
            if text.rsplit("\n[", 1)[1].split("]", 1)[0] != "dev-dependencies":
                raise ValueError("Unexpected AMM manifest structure")
            text += '\ntoken_program = { path = "../token" }\n'
        manifest.write_text(text)

    test_dir = work / "programs/amm/tests"
    native = test_dir / "native"
    native.mkdir(parents=True)
    shutil.copyfile(HERE / "harness.rs", native / "harness.rs")
    shutil.copyfile(HERE / "redemption.rs", test_dir / "rc3_public_engine.rs")
    mock = "programs/integration_tests/mocks/"
    (native / "oracle.rs").write_text(from_git(repo, commit, mock + "src/oracle.rs"))
    probe_commit = next(v["commit"] for v in RESULTS["fork_variants"] if v["name"] == "coordinator")
    probe = from_git(repo, probe_commit, mock + "guest/src/bin/read_state_probe.rs")
    # The coordinator's probe is a guest binary. Expose its handler to the host adapter.
    probe = probe.split("lee_core::actor_entrypoint!")[0].replace("fn handle_message", "pub fn handle_message")
    (native / "probe.rs").write_text(probe)

    scenarios = from_git(repo, commit, "programs/integration_tests/tests/amm.rs")
    scenarios = scenarios.replace("use integration_tests::{", """#[path="native/harness.rs"] mod harness;
#[path="native/oracle.rs"] mod oracle_handler;
#[path="native/probe.rs"] mod probe;
use harness::{""")
    scenarios = scenarios.replace("use lee::{error::LeeError, PrivateKey, V03State};",
                                  "use harness::{FixtureError as LeeError, FixtureSigner as PrivateKey, NativeFixture as V03State};")
    scenarios = scenarios.replace("oracle_mock_methods::oracle::OracleState", "oracle_handler::OracleState")
    guests = ["amm_methods::AMM_ELF", "token_methods::TOKEN_ELF", "oracle_mock_methods::ORACLE_MOCK_ELF",
              "oracle_mock_methods::READ_STATE_PROBE_ELF"]
    for number, guest in enumerate(guests, 1):
        scenarios = scenarios.replace(guest, str(number))
    # This case calls the historical outer transaction API directly and needs a block timestamp.
    pattern = r"#\[test\]\nfn expired_swaps_roll_back_and_the_deadline_itself_is_valid\(\) \{.*?\n\}"
    scenarios, excluded = re.subn(pattern, "", scenarios, flags=re.S)
    if excluded != 1:
        raise ValueError(f"Expected one deadline test in {commit}")
    (test_dir / "rc3_host_scenarios.rs").write_text(scenarios)


def run_tests(work, args, label, expected, offline):
    command = ["cargo", "+" + RESULTS["rust"], "test", "--locked"]
    if offline:
        command.append("--offline")
    env = {**os.environ, "CARGO_TARGET_DIR": str(work / "target"), "CARGO_INCREMENTAL": "0",
           "CARGO_PROFILE_TEST_DEBUG": "0", "CARGO_TERM_COLOR": "never"}
    log = work / (label + ".log")
    with log.open("w") as output:
        proc = subprocess.run(command + args, cwd=work, env=env, stdout=output, stderr=subprocess.STDOUT)
    text = log.read_text()
    counts = re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;", text)
    if proc.returncode or not counts or sum(map(int, counts)) != expected:
        raise SystemExit(f"Unexpected result in {label}. See {log}")
    return text


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--programs", type=Path, required=True, help="Git repository containing all six fork commits")
    parser.add_argument("--runtime", type=Path, required=True, help="Git repository containing the rc3 commit")
    parser.add_argument("--work-dir", type=Path, help="Parent for a new temporary directory that keeps the results")
    parser.add_argument("--offline", action="store_true", help="Use the local Cargo dependency cache")
    options = parser.parse_args()
    if hashlib.sha256((HERE / "fixture.lock").read_bytes()).hexdigest() != RESULTS["fixture_lock_sha256"]:
        raise SystemExit("Fixture lockfile differs from the recorded resolution")
    if options.work_dir:
        options.work_dir.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix="lez-rc3-validation-", dir=options.work_dir)).resolve()
    print(f"Output directory: {root}", flush=True)
    runtime = root / "runtime"
    export(options.runtime.resolve(), RESULTS["runtime_commit"], runtime)
    run_tests(runtime, ["-p", "lee_core", "--lib", "--features", "host"], "runtime",
              RESULTS["upstream_lee_core_tests"], options.offline)
    print(f"Runtime: {RESULTS['upstream_lee_core_tests']} tests passed.", flush=True)
    for v in RESULTS["fork_variants"]:
        work = root / v["name"]
        install_fixture(options.programs.resolve(), runtime, work, v)
        run_tests(work, ["--workspace", "--lib"], "library", v["library"], options.offline)
        run_tests(work, ["-p", "amm_program", "--test", "rc3_host_scenarios"], "historical", v["historical"], options.offline)
        smoke = run_tests(work, ["-p", "amm_program", "--test", "rc3_public_engine", "--", "--nocapture"],
                          "redemption", v["redemption"], options.offline)
        calls = [int(n) for n in re.findall(r"(\d+) native actor calls", smoke)]
        if calls != RESULTS["redemption_case_calls"]:
            raise SystemExit(f"Actor call counts changed for {v['name']}: {calls}")
        print(f"PR #{v['pr']}: {v['library']} library, {v['historical']} scenarios, {v['redemption']} redemption passed.", flush=True)


if __name__ == "__main__":
    main()
