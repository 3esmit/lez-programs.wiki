# Runtime baseline for LEZ v0.4.0-rc3

Use **LEZ `v0.4.0-rc3` at `bafd07be0701398f9bc435f73ab05e9a7936c301`** to reproduce the release-candidate behavior in this guide. Upstream published this prerelease on 11 November 2026. Its release notes compare rc3 with rc2. The earlier AMM and Token experiments used a different revision. [Official release](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3)

## Which revision supports each result?

| Evidence | Revision | How to use it |
| --- | --- | --- |
| Actor runtime under review | LEZ `bafd07be` | Use the tagged source for actor behavior, transaction formats, and wallet rules described below. |
| Earlier architecture study and program fixtures | LEZ `616256b9c9efd2c28d4f7683b7b5d2348df7314e` | Use the older guide to trace terminology and the earlier tests to reproduce their original results. |
| Client tooling | SPEL `c90ca0bc` pins LEZ rc3. The AMM fixtures pin SPEL `dbb6aec`. | Match each client and runtime before comparing encoded messages or costs. [SPEL and AMM revisions](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x#scope-and-revisions) |

The earlier source and rc3 have a common ancestor at `7e3f7f765371c4110a1f7f37baf520cd253fb339`. Neither revision is an ancestor of the other. The Git histories contain 14 commits unique to the earlier branch and 216 unique to the rc3 side. Those counts include merge commits. The earlier revision contains the guide under `docs/lez-guide`. The rc3 tree omits that path. [Earlier guide](https://github.com/logos-blockchain/logos-execution-zone/tree/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide) · [rc3 documentation tree](https://github.com/logos-blockchain/logos-execution-zone/tree/bafd07be0701398f9bc435f73ab05e9a7936c301/docs)

To repeat the source comparison, use a LEZ checkout that contains both Git objects. Compare the two trees directly. Comparing each branch with the common ancestor answers a different question.

```sh
git rev-parse 'v0.4.0-rc3^{commit}'
git merge-base 616256b9 bafd07be
git rev-list --left-right --count 616256b9...bafd07be
git diff 616256b9 bafd07be -- lee/state_machine/core/src
```

## What carries over to rc3?

| Research finding | What the rc3 source establishes |
| --- | --- |
| An actor owns one account/program state slot. | The actor identity and account storage use the same layout in both revisions. A program address names the deployment. Its image ID identifies code. [Actor and account types](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs) |
| A reply starts a new invocation. | The fields of `ReceiveInput`, `Response`, and `Transition` keep their layouts. The handler receives its own prior state, delivered bytes, sender, and receiver authorization. The response can replace state, emit messages and events, and restrict validity. [Guest contract](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L469) |
| The application can save its next step before it calls another actor. | Within one entry, the executor checks the returned input, stages the response, and schedules synchronous children before promoted asynchronous children. It processes descendants before the next sibling. A promoted asynchronous child drops inherited PDA grants and retains applicable transaction credentials. [Executor](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1305-L1403) · [Credential test](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L2580-L2636) |

The source comparison supports the execution model. The focused runs below also exercise the rc3 executor and the rc3-aligned Token and AMM guests. The historical fork variants have separate host-only results.

## What changes when moving from the research pin?

**Transaction entries and private proofs.** rc3 adds `claims` and `fee` to `ProvingInput`. In modes that execute private roots, received claims run in order before the root. An optional fee transfer follows the root subtree. A claim retains its recorded sender. A `FeeOnly` witness authorizes the private payer for the fee entry alone. The proof output adds `ProvenExecution.fee`. Its serialized bytes differ even for `None`. Update proof fixtures and signing vectors that include that output. [Circuit types](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs) · [Entry scheduling](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1145) · [Signing fixture](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/privacy_preserving_transaction/message.rs#L101-L143)

**Boundary checks and charged failures.** The private executor requires a predicted call into the private part to target a private account. Public replay still checks the committed boundary. A chargeable public transaction failure discards application effects and can still advance signer nonces and incur fees. For a private transaction, a chargeable failure in its public part can apply a proven fee fallback. That outcome requires the proof to include the fallback. Without it, validation returns an error. [Private prediction check](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L718-L748) · [Public failure](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L152-L194) · [Fee fallback](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L313-L332)

**Clock protocol.** The earlier revision supplied three clock accounts. rc3 exposes one clock actor. An actor sends `ReadBlockId` or `ReadTimestamp` with a positive granularity. At block 57, a granularity of 50 produces `Reply::BlockId(50)`. A direct transaction root has no actor sender to receive that reply. A reader must check the clock actor before decoding. Update old clock addresses, requests, and reply decoders. [Clock API](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/clock/core/src/lib.rs#L9-L74) · [Handler and tests](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/clock/src/main.rs)

**Program loader.** rc3 stores header and segment states as tagged `LoaderEntry` values. The loader requires authority on the segment target for `WriteSegment`. The wallet checks the length and count of a segment chain before upload. The native loader also consumes the transaction cycle budget for the loader state bytes it reads. Rebuild deployment fixtures and use the rc3 decoder for stored headers and segments. [Loader entries](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L510-L579) · [Loader implementation and wallet changes](https://github.com/logos-blockchain/logos-execution-zone/commit/e3edf47402a82557103ca719b30d0bd2684338d1)

**Wallet and client ABI.** The rc3 wallet can measure a public send and refuse a simulated revert before submission. A normal send can skip measurement when both gas limit and maximum fee are explicit. Explicit wallet dry-run still measures and returns before submission. Its report includes cycles, signed transaction size, fees, and any revert reason. Use the matching C header when a client reads the transaction result or frees its buffers. Keep the SPEL plan preview distinct from wallet execution. [Wallet measurement](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2186-L2207) · [Report and submission](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2269-L2318) · [C interface](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/core_ffi/core_ffi.h)

**Network compatibility.** The tag updates the Logos blockchain dependency to `0.3.5-rc.1`. The corresponding node uses a fork digest. Bedrock obtains the active era’s maximum operation size from the node. Record the network preset and deployed program addresses when comparing live runs. These settings affect whether a request reaches the target environment. [Release commit](https://github.com/logos-blockchain/logos-execution-zone/commit/bafd07be0701398f9bc435f73ab05e9a7936c301) · [rc3 network presets](https://github.com/logos-blockchain/logos-execution-zone/tree/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/sequencer/service/networks)

## What passed on rc3?

The following checks ran on 20 November 2026. Keep the runtime, the rc3-aligned programs, and the six comparison branches separate when reporting results.

| Target | Passed | Scope |
| --- | ---: | --- |
| Runtime at `bafd07be` | 196 | `lee_core` with the host feature. The total includes 74 executor tests. |
| Token at program commit `c8c7b34b` | 63 | Native library tests for `token_program`. |
| Token at program commit `c8c7b34b` | 21 | The `token` integration target executed the guest in development mode. |
| AMM at program commit `c8c7b34b` | 16 | The `amm` integration target used the AMM, Token, TWAP oracle, and clock guests in development mode. |

Run the first command at the official LEZ tag. Run the other commands at the indicated `lez-programs` revision. The integration commands execute guests without generating production proofs. [Program revision](https://github.com/3esmit/lez-programs/commit/c8c7b34b4cf9a711bbdad71481dee7be774ada1b) · [AMM tests and scope](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study)

```sh
cargo +1.98.1 test --locked -p lee_core --lib --features host

RISC0_SKIP_BUILD=1 cargo +1.94.0 test --locked -p token_program --lib
RISC0_DEV_MODE=1 cargo +1.94.0 test --locked -p integration_tests --test token
RISC0_DEV_MODE=1 cargo +1.94.0 test --locked -p integration_tests --test amm
```

### Historical AMM variants against the rc3 library

Each temporary workspace contained the original AMM and Token sources for one fork PR. It included the two program libraries and their two core libraries. The manifests selected the rc3 `lee_core` checkout. The workspaces started dependency resolution with the rc3 lockfile. The runs used its `generic-array` version `0.14.7`. The historical fork version `0.14.9` produces deprecation warnings with the older crate interfaces.

| Fork PR | #11 | #12 | #13 | #14 | #15 | #16 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Host library tests passed | 92 | 92 | 93 | 92 | 92 | 92 |
| Common native create-and-redeem test | 1 | 1 | 1 | 1 | 1 | 1 |
| Native scenarios adapted from each fork | 14 | 20 | 21 | 20 | 25 | 16 |

The command in each temporary workspace was `cargo +1.98.1 test --offline --workspace --lib`. These results cover the original Rust library sources with rc3 dependencies. The library run excludes guest execution. The original fork lockfiles still select the historical runtime. [Compared source revisions](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison#compared-revisions)

A separate native public execution test passed on all six fork variants. It ran each variant’s original AMM and Token handlers through rc3 `WholeExecution`. It used two token definitions and called `Initialize`, `NewDefinition`, and `RemoveLiquidity`. The pool started with 1,000,000 A and 2,000,000 B. The user redeemed all unlocked shares. The test checked asset conservation, positive payouts, and an empty list of deferred messages.

This test exercised the ordinary AMM routes with test admission and authorization, zero fees, and a no-op oracle. It executed native handlers without guest binaries or proofs. A further 116 native scenario runs used test bodies adapted from the six fork revisions. That count includes shared cases repeated across forks. These runs used rc3 `WholeExecution`, the original handlers, and the historical recording oracle. They covered successful optional routes and expected refusals. The harness supplied admission and authority. It did not check signatures, charge fees, or generate guest proofs. Each suite excluded the node-level test of an expired swap and its exact deadline.

Run this command in each prepared host workspace. Use a dedicated target directory for each variant.

```sh
CARGO_TARGET_DIR=<dedicated-path> CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 cargo +1.98.1 test --offline --workspace --tests
```

Replace `<dedicated-path>` with that variant’s directory before running the command. The broader command also runs the library tests and common scenario in the table. The native results do not establish guest parity across the six historical variants.

To repeat the six native comparisons, follow the [reproduction instructions](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Reproduction) and run the [test driver](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/rc3-validation/reproduce.py). The [recorded results](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/rc3-validation/results.json) give the counts for each fork.

## Remaining checks

The tagged upstream source contains tests for staged reads, claims before the root, fee transfer after the root, and fee-only authorization. It also contains tests for clock replies, unauthorized segment writes, and wallet fee refunds. The core run above includes the executor checks. The loader and wallet test links below identify additional suites outside that run. [Staged-read test](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L641-L667) · [Entry and fee tests](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L1512-L1742) · [Loader tests](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/tests.rs) · [Wallet refund tests](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/integration_tests/tests/fee_refunds.rs)

1. Rebuild the original payment, two-asset redemption, and AMM guests against rc3. Record the program revisions, lockfile, image IDs, and deployment addresses.
2. Replay success, stale quote, and late failure with the original inputs. Compare application state, events, and credits. Record fee and nonce effects separately.
3. Test immediate credit and deferred collection with the required participants. For a private test, record the claims, fee witness, and expected public boundary.
4. Compare costs only after the same behavior passes on both revisions. Keep development-mode results separate from production proof measurements. [Original evidence and limits](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
