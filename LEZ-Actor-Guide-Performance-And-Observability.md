# Execution cost and observability

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Protocol design](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#protocol-design) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Define resource limits for each protocol](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability#define-resource-limits-for-each-protocol)
- [Trace the conversation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability#trace-the-conversation)

## Define resource limits for each protocol

In LabVIEW AF, many messages usually cause queue backlog or latency. LEZ has a different cost model. Messages can add serialization, guest executions, declared public actors, private witnesses, boundary evidence, and proving work.

Each public API should therefore document its complexity limits:

```text
max synchronous calls
max actors touched
max read/reply rounds
max async emissions
max public/private boundary crossings
max serialized continuation bytes
```

A coordinator can read policy and resource actors sequentially. Read/reply count grows linearly with the number of snapshots. Repeatedly serializing a growing continuation can make total byte and execution costs grow faster. For workloads of 50–100 reads, measure these costs before adopting this pattern.

Public handler invocations share one transaction cycle budget. Each invocation gets the remaining budget. The rc3 native loader also charges one cycle per byte of its input state and the actor states it reads. Private calls require witness data and proving work. [Public metering][budget-code] · [Loader charge][loader-charge] · [Private execution][private-mode].

Measure execution cycles and signed transaction size separately. For a public nonzero guest exit, rc3 includes the failing call’s cycle count. A panic or session-limit failure can consume the full cycle budget. The rc3 wallet’s public dry-run report reports measured cycles, the signed transaction size in bytes, fee information, and any simulated revert reason. A later submission can see different state. [Failure charge][failure-charge] · [Wallet report][wallet-report].

Estimate and test these limits for every public command:

- Synchronous call count and depth.
- Distinct actors and public participants.
- Read/reply rounds.
- Async emissions and possible promotions.
- Public/private crossings.
- Payload, state, and continuation size.

Sequential reads simplify reply correlation but add invocations and repeated state serialization. If many reads are necessary, measure cost before changing the conversation. Any batching design must preserve state ownership, sender checks, and the receiver's mutation invariants.

A persistent mailbox does not provide application flow control automatically. A high-volume deferred protocol must define acceptable work, admission rules, and receiver-side processing policy. It must tolerate recipients that do not collect promptly.

## Trace the conversation

A useful development trace includes receiver, sender, stage change, delivery mode, grant source, and execution cost. Debugging private-state traces requires an appropriate local environment. These traces should not become public telemetry by default.

The [inventory example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Inventory-Reservation) can produce a trace with these steps:

```text
Root   author → Order       Reserve(3)
State  Order                Ready → Waiting
Sync   Order → Inventory    ReadAvailability
Sync   Inventory → Order    AvailabilityReply(10)
State  Order                Waiting → Settling
Sync   Order → Inventory    ReserveStock(3)
State  Inventory            Available(10) → Available(7)
Sync   Order → Order        Complete
State  Order                Settling → Reserved
Commit application effects after transaction validation
```

The labels are illustrative. They do not specify a documented command or a promised built-in trace format.

## Related pages

- [Resource workflow example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow)
- [Inventory reservation example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Inventory-Reservation)
- [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation)

---

[Previous: Schema compatibility and events](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Resource workflow example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow)

[budget-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L104-L129
[loader-charge]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L512-L536
[private-mode]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L748-L829
[failure-charge]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L500-L512
[wallet-report]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2269-L2309
