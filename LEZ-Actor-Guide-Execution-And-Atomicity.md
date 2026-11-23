# Transaction execution and failure

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Foundations](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#foundations) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Execute each subtree before its sibling](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity#execute-each-subtree-before-its-sibling)
- [Replies cause another invocation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity#replies-cause-another-invocation)
- [Distinguish atomicity, reentry protection, and completion](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity#distinguish-atomicity-reentry-protection-and-completion)
- [Apply the exact validity bounds](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity#apply-the-exact-validity-bounds)

## Execute each subtree before its sibling

The executor maintains a LIFO `work_stack`. It completes each delivery and its descendants before it processes the next sibling. [Execution engine][execution-full].

Consider this message tree:

```text
A
 ├─sync→ B
 │        └─sync→ C
 └─sync→ D
```

Its logical order is:

```text
A
B
C
logical return to B
logical return to A
D
```

The corresponding graph is:

```mermaid
flowchart TD
    A["A: emits sync B, then sync D"] --> B["B: emits sync C"]
    A --> D["D"]
    B --> C["C"]
```

Invocations occur in the order `A → B → C → D`. For one response, sync messages execute in listed order before that response's promoted async messages. Each delivery's subtree completes before its next sibling. [Scheduling code][scheduling-code].

In a private execution with claims, rc3 processes those claims in list order, then the main root and its subtree. The optional private fee transfer follows the root. Each of these entries can have its own message tree. [Entry order][entry-sequence].

If C fails, D does not execute. An async delivery promoted by B can execute inside B's subtree before D. This is not a global rule that all sync messages precede all async messages. An unpromoted publication does not execute its receiver in this transaction. [Work stack and traversal][execution-code], [promotion scheduling][scheduling-code].

## Replies cause another invocation

B does not provide a direct `return value` to A. If A needs information, B sends A a reply message. The reply causes another invocation of A. [Messages and handlers][messages-guide].

The first invocation's Rust local variables no longer exist when the reply arrives. A later invocation must recover any context it still needs. A `Pending` value stores that context in the actor’s staged state.

Continuation state is part of LEZ protocol logic, rather than a workaround for one application. Any nontrivial request/reply protocol with multiple external reads eventually needs an explicit continuation or an equivalent SDK-generated abstraction. For example:

```text
state = Ready(...)
state = WaitingForFoo { original_request, expected_actor, ... }
state = WaitingForBar { ... }
state = Settling { ... }
```

The same actor can run more than once in a transaction. A later invocation can observe state staged by an earlier invocation. LEZ must therefore treat reentrancy as an architectural property. Two threads do not run on the actor simultaneously, but callbacks can reenter it as the call tree expands.

This behavior is closer to reentrant smart-contract calls than to two Erlang actors processing mailboxes simultaneously. An invocation is a transition, not an independent thread turn.

## Distinguish atomicity, reentry protection, and completion

Public execution returns a `PublicOutcome` with final states, events, and async messages. The transaction applies that outcome as a unit. An execution failure discards the operation's state changes. [Execution engine][execution-full], [Transactions][transactions-guide].

`Settling` and a self-sent `Complete` solve different problems. They prevent callbacks from treating an actor as stable while external effects remain in progress.

```text
transaction atomicity
    ≠
reentrancy protection
    ≠
protocol completion marker
```

The runtime provides transaction atomicity. `Settling` protects against reentry. `Complete` marks protocol completion. These responsibilities remain separate.

A chargeable public action failure discards its actor changes, events, and mailbox publications. Settlement retains the fee and advances the signers’ nonces. The metered path returns the reason in `ExecutionCharge.revert`. A malformed signature fails before execution. A non-chargeable structural error rejects the candidate block. [Public failure handling][charged-failure-code] · [Settlement output][settlement-code].

A hybrid transaction has a separate rule. A chargeable failure in its public part can use a fee fallback supplied by the proof. The fallback spends the payer’s nullifier, commits the payer’s post-fee note, and replays the fee crossing. It retains the payer’s recovery binding if present. Without a valid fallback, the failure remains an error. [Hybrid fee fallback][fee-fallback].

A delayed async receiver executes in a later transaction. Receiver failure cannot reverse the sender's earlier committed transaction. If completion must be atomic, arrange for the required actors to participate in the same transaction. [Delayed delivery contract][async-code].

## Apply the exact validity bounds

Handlers contribute block and timestamp windows. The runtime intersects them. An empty intersection fails. Settlement checks the result against the transaction's block and timestamp. The bounds are `[from, to)`: inclusive at the lower bound and exclusive at the upper bound. [Validity types][validity-code], [settlement validation][settlement-code].

```text
Handler A: [100, 160)
Handler B: [120, 180)
Combined:  [120, 160)
```

Here, 120 is valid and 160 is not. An application with an inclusive user deadline must explicitly convert that policy and handle integer limits. It must not silently change the runtime upper bound's meaning.

## Related pages

- [Immediate message delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Message-Delivery)
- [Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols)
- [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation)

---

[Previous: Handler input, output, and proof](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Handler-Contract) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization)

[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[scheduling-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1349-L1403
[entry-sequence]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1145
[execution-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L407-L425
[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[transactions-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L227-L300
[charged-failure-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L132-L192
[settlement-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L571-L613
[fee-fallback]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L403-L474
[async-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L324-L339
[validity-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L591-L628
