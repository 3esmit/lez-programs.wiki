# Capabilities and remaining gaps

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Validation and references](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#validation-and-references) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

The model's largest gaps concern a protocol layer above the execution primitives. They do not indicate a need to copy more Actor Framework machinery. The missing abstractions include:

- Typed and versioned message contracts.
- Standard continuations.
- Reentrancy policies.
- Declarative authorization requirements.
- Call-graph and cost inspection.
- An async message lifecycle.
- Tools that check these invariants during compilation or through the IDL.

The assessment separates properties established by the runtime and documentation, illustrated application patterns, and missing abstractions:

| Topic | Current state | Assessment |
|---|---|---|
| State ownership | A handler directly accesses only its own actor state. Other information requires messages. [Actor model][actors-guide]. | Strong |
| Actor identity | `(account_id, program_account_id)` distinguishes state location from deployment. [Actor model][actors-guide], [Deployment and upgrades][programs-guide]. | Strong |
| Multi-program account | An account can host state slots for several programs. [Actor model][actors-guide]. | Powerful, but requires tooling to prevent confusion |
| Deterministic call ordering | Depth-first work stack. A subtree finishes before its sibling. Within one response, synchronous children precede promoted asynchronous children. [Execution engine][execution-full]. | Strong and composable |
| Atomic synchronous composition | A subtree failure can invalidate the transactional execution. [Messages and handlers][messages-guide], [Transactions][transactions-guide]. | Strong |
| Replies | Ordinary messages. The requester must authenticate the sender. [Messages and handlers][messages-guide]. | Correct, but requires substantial boilerplate |
| Reentrancy | Possible through callbacks in the same call tree. There is no automatic actor policy. [Messages and handlers][messages-guide]. | Needs an explicit pattern |
| Authorization | Sender, account authorization, and scoped PDA grants are separate. [Authorization][authorization-guide], [Execution engine][execution-full]. | Very good foundation |
| Public/private composition | The runtime checks crossing messages and their order. A loader call requires fully public execution. [Execution engine][execution-full], [Boundary replay][boundary-code] · [Loader placement][placement-checks]. | Strong differentiator |
| Delayed async | Private destinations can receive stored messages. A transaction can claim several publications before its root. Declared public destinations receive immediate delivery, subject to admission. [Messages and handlers][messages-guide], [Execution engine][execution-full]. | Useful, but semantically complex |
| Conventional per-actor mailbox | Not the general execution model. | Should not be added just to imitate Erlang |
| Backpressure | No application-level flow-control contract equivalent to stream systems. | Gap for high-volume async protocols |
| Request correlation | Manual. An application can avoid IDs by allowing a single outstanding read. [Request/reply primitives][messages-guide]. | Simple now, but limits protocol concurrency |
| Continuations | Manual through enums such as `Pending`. [Handler state and replies][messages-guide]. | Important ergonomics gap |
| Reentrancy guard | Manual through `Settling`. [Handler state and replies][messages-guide]. | Should become an SDK standard |
| Message schema versioning | Borsh bytes are part of the protocol. Collection runs the code deployed at collection time. [Async message contract][async-code]. | Major risk without tooling |
| Interface contracts | Rust types/IDL exist, but there is no first-class actor interface equivalent to a typed actor protocol. | Gap |
| Authority declaration | Guards reside in handlers and are not formally described as part of the interface. | Auditability gap |
| Resource/call budgeting | Developers reason manually about fan-out, call depth, state reads, and proving cost. | Gap |
| Lifecycle | No conventional `spawn/start/stop/supervisor`, because it does not fit the model. | Not necessarily a gap |
| Observability | Events and outcomes exist, but a high-level call/reply/authorization trace is not the primary contract. | Tooling gap |
| Upgrade safety | Deployment addresses survive mutable header updates. Pending messages still need compatible decoders. [Deployment and upgrades][programs-guide], [Version policy][version-policy]. | High priority |

## Related pages

- [Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols)
- [Execution cost and observability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability)
- [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation)

---

[Previous: Hybrid and deferred message examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation)

[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211
[programs-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L89-L158
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[transactions-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L227-L300
[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
[boundary-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L833-L977
[placement-checks]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1162-L1186
[async-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L324-L339
[version-policy]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/README.md#L77-L84
