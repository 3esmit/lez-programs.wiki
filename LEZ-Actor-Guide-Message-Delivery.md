# Immediate message delivery

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Authority and delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#authority-and-delivery) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

## Interpret sync and async in transaction terms

An `AsyncMessage` can execute immediately when its destination is declared public or selected for valid private promotion. Otherwise, an eligible private message may persist for later collection. An undeclared public actor does not simply receive deferred mail.

The executor records publication candidates separately. Settlement determines whether they are valid publications. [Messages and handlers][messages-guide], [Execution engine][execution-full].

These distinctions are fundamental:

```text
sync      ≠ blocking thread call
async     ≠ background task
mailbox   ≠ the normal mailbox of every actor
```

The following conceptual names describe the semantics more precisely:

```text
SyncMessage        = transaction-bound call
AsyncMessage       = deliver-now-or-persist-private-message
```

The SDK and IDL should emphasize this distinction more clearly, even if compatibility requires the existing names.

| Delivery case | Behavior | Protocol implication |
|---|---|---|
| Sync to a declared, admitted public actor | Executes inside the transaction. | Failure prevents application settlement. |
| Sync to a participating private actor | Executes through the private execution context. | The transaction must supply the necessary private execution evidence. |
| Sync to an unavailable private actor | Cannot complete this transaction. | Use a deferred protocol if participation cannot be arranged. |
| Async to a declared, admitted public actor | Executes immediately in the transaction. | It retains transaction credentials. It starts without inherited PDA grants. |
| Async to a selected, participating private destination | Executes immediately through promotion. | Correctness must account for the selected execution context. |
| Async to an eligible private destination without promotion | Becomes a mailbox publication if publication validation succeeds. | Sending and receiving occur in separate transactions. |
| Omitted public destination | Not a general deferred-public-call mechanism. | Declare required public participants and satisfy admission rules. |

**Stable 0.4.0 and 0.4.1.** In the immediate async rows above, the promoted delivery carries an empty grant set and no PDA seeds, even when the transaction signer holds the destination actor. The credit handler can authenticate the sending actor. [Promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1504-L1528) · [Stable actor grants](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy)

Sources: [delivery order][scheduling-code], [public declarations][public-context], [account admission][admission-code], [publication validation][publication-code].

```mermaid
flowchart TD
    M["AsyncMessage"] --> P{"Declared public actor?"}
    P -->|"yes"| NOW["Execute now<br/>subject to admission and execution checks"]
    P -->|"no"| Q{"Private execution selected and available?"}
    Q -->|"yes"| PRIVATE["Promote into current execution"]
    Q -->|"no"| E{"Eligible private publication?"}
    E -->|"yes"| STORE["Store after publication validation"]
    E -->|"no"| FAIL["Delivery cannot settle as requested"]
```

Use sync when correctness requires the receiver to accept an effect in the same transaction. Use async when the protocol permits independent processing later. An immediate async path can be atomic. The name “async” does not guarantee that immediate path.

A publication candidate is not yet a committed stored message. For a public sender, an unbound destination can produce `UnboundAsyncDestination`. Do not equate an executor queue entry with successful storage. [Publication checks][publication-code].

For example, a source can debit an amount, dispatch an async credit inside a synchronous child, then check for acknowledgment in the next synchronous sibling. If delivery is deferred, the acknowledgment is absent. The final check fails and the application debit and publication both roll back. The recipient must acknowledge only after it accepts the required effect. This is an application protocol. [Delivery order][scheduling-code] · [Settlement checks][publication-code].

Choose delivery according to failure and authority requirements:

| Need | Delivery |
|---|---|
| The effect must participate in the same commit/rollback | Use `SyncMessage`, or require an authenticated acknowledgment of immediate async delivery before completing the transaction. |
| Must carry a scoped PDA grant | `SyncMessage` |
| Must read state and receive a reply now | `SyncMessage` |
| A third party's private destination may be unavailable | `AsyncMessage` |
| A notification can be processed later, and independent failure is acceptable | `AsyncMessage` |
| “I want parallelism” | Neither one alone |
| “I want to reduce call depth” | Redesign the protocol. Do not use async blindly |

## Related pages

- [Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity)
- [Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox)
- [Hybrid and deferred message examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples)

---

[Previous: Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox)

[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[scheduling-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1349-L1403
[public-context]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L46-L68
[admission-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1190-L1210
[publication-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L569
