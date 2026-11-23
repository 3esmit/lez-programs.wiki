# Organisation of examples by Token capability

> **Version scope.** The branch layout and guest test counts below describe the published prototypes on LEZ `616256b9`. Use the listed commits to reproduce those results. [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence) · [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments)

The ten original prototypes were published, without changes, in the fork `3esmit/lez-programs`. The reorganization creates a shared base and three independent extensions. The four new sets were validated and published in the same fork.

```text
refactor/lez-v0.4.x @ 4c0b8c7d
└── examples/token-composition
    ├── examples/token-atomic-callback
    ├── examples/token-conditional-commands
    └── examples/token-batch-permissions
```

The base keeps Token and runtime unchanged. Each extension inherits all examples and tests from the base, adds its own folder and uses only the change of Token from that prototype. Batch and permissions remain together, as in the original prototype; are not combined with callbacks or conditional commands.

| Branch | Folders added in `programs/token/examples/` |
| --- | --- |
| `examples/token-composition` | `actor_workflow`, `composition`, `redemption`, `candidate_plans`, `bounded_policy`, `script_coordinator`, `internal_ledger`, `operation_receipts` |
| `examples/token-atomic-callback` | `atomic_callback` |
| `examples/token-conditional-commands` | `conditional_commands` |
| `examples/token-batch-permissions` | `permissions` |

Each folder has its own names for crate, guest and test target. Code comparison has confirmed that the reorganization preserves the original logic; changes are names, paths, formatting and documentation. Existing tests continue to cover the original scenarios, including their custody differences and transaction boundary. Examples have not been converted into complete pools.

Each branch has an example index at `programs/token/examples/README.md`.

## Validation and published links

All passed formatting, workspace and guest clippy, unit tests, integration tests and comparison of the Token/NFT IDL. Real guests in dev mode; no generation of production proofs. Records: [validation](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#reorganized-branches).

| Branch | Commit | Unit tests | Integration | Total |
| --- | --- | ---: | ---: | ---: |
| [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples) | `6ccf1f0b` | 157 | 168 | 325 |
| [examples/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback/programs/token/examples) | `71357ea3` | 157 | 178 | 335 |
| [examples/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands/programs/token/examples) | `c12fcc2d` | 157 | 192 | 349 |
| [examples/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions/programs/token/examples) | `37b0626b` | 157 | 182 | 339 |

## Where to find each prototype

The ten `feat/token-*` snapshots continue to be published without changes. Use the `examples/token-*` branches to compare approaches in the same set of examples. Each folder link below points to the reorganized code.

| Original Snapshot | Current Branch | Current Folders |
| --- | --- | --- |
| [feat/token-actor-workflow](https://github.com/3esmit/lez-programs/tree/feat/token-actor-workflow) | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [actor_workflow](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/actor_workflow) |
| [feat/token-composition-examples](https://github.com/3esmit/lez-programs/tree/feat/token-composition-examples) | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/composition), [redemption](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/redemption) |
| [feat/token-candidate-plans](https://github.com/3esmit/lez-programs/tree/feat/token-candidate-plans) | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [candidate_plans](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/candidate_plans) |
| [feat/token-bounded-policy](https://github.com/3esmit/lez-programs/tree/feat/token-bounded-policy) | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [bounded_policy](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/bounded_policy) |
| [feat/token-script-coordinator](https://github.com/3esmit/lez-programs/tree/feat/token-script-coordinator) | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [script_coordinator](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/script_coordinator) |
| [feat/token-internal-ledger](https://github.com/3esmit/lez-programs/tree/feat/token-internal-ledger) | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [internal_ledger](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/internal_ledger) |
| [feat/token-operation-receipts](https://github.com/3esmit/lez-programs/tree/feat/token-operation-receipts) | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | [operation_receipts](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples/operation_receipts) |
| [feat/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/feat/token-atomic-callback) | [examples/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback) | [atomic_callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback/programs/token/examples/atomic_callback) |
| [feat/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/feat/token-conditional-commands) | [examples/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands) | [conditional_commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands/programs/token/examples/conditional_commands) |
| [feat/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/feat/token-batch-permissions) | [examples/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions) | [permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions/programs/token/examples/permissions) |

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
