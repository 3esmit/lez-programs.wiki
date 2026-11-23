# Reproduce the rc3 research checks

This fixture runs the public AMM and Token handlers from six fork PRs through the LEZ actor executor. It also runs the release's own `lee_core` suite. The source revisions, expected counts and dependency lock checksum are in [results.json](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/rc3-validation/results.json).

## Run the checks

Use Rust `1.98.1` through rustup, Python 3, Git and tar. Use a local LEZ runtime repository that contains the tagged commit and a local programs repository that contains all six fork commits. Each repository can have another branch checked out. [LEZ release](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3) · [Programs fork](https://github.com/3esmit/lez-programs)

Clone the wiki to get the runner, its two Rust fixtures, the dependency lockfile, and the expected results. Enter the fixture directory.

```sh
git clone https://github.com/3esmit/lez-programs.wiki.git actor-research-wiki
cd actor-research-wiki/assets/rc3-validation
```

Set `PROGRAMS_REPO` and `RUNTIME_REPO` to the absolute paths of the two source repositories. Run the [test driver](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/rc3-validation/reproduce.py).

```sh
python3 reproduce.py --programs "$PROGRAMS_REPO" --runtime "$RUNTIME_REPO"
```

Use `--work-dir DIRECTORY` to select a parent directory for the generated files. Use `--offline` if Cargo already has the dependencies. The runner prints the new results directory. Each variant has its own build directory and test logs. A failed check returns a nonzero exit status.

## What the runner measures

| Check | Inputs and observation |
| --- | --- |
| Runtime | The release's own lockfile and the `host` feature. All 196 library tests must pass. |
| Library | Four crates from each fork commit. The fixture replaces their historical `lee_core` dependency with the rc3 source and uses [the fixture lockfile](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/rc3-validation/fixture.lock). All six variants share this dependency resolution. |
| AMM scenarios | The runner takes the test bodies and recording-oracle handler from each commit. [The host adapter](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/rc3-validation/harness.rs) runs the original handlers through rc3 `WholeExecution`. The cases cover state changes, refusal and rollback. |
| Redemption | [The instrumented case](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/rc3-validation/redemption.rs) creates two assets, initializes the AMM, creates a pool and redeems all unlocked LP shares. It checks the final balances, asset conservation and the absence of deferred messages. All six ordinary paths made 2, 2, 2, 27 and 23 handler calls in that order. These are call counts. They do not measure zkVM cycles or fees. |

The fixture lockfile starts from the runtime release lockfile. It adds the dependencies of the four program crates. It selects the release version of `generic-array` (0.14.7). The historical programs lockfile selects 0.14.9, which emits a deprecation warning in rc3 `lee_core` and fails its warnings-as-errors build.

The historical host adapter supplies signer identities, admission and canonical sender presentation. It uses the public executor without a fee. The separate redemption case uses a no-op oracle. Each historical suite has one block-deadline case that calls the older node transaction API. The runner excludes that case. Node signature verification, guest deployment and private proof generation require separate tests.

| Fork PR | Library tests | Historical AMM scenarios | Redemption |
| --- | ---: | ---: | ---: |
| [#11 baseline](https://github.com/3esmit/lez-programs/pull/11) | 92 | 14 | 1 |
| [#12 client quote](https://github.com/3esmit/lez-programs/pull/12) | 92 | 20 | 1 |
| [#13 transfer callback](https://github.com/3esmit/lez-programs/pull/13) | 93 | 21 | 1 |
| [#14 bounded policy](https://github.com/3esmit/lez-programs/pull/14) | 92 | 20 | 1 |
| [#15 conditional Token](https://github.com/3esmit/lez-programs/pull/15) | 92 | 25 | 1 |
| [#16 coordinator](https://github.com/3esmit/lez-programs/pull/16) | 92 | 16 | 1 |

The 116 historical scenario runs include cases that several PRs share.

[Research evidence](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence) · [Runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)
