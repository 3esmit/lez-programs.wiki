# Additional examples of composition

> **Version scope.** The commands and results below apply to the prototype branches on LEZ `616256b9`. The rc3 case study compares the same payment and redemption contracts and records the separate test runs. [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

The initial examples have been preserved. The two original snapshots branch from the same base `refactor/lez-v0.4.x`, commit `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`. They do not include the subsequent migration of ATA or changes in the LEZ runtime.

The current published organization brings together the unchanged examples in the Token in [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples). The batch/permission extension is in [examples/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions/programs/token/examples), which inherits all the examples from the base. See [full map](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches). The commands and links below use this organization; the hashes and historical totals remain identified as original snapshots.

## Composition and redemption — snapshot `feat/token-composition-examples`

Original snapshot commit: `216213702c5f732fbf7ee2cd306972fde88d20c7`.



The original snapshot keeps Token code and IDL equal to the base. Adds two independent example programs:

| Example | What it shows | Files |
| --- | --- | --- |
| Direct payment | Pay 60 and burn 10; 30 remains in wallet | [Explanation](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/composition/README.md), [code](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/composition/src/processor.rs) |
| Prefunded vault | Run without main credentials; recover deposit after failure | Same composition program, command `Prefunded` and `Recover` |
| Cooperative external policy | Request calculation, validate limits and settle; reject excessive or absent response | Same program, `WithPolicy` command and guest `token_policy` |
| Proportional redemption of two assets | Check current reserves and supply, calculate output, burn shares and pay two assets | [Explanation](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/redemption/README.md), [code](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/redemption/src/redemption.rs) |

```bash
git switch examples/token-composition
export CARGO_TARGET_DIR=target/layout-composition
RISC0_DEV_MODE=1 cargo test -p integration_tests --test token_composition
RISC0_DEV_MODE=1 cargo test -p integration_tests --test token_redemption
```

Validation of the original snapshot: 137 existing unit tests and 62 integration tests, of which 10 cover composition and 8 cover redemption. Total: 199.

### Why the redemption is a different example

With 1,000 A and 2,000 B reserves and supply of 1,000 shares, redeem 100 shares returns 100 A and 200 B. An extra 500 A deposit changes the output to 150 A and 200 B. An external burn of 100 shares, with the original reserves, changes the output to 111 A and 222 B. The program gets this data by authenticated messages, not by the client.

The protocol holds context in `Reading`, prepares effects on `Settling` and checks the six final values on `Checking`. These states are provisional in the same transaction. A late failure reverses burn, supply, reserves and credits.

This example demonstrates why a receipt notification does not automatically eliminate other reads of a protocol. It does not implement a complete pool: deposits and initial distribution of shares belong to the preparation of the test. The formula rounds down and rejects intermediate overflow of `u128`.

## Batch and permissions — snapshot `feat/token-batch-permissions`

Original snapshot commit: `06e45dd89c175d590881feb8573cf0f6e7b593a1`.



The snapshot and its reorganized branch change the Token program and its IDL, keeping the LEZ unchanged:

- `Batch`: typed payments and burns from an authorized holding.
- `ApproveSpending`: owner installs permission with full actor, destination, accumulated limit, burning limit and time limit.
- `Spend`: validates generation and nonce, consumes limits and executes payment/burn.
- `RevokeSpending`: owner revokes; later approval uses new generation.

[Explanation](https://github.com/3esmit/lez-programs/blob/examples/token-batch-permissions/programs/token/examples/permissions/README.md), [consumer program](https://github.com/3esmit/lez-programs/blob/examples/token-batch-permissions/programs/token/examples/permissions/src/spender.rs), [batch](https://github.com/3esmit/lez-programs/blob/examples/token-batch-permissions/programs/token/src/batch.rs), [permission](https://github.com/3esmit/lez-programs/blob/examples/token-batch-permissions/programs/token/src/permission.rs).

```bash
git switch examples/token-batch-permissions
export CARGO_TARGET_DIR=target/layout-batch-permissions
RISC0_DEV_MODE=1 cargo test -p integration_tests --test token_permissions
```

Validation of the original snapshot: 137 existing unit tests and 58 integration tests, of which 14 cover batch and permissions. Total: 195.

The owner approves in a previous transaction. Delegated execution omits its broad credential and equivalent grants. A test explicitly demonstrates that including this credential allows normal transfer beyond the delegated limit: Token's permission is not a runtime sandbox.

Repeating a nonce consumed fails; a new nonce can consume remaining budget. Failure restores budget and nonce next to effects. Previous approval remains. The new state `PermittedHolding` is opt-in, but old consumers need to understand this variant. Revocation preserves the new format and generation history.

## How to use comparison

Fixed payment compares authority and atomicity. The redemption adds state-dependent decision. The similar final numbers do not make contracts equal: direct distribution does not deposit 100 or refund 30; previous funding is not reversed by failure of subsequent execution.

The tests perform real guests in `RISC0_DEV_MODE=1`, with declared public actors. They do not validate production proofs, positive private flows or blinded aliases. There is no comparative benchmark. Application failure in production can preserve fees and nonce.

The alternatives that require new execution guarantees and proof are in [runtime-proposals.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals), with pseudocode explicitly proposed, change points and acceptance criteria. The general analysis is in [alternatives.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Alternatives).

## Final checks

Both original snapshots passed in Clippy of the workspace and the guests involved, Rust formatting and new TOML manifests and IDL generation. The composition branch does not show changes in artifacts; the permission branch includes the updated Token IDL. See the [validation record](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes) for the original commits and test totals. The snapshots and reorganized branches are published in the fork. Builds use separate directories to prevent reuse of artifacts between different versions of Token.

Reorganized branches passed again in all these checks: 325 tests on the shared base and 339 on the batch/permission extension. See [current commits, counts and evidence](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches#validation-and-published-links).

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
