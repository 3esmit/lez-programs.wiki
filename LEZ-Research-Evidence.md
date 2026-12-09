# Research method, sources, and limits

Use LEZ **`v0.4.0-rc3` at `bafd07be`** for the original runtime findings. Use the revision listed beside each application result to reproduce that fixture. The two pinned runtime histories diverge. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) · [Official prerelease](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3)

## How the study reached its conclusions

1. Trace each runtime claim to the pinned executor, handler types, and transaction rules. Use the documented revision when sources on a moving branch differ.
2. Compare LEZ with LabVIEW Actor Framework, Erlang, Pekko, Orleans, and Actix. Check which assumptions about identity, scheduling, and delivery apply to LEZ.
3. Trace each application claim through its handler and a worked success or failure path. Separate the generic reservation example from the executable Token and AMM fixtures.
4. For each proposal, identify the missing guarantee, its enforcement point, and a test that could disprove the design. Treat structural advantages and measured costs separately.

The original architecture report and its companion preserve the earlier findings. The companion traces proposals back to their motivation. The consolidation record identifies corrections to claims about authorization, deferred delivery, fees, and private execution. [Architecture report](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Architecture-Report) · [Actor protocol roadmap](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Protocol-Roadmap) · [Historical runtime evidence](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-History#historical-runtime-evidence) · [Consolidation record](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-History#corrections-and-limits)

## Mixed execution on the 0.4.1 testnet

The stable release comparison covers 53 commits and 121 changed files from `a255b42c` to `34782113`. For reproduction, use the tagged privacy circuit, system program binaries and prebuilt sequencer database with its matching circuit ID. The source tests for cross-zone signatures, note decryption, loader limits and follower startup describe the release checks. The testnet observations below come from the separate mixed-transaction study on Logos Blockchain 0.4.2. [Release diff](https://github.com/logos-blockchain/logos-execution-zone/compare/v0.4.0...v0.4.1) · [Rebuilt artifacts and fixture](https://github.com/logos-blockchain/logos-execution-zone/commit/7b6b396a6) · [Stable release comparison](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3#what-changed-from-stable-040-to-041) · [Tested revisions](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Pull-Requests)

| LEZ block | Observed actor operation | What it establishes |
| --- | --- | --- |
| 10052 | A private visitor and a public tally ran the same counter guest. Both went from zero to one. | One empty increment message crossed to the public tally. The proof verified with development mode disabled. The seven padded private actions represent one visit. [Recorded deliveries and fees](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow) · [Proof verification](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Zero-Knowledge-Proof) |
| 10083 | A public AMM pool exchanged 1 RTA from a private holding for 0.969653552020704298 RTB paid into another private holding. | The three proven crossings matched at inclusion. The public signer paid the network fee. The output arrived in the same transaction, with zero durable publications and zero recovery bindings. [Recorded deliveries and fees](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow) |

The study individually verified the private proofs for the visit, initialization of each of the two holdings, funding the input holding and the swap, five in all. The AMM used the existing deployed interface. The six historical fork scenarios and their rc3 test counts below describe separate fixtures. [Proof verification](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Zero-Knowledge-Proof) · [Tested revisions](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Pull-Requests)

## What the records establish

| Evidence | Revision or scope | What it establishes |
| --- | --- | --- |
| Actor model | LEZ rc3, `bafd07be` | The tagged executor defines the handler input, delivery order, authorization rules, boundary checks, and staged state. The inventory reservation illustrates the contract. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) |
| Historical Token experiments | Program base `4c0b8c7d`, LEZ `616256b9` | Four comparison branches run public payment and redemption experiments with real guests in development mode. Each branch total includes tests it shares with the base. [Branch and folder map](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches) · [Original results](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#reorganized-branches) |
| Historical public AMM | Comparison base `803b490b`, LEZ `616256b9`. Fork PR #11 mirrors upstream PR #488 at `3e93f625`. | The baseline and five alternatives retain 12 original public messages. Their original guest tests use a recording oracle. Each PR lists which routes use its pattern. [Compared revisions](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison#compared-revisions) |
| SPEL | SPEL `c90ca0bc` pins LEZ rc3. The earlier AMM fork branches pin SPEL `dbb6aec`. | The design identifies existing commands and proposes a shared codec, actor planner, and simulation reports. [SPEL and the wallet](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Tools-and-Wallets) · [Full SPEL proposal](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x) |

## What ran on rc3?

| Test target | Result | What the run covered |
| --- | --- | --- |
| LEZ core at `bafd07be` | 196 library tests passed, including 74 executor tests. | Core types and native execution rules, including staged state, delivery, boundary, and fee-entry behavior. The 74 tests are part of the 196. [Executor tests](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs) |
| Base Token at `c8c7b34b` | 63 library tests and 21 Token integration tests passed. | The integration suite exercised the Token guest in development mode. These counts cover the base Token program. [Token results and scope](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) |
| AMM at `c8c7b34b` | 16 AMM integration tests passed. | Tests used AMM, Token, the actual TWAP oracle, and the clock on an in-memory state. A failed clock read rolled back the application effects. [AMM suite](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/amm.rs) |
| Fork PRs #11–#16 with rc3 dependencies | Native library tests passed on each copy. In PR order, the counts were 92, 92, 93, 92, 92, and 92. | These runs exercised the AMM and Token libraries under the host compiler. Each copy kept its PR’s program logic and used the rc3 core dependency. [rc3 validation details](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) |
| Common public scenario for all six fork copies | All six passed pool creation followed by ordinary liquidity removal. | A native harness used rc3’s executor and the program handlers. It supplied public admission and a no-op oracle. It checked share consumption and conservation of both assets. [rc3 validation details](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) |
| Adapted public scenarios from each fork PR | In PR order (#11–#16), 14, 20, 21, 20, 25, and 16 passed. These 116 runs include scenarios shared across branches. | The rc3 `WholeExecution` harness ran the PRs’ actual AMM and Token handlers with a recording oracle. It supplied authorization from the fixture and admitted the public accounts. Each suite omitted its host-node deadline scenario. [rc3 validation details](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) |
| SPEL interface and offline plans | SPEL `c90ca0bc` generated the exact PR #15 IDL. | The previews used synthetic public IDs. `UpdateConfig` produced 65 bytes and two actors. `SyncReserves` produced one byte and five actors. `RemoveLiquidityChecked` produced 313 bytes and nine actors. No preview submitted or executed a transaction. [Actual CLI outputs](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x#what-the-current-cli-actually-produced) |

The common scenario covers the original routes shared by the variants. The adapted scenarios also exercise the routes specific to each PR. Both runs used native code. Each variant’s new route still needs an rc3 guest run with its own inputs and failure cases. The base AMM guest run already covers the actual TWAP and clock at `c8c7b34b`. Those 16 tests do not cover every fork extension. [AMM implementation and scope](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study)

The development-mode guest runs did not generate production proofs. Public actor delivery counts describe a path. They do not measure cycles, fees, latency, or successful private payments. The historical aggregate guest lint check for PR #15 stopped on a legacy ATA error. The individual AMM, Token, and NFT guest checks passed. [Original Token records](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes) · [PR #15 validation](https://github.com/3esmit/lez-programs/pull/15)

An early AMM revision cached an LP supply that could change outside the pool. The fork baseline `3e93f625` already reads the authoritative supply. Its recording oracle tests message order and late refusal. The rc3-aligned AMM adds evidence for the actual oracle integration. [Original finding and correction](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Protocol-Roadmap#historical-lp-supply-finding-and-implemented-fix) · [rc3 AMM tests](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study)

### Program workspace checks

At program revision `c8c7b34b`, 341 workspace unit tests and 76 integration tests passed. The integration total includes the 21 Token and 16 AMM tests above. The remaining suites ran 23 NFT tests and 16 TWAP tests. Workspace Clippy, Rust formatting, and four actor IDL comparisons passed. [Program workspace](https://github.com/logos-blockchain/lez-programs/tree/c8c7b34b4cf9a711bbdad71481dee7be774ada1b) · [Validation workflow](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/.github/workflows/ci.yml)

The aggregate guest lint stopped at the older associated token account (ATA) guest. It still expects `token_core::Instruction` and an older holding conversion. The configured TOML formatting command selected zero files on this checkout. An explicit check of the 48 tracked TOML files found 22 with formatting differences. These results apply to the inspected program revision.

## Choose a test by the claim

| Claim to check | Change one condition | Expected observation |
| --- | --- | --- |
| The application authenticates a reply. | Keep the expected account, but change the sender program. | The consumer rejects the reply. A valid message encoding alone does not identify its sender. [Protocol checks](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation) |
| The user approved a specific payout. | Burn LP shares after preparing the quote. | The old quote fails. A fresh quote uses the new supply. [AMM quote test](https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/integration_tests/tests/amm.rs#L647-L689) |
| All required effects settle in this transaction. | Have the oracle refuse the final update after the input transfer. | The failed callback operation restores the pre-request application snapshot. [AMM rollback test](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/integration_tests/tests/amm.rs#L648-L663) |
| An order can recover its funds. | Commit funding, then fail settlement in a later transaction. | The deposit survives. The contract’s cancellation or refund rules determine who can recover it. [Receipt and vault examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) |
| A variant costs less. | Run the same inputs on one runtime revision. Include a stale request and a retry. | Compare deliveries, bytes, cycles, and fees. Measure proof cost separately if private execution enters scope. This comparison remains open. [Acceptance criteria](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x#delivery-and-acceptance) |

## Detailed reading

| Research topic | Reference material |
| --- | --- |
| Foundations and comparisons with other actor systems | [Actor architecture guide](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Reference index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-References) |
| Schemas, events, disclosure, and delayed delivery | [Schema compatibility](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events) · [Public and private execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution) · [Mailbox collection](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox) |
| AMM design trade-offs and tested amounts | [Six-way comparison](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison) · [Worked AMM examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples#amm-implementations-in-the-fork) |
| Earlier proposals and their context | [Outcome-checked interactions](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-History#outcome-checked-chained-calls) explores the earlier chained-call model. [Earlier LEZ design study](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-History#plan-and-apply-design) records alternative execution designs. Both provide design history. Use the pinned executor to determine current actor behavior. |
| Experimental code, diagrams, and validation | [Token catalog and ten original snapshots](https://github.com/3esmit/lez-programs/wiki/Token-Composition) · [Worked traces](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples) · [Original validation](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes) |
| Program design and alternatives | [Two original prototypes](https://github.com/3esmit/lez-programs/wiki/Token-Callback-and-Continuations) · [Additional examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples) · [Six program implementations](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Implementations) · [Review findings](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Review) |
| Tooling and runtime extensions | [Initial survey](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Alternatives) · [Extended research](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research) · [Application and SDK options](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Application-Models) · [Other execution models](https://github.com/3esmit/lez-programs/wiki/Token-Composition-External-Models) · [Runtime pseudocode](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals) |
| Presentation | [Slides](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Presentation) · [Speaker notes](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Speaker-Notes) |

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
