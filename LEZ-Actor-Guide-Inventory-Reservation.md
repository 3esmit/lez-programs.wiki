# Inventory reservation example

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Worked examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#worked-examples) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

## Reserve inventory

This application example uses two public actors. Order runs on its owner's account and stores the full Inventory actor identity. The owner signs. Order accepts its root command only when `is_authorized` is true and `from.is_none()`. The transaction declares both actors and satisfies public admission for both accounts. Inventory enforces its own caller policy and stock invariant.

The owner requests 3 units from Inventory, which currently has 10 available units. Order requests availability first. It then asks Inventory to reserve the requested quantity.

```mermaid
sequenceDiagram
    participant U as Transaction author
    participant O as Order actor
    participant I as Inventory actor
    U->>O: Reserve 3 units
    Note over O: Check owner policy<br/>Store Waiting with expected Inventory actor
    O->>I: ReadAvailability
    I->>O: AvailabilityReply with 10 units
    Note over O: Authenticate reply<br/>Validate quantity<br/>Stage Settling
    O->>I: ReserveStock for this order
    Note over I: Check caller and current stock<br/>Stage available stock of 7
    O->>O: Complete
    Note over O: Restore stable Reserved state<br/>Transaction checks still determine commit
```

An availability reply does not reserve stock. Inventory checks current state when it processes `ReserveStock`. The read informs Order's decision without bypassing Inventory's mutation checks.

All arrows between actors in this example are synchronous. The final self-call checks the sender and the settlement phase. Successful settlement commits the reservation and stock change together. If Inventory refuses, both application changes revert. An included chargeable public failure still incurs a fee and advances signer nonces. [Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity).

## Related pages

- [Actors, deployments, and state ownership](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State)
- [Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols)
- [Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity)
- [Execution cost and observability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability)

---

[Previous: Resource workflow example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Hybrid and deferred message examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples)
