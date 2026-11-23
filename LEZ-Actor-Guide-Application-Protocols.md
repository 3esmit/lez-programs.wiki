# Application protocols for LEZ 0.4

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Protocol design](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#protocol-design) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Express an operation as one intent](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols#express-an-operation-as-one-intent)
- [Separate four protocol categories](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols#separate-four-protocol-categories)
- [Save continuations in explicit states](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols#save-continuations-in-explicit-states)
- [Guard operations that call other actors](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols#guard-operations-that-call-other-actors)
- [Stage settlement before external effects](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols#stage-settlement-before-external-effects)

## Express an operation as one intent

Prefer a domain operation with explicit limits:

```text
ProcessBatch {
    source_store,
    result_store,
    units_in,
    min_units_out,
    deadline
}
```

Avoid an equivalent protocol built from generic setters:

```text
SetSource(...)
SetDestination(...)
SetQuantity(...)
SetConstraints(...)
ExecuteBatch
```

The domain operation expresses atomic intent. Separate setters introduce artificial intermediate states and temporary invariants. This lesson also applies to NI AF and classic actor systems. Messages should define a protocol rather than disguise shared memory. In LEZ, each additional round trip can also increase the execution tree and affect the proof.

## Separate four protocol categories

The report recommends one convention across LEZ programs:

```rust
pub enum CommandV1 { ... }       // supported external input
pub enum InternalV1 { ... }      // protocol messages between deployment actors
pub enum ReplyV1 { ... }         // authenticatable replies
pub enum EventV1 { ... }         // non-executable observation
```

An application can assign these roles to `Message`, `Internal`, `StateReply`, and messages for its ledger or statistics dependencies. The name `Internal` should never imply safety by itself. Use the runtime sender and current phase to select the message family that the handler can decode. [Messages and handlers][messages-guide].

Use this handling sequence:

```text
1. Inspect the current state.
2. Inspect the runtime sender.
3. Determine the permitted message family.
4. Decode that family.
5. Validate the complete sender.
6. Validate the required authorization/capability.
7. Apply the transition.
```

This sequence reduces cross-protocol confusion. It avoids relying only on Borsh decode failure to reject the wrong message family.

## Save continuations in explicit states

Serialized `Pending` state is a valid continuation pattern for 0.4. As a protocol grows, the report recommends avoiding one large `Pending` with many `Option<T>` values.

Once a protocol has more than a few stages, prefer an explicit state representation:

```rust
enum CoordinatorState {
    Ready(CoordinatorData),

    ReadingPolicy {
        coordinator: CoordinatorData,
        request: Operation,
        expected: Actor,
    },

    ReadingSource {
        coordinator: CoordinatorData,
        request: Operation,
        policy: PolicySnapshot,
        expected: Actor,
    },

    ReadingBuffers {
        ...
    },

    Settling {
        next: CoordinatorData,
        settlement_id: SettlementId,
    },
}
```

This representation is preferable to a continuation whose stage depends on optional fields:

```rust
Pending {
    policy: Option<_>,
    coordinator: Option<_>,
    resources: Vec<_>,
    remaining: Vec<_>,
    ...
}
```

Explicit variants make impossible states harder to represent. `ReadingSource` cannot accidentally lack its policy snapshot. `Settling` cannot be confused with a read-reply stage.

Allowing one outstanding request per actor can keep `Pending` relatively simple. This is a useful starting point. Adding request IDs and concurrency only to imitate other frameworks introduces avoidable ordering/correlation problems. Avoiding that unnecessary protocol concurrency prevents an entire class of such bugs.

## Guard operations that call other actors

Use reentrancy guards for every operation with external effects. The practical rule is:

```text
If the actor publishes new stable state
and then calls external actors,
assume callbacks/reentrancy.
```

The following is a particularly suitable LEZ pattern:

```text
Ready
  ↓ validate / compute
Settling(next_state)
  ↓ external calls
Settling(next_state)   // callbacks rejected or strictly permitted
  ↓ self Complete
Ready(next_state)
```

`Settling` means that external calls remain in progress. Only the actor's own completion should restore the stable state. The dispatcher must enforce that rule.

The report recommends rejecting callbacks during `Settling` by default. A small allowlist can admit messages explicitly safe for reentry. Do not allow “any message that does not mutate much”.

Depth-first scheduling makes this guard important. An external call can finish its entire subtree before the caller executes its next sibling. [Execution engine][execution-full].

## Stage settlement before external effects

LEZ needs an adapted checks-effects-interactions sequence:

```text
Authenticate inputs/replies
        ↓
Validate all invariants
        ↓
Compute entire intended stable state
        ↓
Stage Busy/Settling(next stable state)
        ↓
Emit narrowly scoped external effects
        ↓
Self-completion last
```

Keep the actor in `Settling` until every required effect completes. Use synchronous calls when the receiver must run now. An outer synchronous call can still produce a deferred asynchronous child. Use asynchronous notifications when the protocol permits later collection.

If a required effect uses an asynchronous credit, require an authenticated acknowledgment in the same transaction. A prior synchronous subtree can dispatch the credit. A final synchronous sibling can require its acknowledgment. An error during later collection cannot revert the transaction that published the message. [Resource workflow](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow#execute-a-batch-with-atomic-resource-movements) · [Message scheduling][execution-full].

## Related pages

- [Handler input, output, and proof](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Handler-Contract)
- [Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization)
- [Resource workflow example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow)

---

[Previous: Public and private execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Schema compatibility and events](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events)

[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
