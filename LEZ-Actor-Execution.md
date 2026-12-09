# How actors settle one operation

An Order actor asks an Inventory actor to reserve 3 of its 10 available units. Order owns the order record. Inventory owns the stock count. To finish, both actors must accept their part of the change. This illustrative protocol uses the rules of LEZ `v0.4.0-rc3` at `bafd07be`. [Original reservation scenario](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Inventory-Reservation)

## Identify the actor that owns the state

LEZ identifies each actor by its account and deployed program. Two programs can keep separate actor states on the same account. The program address identifies a deployment. The image ID identifies its executable code. Order therefore records the full Inventory actor, including its deployment address. [Actor identity](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211)

A handler directly reads its own state. To learn how many units remain, Order sends Inventory a message. Inventory chooses which fields to return. The reply starts a new invocation of Order. Local variables from its first invocation are gone. [Handler input and response](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L449)

## Follow the reservation

```mermaid
sequenceDiagram
    participant U as Order owner
    participant O as Order actor
    participant I as Inventory actor
    U->>O: Reserve 3
    O->>O: Save request and expected sender
    O->>I: Read availability
    I-->>O: 10 units available
    O->>O: Check reply and enter Settling
    O->>I: Reserve 3 for this order
    Note over I: Check caller and stock, then stage 7 available
    O->>O: Complete
    Note over O,I: On success, commit both changes
```

1. The transaction declares both public actors. LEZ checks public account admission separately. A valid program-derived address seed can admit its account during delivery. An actor declaration grants no spending authority.
2. Order accepts the owner’s direct request only if `input.from.is_none()` and `input.is_authorized`. It saves the quantity and the expected Inventory actor in a pending phase.
3. Order accepts the availability reply only in that phase. It checks the account and program in `input.from` before it uses the quantity.
4. Order enters `Settling` and requests the reservation. Inventory checks the caller and *current* stock before it reduces availability to 7. The earlier reply gave Order a snapshot. Inventory still decides whether the change can proceed.
5. Order accepts its self-sent `Complete` only in `Settling`. It records the reservation. LEZ can then commit the application changes if the transaction passes its remaining checks. [Authorization rules](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1468) · [Transaction rules](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1172-L1216)

| Term | Meaning in this example |
| --- | --- |
| Pending | Order saved the request and knows whose reply it expects. |
| Settling | Order chose an outcome and restricts incoming messages while required effects run. |
| Staged | LEZ holds a provisional state change. A later invocation of the same actor can see it in this transaction. |
| Committed | Transaction checks succeeded and LEZ applied the changes. |

Both a pending phase and a `Settling` phase can be staged. These phases belong to Order. LEZ supplies transaction atomicity. If Inventory refuses the reservation, the application records neither the reservation nor the stock change. A chargeable failed public transaction can still incur fees and advance signer nonces. In a hybrid transaction, a chargeable public failure can retain the fee effects if the proof supplies a fee fallback. [Public failure](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L132-L179) · [Hybrid fee fallback](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L317-L326)

## Choose when the receiver must act

Order emits two synchronous messages in one response. Inventory receives the reservation first. LEZ completes that delivery and its descendants before it delivers `Complete` to Order. For each response, synchronous messages precede asynchronous messages from that same response. An asynchronous child of Inventory can therefore run before Order receives `Complete`. [Executor order](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1348-L1403)

An asynchronous message can run immediately for a declared public actor or a participating private actor selected for immediate delivery. It keeps applicable transaction credentials and drops inherited program-derived address grants. A signer’s account credential can apply to several actors under that account. Each receiving program must enforce its caller and spending rules. [Delivery and grant rules](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L2580-L2637)

**Reservation on stable 0.4.0 and 0.4.1.** Order checks `input.is_authorized()` on its signed root. If Inventory needs a grant, Order must hold and attach that actor's grant on the synchronous request or supply a valid PDA seed for the target. A promoted asynchronous notice carries no grants. Inventory can still authenticate Order as its sender. [Grant construction](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1316-L1338) · [Grant attachment and promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528)

## Decide what a later or public message may reveal

Suppose Order also sends an optional notice to a private recipient. LEZ can publish this notice if the private address has a valid recovery binding. The recipient can collect it in a later transaction. A later refusal cannot reverse the reservation. Omitting a public actor from the transaction does not give that actor a mailbox. [Private accounts and collection](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L568)

A public sender’s mailbox publication exposes the sender, destination address, and payload. A sealed publication from a private sender contains a commitment and an encrypted note. Calls across the public/private boundary expose addresses, message bytes, and the disclosed authorization data. Send only the fields the recipient needs. [Clear publications](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L267-L296) · [Sealed message fields](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/sealing.rs#L15-L29) · [Public boundary check](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L919-L942)

LEZ prevents a second collection of the same publication. Two publications can still carry the same reservation notice. If a notice triggers an effect, check the sender, operation ID, expiry, and current state before applying it. [Mailbox protocol](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/state/tests/pending_messages.rs#L1017-L1064)

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
