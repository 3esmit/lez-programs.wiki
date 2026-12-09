# Token composition prototypes

> **Version scope.** The two original guest tests use LEZ `616256b9`. The rc3 research tracks the runtime that stages the transfer, delivers the callback, and commits the effects. [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)

The two original snapshots branch directly from `upstream/refactor/lez-v0.4.x`, at commit `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`. The snapshots were published without changes in the fork `3esmit/lez-programs`. Callback is now also in [examples/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback/programs/token/examples/atomic_callback), and the continuations in [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/actor_workflow). Callback branch inherits all examples of the shared base. See the [current organisation and its validation totals](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches).

The additional examples and the more complex proportional redemption are in the [index of new examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples). The proposals requiring change in LEZ are in [runtime-proposals.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals), and the survey of alternatives is in [alternatives.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Alternatives). The [Token example catalog](https://github.com/3esmit/lez-programs/wiki/Token-Composition) brings together the four reorganized branches, the original ten snapshots and the in-depth research. The table below records the two initial snapshots; their totals do not include the consolidated examples afterwards.

| Branch | Commit | Tests passed |
| --- | --- | --- |
| `feat/token-atomic-callback` | `f979fc221580f859af41263a1ec9084e54a29f69` | 191 |
| `feat/token-actor-workflow` | `1f4a64d434474aa60d6a95873ca96bb5be3a3d0a` | 189 |

## Same business example

Payer's initial balance: 1,000. The operation moves 100: pays 60 to the payee, burns 10 and returns 30. Result: payer with 930, payee with 60, reserve empty and supply of 990. Both versions test failure after effects and restoration of states.

## Callback Transfer

Current branch: `examples/token-atomic-callback`.

- Code: `programs/token/examples/atomic_callback/src/receiver.rs`.
- Generic extension: `programs/token/src/atomic_transfer.rs`.
- Tests: `programs/integration_tests/tests/token_callback.rs`.
- Execution: `CARGO_TARGET_DIR=target/callback-example RISC0_DEV_MODE=1 cargo test -p integration_tests --test token_callback`.

The Token adds `TransferAndCallAtomic`, delivers `TokensReceived` and requires confirmation after callback. A nested async credit removes inherited PDA grants. Mandatory confirmation prevents a delayed credit from leaving the debit confirmed. Origin holding accepts return credits but blocks public operations during transfer.

Transaction credentials remain available: this interface is not a module sandbox. Receiving authorization uses exact account and deployment. `data` is requester input. The example callback spends only from its own PDA, within the amount received.

**Stable 0.4.0 and 0.4.1.** The preceding credential rule applies to the tested fork. With stable actor grants, a synchronous Token callback can carry only the held grants Token attaches and authority from applicable seeds. Its promoted asynchronous credit carries no grants. The fork still needs its acknowledgment to establish that the destination finished the required work. [Grant attachment and promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528) · [Stable actor grants](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy)

## Protocol continuations

Current branch: `examples/token-composition`.

- Code: `programs/token/examples/actor_workflow/src/receiver.rs`.
- Tests: `programs/integration_tests/tests/token_workflow.rs`.
- Execution: `CARGO_TARGET_DIR=target/workflow-example RISC0_DEV_MODE=1 cargo test -p integration_tests --test token_workflow`.

Uses the authenticated read pattern, `Pending`, `Settling` and `Complete` of PR 488. It also checks final balances before completing and requires `Ready` at the end of the operation. Token code and IDL remain the same as the base on this branch.

## Validation and limits

- Both versions passed workspace tests, workspace and example-guest Clippy, Rust formatting, formatting of the new TOML manifests, and IDL generation.
- The Token extension also passed Clippy for its guest.
- Tests use real guests with `RISC0_DEV_MODE=1`; do not represent validation of production proofs.
- Examples show public participants. Callback also rejects delayed private credit in a test of the proving path. Positive private flows and blinded addresses require additional coverage.
- Build directories were separated after detecting improper reuse of artifacts between worktrees. The above totals correspond to the final validation on the correct basis.
- There is no comparative benchmark of cycles, latency or cost of proof.

The [validation record](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes) lists the original commits, common base and test totals. Validation of reorganized branches is in [branch-layout-validation.json](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#reorganized-branches).

## Where is coordination

```mermaid
flowchart TD
    subgraph H["Token Extension"]
        H1["Request to source Token"] --> H2["AtomicTransfer: Debit and Temporary Lock"]
        H2 --> H3["Credit at destination, without inherited PDA grants"]
        H3 --> H4["Callback: pass, burn and return"]
        H4 --> H5["Destination acknowledgment and restoration of Holding"]
    end
    subgraph P["Protocol continuations"]
        P1["Request to protocol"] --> P2["Pending: authenticated reads"]
        P2 --> P3["Settling: debit, transfer, burn and return"]
        P3 --> P4["Check of final balances"]
        P4 --> P5["Complete restores Ready"]
    end
```

On both paths, the transaction remains the commit unit. A `Complete` or a confirmation within the protocol does not confirm blockchain on its own.

To compare only the code of the two receivers:

```bash
git diff examples/token-atomic-callback:programs/token/examples/atomic_callback/src/receiver.rs examples/token-composition:programs/token/examples/actor_workflow/src/receiver.rs
```

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
