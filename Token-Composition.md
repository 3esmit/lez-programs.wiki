# Token Composition: Code and Research

> **Version scope.** The comparison branches use LEZ `616256b9`. The actor model research uses `v0.4.0-rc3` at `bafd07be` for runtime behavior. [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

Part of [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research). This catalog contains the original Token examples, branches, and validation results.

The examples are published in the fork `3esmit/lez-programs`: four branches organized by Token capability and ten original preserved snapshots. The base remains `refactor/lez-v0.4.x`, commit `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`. None changes the LEZ runtime.

See the [concrete examples and code](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples) for diagrams with test amounts and failure cases.

See the [AMM comparison table](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison) for the five alternatives and their scope. The [concrete AMM examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples#amm-implementations-in-the-fork) link all six fork PRs and their code.

**Stable releases.** When adapting these branches to 0.4.1, sign for the target zone and authorize the target holding on each synchronous debit request through a held grant or an applicable PDA seed. A separate testnet swap demonstrates the existing AMM interface with two private holdings. [Stable release comparison](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3#what-changed-from-stable-040-to-041) · [Mixed swap](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study#mixed-swap-on-lez-041)

## Published Branches for comparison

| Branch | Content | Tests passed |
| --- | --- | ---: |
| [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples) | Token unchanged; eight sample folders | 325 |
| [examples/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback/programs/token/examples) | Shared base + atomic callback | 335 |
| [examples/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands/programs/token/examples) | Shared base + conditional commands | 349 |
| [examples/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions/programs/token/examples) | Shared base + batch/permissions | 339 |

The three extensions branch directly from `examples/token-composition` and keep all examples of the base working. Each approach has its own folder, crate, guest and test targets. Batch and permissions remain together, as in the original prototype. Token extensions are independent from each other.

See the [branch tree and folder map](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches). Totals include shared tests, repeated in each branch; guests executed in dev mode. Formatting, Workspace/guests Clippy and IDL have also passed.

The [Code of the two examples, pros and cons](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Implementations) explains functioning, advantages, limits and differences in custody, with links to the examples in the reorganized branches.

## Original snapshots: four initial implementations

| Branch | Commit | Implementation and files |
| --- | --- | --- |
| [feat/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/feat/token-atomic-callback) | `f979fc22` | [TransferAndCallAtomic](https://github.com/3esmit/lez-programs/blob/feat/token-atomic-callback/programs/token/src/atomic_transfer.rs) and [consumer](https://github.com/3esmit/lez-programs/blob/feat/token-atomic-callback/programs/token/examples/atomic_callback/src/receiver.rs): gets 100, pays 60, burns 10 and returns 30; mandatory confirmation |
| [feat/token-actor-workflow](https://github.com/3esmit/lez-programs/tree/feat/token-actor-workflow) | `1f4a64d4` | [Same payment with continuations](https://github.com/3esmit/lez-programs/blob/feat/token-actor-workflow/programs/token/examples/actor_workflow/src/receiver.rs): authenticated reads, `Pending`, `Settling` and final verification; Token unchanged |
| [feat/token-composition-examples](https://github.com/3esmit/lez-programs/tree/feat/token-composition-examples) | `21621370` | [Direct distribution, pre-financed vault and foreign policy](https://github.com/3esmit/lez-programs/blob/feat/token-composition-examples/programs/token/examples/composition/src/processor.rs); [proportional redemption of two assets](https://github.com/3esmit/lez-programs/blob/feat/token-composition-examples/programs/token/examples/redemption/src/redemption.rs); unchanged Token |
| [feat/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/feat/token-batch-permissions) | `06e45dd8` | [Batch](https://github.com/3esmit/lez-programs/blob/feat/token-batch-permissions/programs/token/src/batch.rs), [limited permissions](https://github.com/3esmit/lez-programs/blob/feat/token-batch-permissions/programs/token/src/permission.rs) and [consumer](https://github.com/3esmit/lez-programs/blob/feat/token-batch-permissions/programs/token/examples/permissions/src/spender.rs) |

The links in this section point to the original published snapshots. Historical commits and totals remain registered for comparison.

The redemption reads reserves and current supply, calculates outputs, checks minimums, burns shares and pays the two assets. It remains separate from payment with fixed amounts. It demonstrates state dependency, but does not implement a full pool.

## Validation of the initial four snapshots

| Branch | Tests passed |
| --- | ---: |
| Callback | 191 |
| Continues | 189 |
| Composition and redemption | 199 |
| Batch and permissions | 195 |

Totals are by branch and include repeated existing tests between branches; they do not represent a sum of new independent tests. Clippy, formatting and IDL were checked. The tests use real guests in `RISC0_DEV_MODE=1`; they do not validate production proofs, positive private flows or performance.

- [Comparison of the two initial implementations](https://github.com/3esmit/lez-programs/wiki/Token-Callback-and-Continuations).
- [Additional examples, commands and limits](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples).
- [Hashes and validation evidence](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes).

## Original snapshots: six alternatives validated on 11/14/2026

Each snapshot below contains payment and redemption. These original branches branch directly from the same base; the current organization is in the initial table. The unit sum test column and branch integration, including the repeated base.

| Branch | Commit | Unit tests | Integration | Total |
| --- | --- | ---: | ---: | ---: |
| [feat/token-candidate-plans](https://github.com/3esmit/lez-programs/tree/feat/token-candidate-plans) | `30d39bc5` | 137 | 65 | 202 |
| [feat/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/feat/token-conditional-commands) | `b881f4de` | 137 | 68 | 205 |
| [feat/token-bounded-policy](https://github.com/3esmit/lez-programs/tree/feat/token-bounded-policy) | `b4d48719` | 143 | 66 | 209 |
| [feat/token-script-coordinator](https://github.com/3esmit/lez-programs/tree/feat/token-script-coordinator) | `e9e928f6` | 141 | 60 | 201 |
| [feat/token-internal-ledger](https://github.com/3esmit/lez-programs/tree/feat/token-internal-ledger) | `43232efe` | 143 | 64 | 207 |
| [feat/token-operation-receipts](https://github.com/3esmit/lez-programs/tree/feat/token-operation-receipts) | `90dadef2` | 141 | 63 | 204 |

- [Code of the two examples, pros and cons](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Implementations).
- [Full commits and validation results](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes).
- [Review of requirements and rules of the repository](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Review) repository.

Among these six snapshots, only `feat/token-conditional-commands` changes Token. The other five change consumers and tests. All applicable gateways passed, including Clppy from guests and IDL. Validation limits are the same as described above.

## Runtime research and proposals

- [SPEL design proposal for LEZ 0.4.x actors](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x). Six AMM pull requests illustrate the proposed codec, transaction planner, simulation reports, and guest helpers.
- [In-depth research and recommendation](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research): plans conditional, limited addon, intents, scripts, ledger/netting, receipts, calculus tests, native resources, post-conditions and recoverable faults.
- [Application study, Token and SDK](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Application-Models).
- [Study of external models](https://github.com/3esmit/lez-programs/wiki/Token-Composition-External-Models).
- [Four initial proposals for runtime](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals): authority restricted, temporary continuations, isolated policy and authenticated read sets.
- [Initial survey of alternatives](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Alternatives).

The comparison includes prototypes for conditional plans and a bounded interpreter. Native resources, mandatory postconditions, proof composition, and recoverable failures remain proposals. The study compares conditional plans with reading live state and recalculating. It does not establish a performance ranking.
