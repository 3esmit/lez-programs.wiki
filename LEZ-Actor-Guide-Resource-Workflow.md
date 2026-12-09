# Resource workflow example

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Worked examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#worked-examples) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Coordinate a resource-processing workflow](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow#coordinate-a-resource-processing-workflow)
- [Keep a shared denominator authoritative](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow#keep-a-shared-denominator-authoritative)
- [Execute a batch with atomic resource movements](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow#execute-a-batch-with-atomic-resource-movements)

## Coordinate a resource-processing workflow

Consider a service that accepts input resources and delivers results according to a configured policy. The coordinator reads authoritative state, calculates the intended movements, and records observations. Ledger owns the resource mutations. Statistics owns the observation history.

This design applies LEZ's actor model instead of copying a contract that directly receives every participant's state. Actors exchange authenticated messages and scoped grants. Each expected reply identifies both account and program. Required effects settle within one transaction.

The following choices define the example:

- **Separate policy from operational state.** A policy actor holds namespace rules and shared dependencies. The coordinator holds workflow invariants and recorded allocations. This reduces duplication while preserving ownership.
- **Keep resource mutations in Ledger.** Coordinator should not duplicate Ledger's increase, decrease, and registration rules. It calculates intent, and Ledger executes the authorized changes.
- **Authenticate both identity fields.** The same account under another program deployment is a different counterparty.
- **Give each resource role its own seed.** Operational buffers, the protected baseline, and overhead stores have separate capabilities.
- **Keep one read outstanding.** One active read in `Pending` is a conservative choice that limits correlation complexity.
- **Protect external calls with `Settling`.** A final self-sent `Complete` restores the saved stable state after preceding subtrees finish.
- **Keep required effects atomic.** The operation should not appear complete if Ledger or Statistics rejects it. Require each destination to accept its credit in the same transaction. A synchronous call to Ledger alone cannot enforce acceptance by the next actor.
- **Limit conclusions drawn from mocks.** A statistics mock can check integration and failure propagation. It does not establish production behavior for time-weighted aggregates. It also does not establish observation accumulation or the correctness of historical results.

These are application choices built from the documented handler, identity, and transaction primitives. [Actor model][actors-guide], [message handlers][messages-guide], [transaction semantics][transactions-guide].

## Keep a shared denominator authoritative

Suppose Ledger permits participants to reduce their allocation weights directly. A participant can then reduce the authoritative total while Coordinator retains its cached `total_weight`. The values diverge. Later proportional allocations may use a stale denominator.

Whether direct reductions are allowed, and how they affect the remaining participants, are explicit protocol choices. The coordinator's cached value does not become authoritative merely because the coordinator uses it for calculations.

The general rule is conditional: if another actor owns a mutable variable, do not treat a copy as authoritative without a protocol that preserves equivalence.

Three plausible approaches are:

| Solution | Safety | Cost | Recommendation |
|---|---:|---:|---|
| Read the authoritative total weight before a relevant operation | High | +1 read/reply | Best immediate correction |
| Make Coordinator the exclusive authority for weight registration and reduction | High if Ledger can express this | Lower runtime cost | Good if these are the intended semantics |
| Maintain a cache + reconciliation | Medium | More complexity | Avoid |

The preferred design reads the authenticated total or explicitly controls every operation that changes it. A restricted-update design could combine these properties:

- Coordinator authorizes registration of allocation weights.
- Direct participant actions do not change the effective total outside the protocol.
- Critical operations can still validate the total when the threat justifies the cost.

Continuation complexity needs the same explicit treatment. Reduce `Option` use inside `Pending` as added operations make stages difficult to audit. A small continuation can use `policy: Option`, `coordinator: Option`, `remaining`, and similar fields. As complexity grows, an enum with one variant per stage becomes preferable.

The report also recommends an internal `operation_id` only for tracing, not to enable concurrency yet. One possible representation is:

```rust
struct OperationId([u8; 16]);
```

The application can derive an ID from explicit operation data and include it in a trace or event. The rc3 handler receives no transaction ID. An operation ID neither proves caller authority nor guarantees uniqueness.

## Execute a batch with atomic resource movements

In this example, `ProcessBatch` specifies source and result stores, input units, minimum accepted output, and a deadline. The application policy determines the permitted relationship between input and output. These are illustrative message fields, not runtime APIs.

Callbacks observe staged state. Each application state must therefore define the messages it accepts.

```mermaid
stateDiagram-v2
    Ready --> Pending: Start operation and request state
    Pending --> Pending: Authenticate reply and request next state
    Pending --> Settling: Validate snapshots and stage effects
    Settling --> Ready: Exact self-sent Complete
```

The diagram assumes successful handlers. Failure of a required effect aborts the application transaction under the [rollback rules](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity#distinguish-atomicity-reentry-protection-and-completion).

In the public example, the transaction author signs for the source account. This gives the Ledger actor at that account receiver authority for the debit. Coordinator identifies its result buffer by its program-derived address and supplies the buffer seed on that debit. The Ledger actor at each destination checks the credit sender. Declaring a destination as a participant does not authorize a debit there.

The operation begins with stable coordinator state and a direct request:

```text
Stable state:
Ready(C0)

Transaction author
  → Coordinator : ProcessBatch(req)

Coordinator:
  require direct root (input.from is None)
  validate request and required application authority
  state := Pending::ReadPolicy {
      coordinator: C0,
      request: req,
      expected: Actor(policy_id, coordinator_program)
  }
  sync → Policy/Coordinator : ReadState
```

The policy reply advances the continuation:

```text
Policy/Coordinator
  → Coordinator : StateReply(policy)

Coordinator:
  require input.from == expected
  validate/configure next stage
  state := Pending::ReadSource { ... }
  sync → Ledger(source_store) : ReadState
```

The coordinator continues until all required snapshots are available. It validates identities, current quantities, user limits, and the application invariant before constructing effects:

```text
validate:
  deadline
  resource identities
  buffer identities
  available units >= recorded allocations
  input quantity and minimum accepted output
  overhead arithmetic
  application invariant

compute:
  next_state
  resource movements
  statistics update

state := Settling(next_state)

sync → Ledger(source)         decrease and require credit
    ├─ sync → self            dispatch async increase to input buffer
    │    └─ on delivery       buffer credits units and acknowledges source
    └─ sync → self            require matching acknowledgment
sync → Ledger(resultBuffer)   decrease with buffer PDA grant
    ├─ sync → self            dispatch async increase to result store
    │    └─ on delivery       result store credits units and acknowledges buffer
    └─ sync → self            require matching acknowledgment
sync → [overhead movements]
sync → Statistics(workflow)  RecordCurrentSample with scoped grant
sync → self                 Complete
```

In this example, Ledger records the expected destination, amount, and pending acknowledgment before dispatch. Each destination sends a synchronous acknowledgment after its credit succeeds. Ledger checks the sender's full actor identity and the active phase. The final self-call rejects a missing acknowledgment. These messages and checks belong to the application.

The executor processes synchronous siblings before promoted asynchronous deliveries from the same response. Put the asynchronous credit in the first synchronous subtree. Put the final check in the next sibling. A deferred credit then leaves the acknowledgment missing, so the operation fails. [Scheduling][scheduling-code].

For immediate public delivery, declare the exact destination actor and satisfy admission for its account. Private delivery requires valid promotion. If the public sender leaves a credit for later collection, publication requires a recovery binding for the destination. Publication alone says nothing about acceptance. [Execution engine][execution-full], [publication validation][publication-code].

On rc3, promoted asynchronous increases drop inherited PDA grants and retain independent transaction credentials. A destination must authenticate Ledger's credit message under its own protocol. The buffer grant applies to the debit. It does not convey authority to spend the destination's units. [Async authority reset][async-auth-code], [receiver authorization][authorization-guide].

**Stable 0.4.0 and 0.4.1.** The promoted increase carries no grants. Ledger must pass the required grant or seed on the synchronous debit. The destination still checks Ledger as the sender of the increase. [Grant attachment and promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528)

Depth-first execution completes each subtree before the next sibling. [Execution engine][execution-full]. The final `Complete` must require:

```text
input.from == self Actor
state == Settling(_)
message == Internal::Complete
```

Its only action is this transition:

```text
Settling(next_state) → Ready(next_state)
```

The transaction remains the commit unit. If a subtree fails, `Complete` does not make partial execution successful. [Transactions][transactions-guide].

## Related pages

- [Actors, deployments, and state ownership](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State)
- [Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization)
- [Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols)
- [Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity)

---

[Previous: Execution cost and observability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Inventory reservation example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Inventory-Reservation)

[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211
[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[transactions-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L227-L300
[scheduling-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1349-L1403
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[publication-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L569
[async-auth-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1372-L1402
[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
