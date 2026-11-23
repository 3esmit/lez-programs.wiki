# Hybrid and deferred message examples

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Worked examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#worked-examples) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [A private initiator and public coordinator](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples#a-private-initiator-and-public-coordinator)
- [A private async notification](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples#a-private-async-notification)

## A private initiator and public coordinator

Consider a private initiator that calls a public coordinator. Two checks establish what the coordinator returned.

```text
Proof       Private initiator → recorded call to public coordinator
            Predicted reply → private continuation

Validation  Replay public coordinator → actual reply
            Compare actual reply with the entry in the proof
```

RC3 records crossings as `BoundaryStep`. The prediction must name a declared public sender and a witnessed private recipient. If the next boundary entry describes a public-to-private delivery, a difference in the live delivery gives `CrossMessageMismatch`. A missing or misplaced entry can give `BoundaryMismatch`. [Prediction checks][private-grants-code], [boundary replay][boundary-code].

This suggests a mandatory boundary-validation test for every hybrid protocol:

```text
Changing a single destination/amount/message byte
in the public→private delivery
must invalidate boundary/proof reconciliation.
```

Extensive public-actor tests do not establish coverage of every private route. Test the relevant private and hybrid conversations explicitly.

## A private async notification

A notification that does not need atomic settlement can use this flow:

```text
Public/Private Actor A
   → async → private Actor B
```

If private actor B participates and the execution promotes its message, B executes in the same transaction. Otherwise, durable publication can succeed if the sender meets the recovery or sealing requirements. RC3 keeps separate promotion indexes for public and private sends. [Execution engine][execution-full], [public publication][publication-code], [private sealing][sealed-message].

B should act as a durable consumer:

```text
decode version
check sender
check expiry
check idempotency/dedup if protocol demands
validate current state independently
apply or classify as obsolete
```

Never assume the following:

```text
“because A sent successfully, B already applied it”
```

This difference from synchronous settlement is central to the notification protocol.

## Related pages

- [Public and private execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution)
- [Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox)
- [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation)

---

[Previous: Inventory reservation example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Inventory-Reservation) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Capabilities and remaining gaps](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Capabilities-And-Gaps)

[private-grants-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L713-L742
[boundary-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L833-L977
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[publication-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L569
[sealed-message]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/sealing.rs#L15-L65
