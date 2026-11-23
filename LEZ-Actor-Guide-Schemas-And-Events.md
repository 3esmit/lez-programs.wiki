# Schema compatibility and events

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Protocol design](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#protocol-design) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Preserve the meaning of published bytes](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events#preserve-the-meaning-of-published-bytes)
- [Document more than the layout](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events#document-more-than-the-layout)
- [Keep events separate from execution messages](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events#keep-events-separate-from-execution-messages)

## Preserve the meaning of published bytes

Borsh enum discriminants and field order define the wire protocol. A destination can collect a stored asynchronous message after its program upgrades. The executor uses the program deployed at the destination when delivery occurs. A program with pending messages must preserve a safe handling path for those bytes. [Asynchronous message contract][async-code].

The recommended protocol rules are:

```text
Never reorder published variants.
Never change the meaning of existing bytes.
Never reuse a discriminant.
Prefer append-only changes when compatible.
For a semantic change, introduce V2.
```

For example, use versioned variants:

```rust
enum Message {
    V1(CommandV1),
    V2(CommandV2),
}
```

Alternatively, use an explicit envelope:

```rust
struct ProtocolEnvelope {
    protocol_id: [u8; 8],
    version: u16,
    payload: Vec<u8>,
}
```

For persistent async messages, the report also recommends a `not_after`/validity policy when old messages are dangerous.

The rc3 program loader provides a concrete compatibility fixture. Its message variants are `WriteSegment`, `CreateHeader`, and `UpdateHeader`, in that order. If a new variant precedes `WriteSegment`, Borsh changes the tag of each existing variant. A byte-level test should encode an old request and check the exact tag. [Loader message definitions][loader-messages].

## Document more than the layout

An IDL can describe message and state layouts for tools. It does not replace sender checks, receiver authorization, or state-machine validation. A schema entry does not establish that every caller may send the message.

Document these parts of each message contract:

| Contract item | Example question |
|---|---|
| Wire identity | Which version and variant select the message? |
| Accepted state | Can this message run while another operation is waiting? |
| Sender policy | Must the sender match one actor or a trusted deployment? |
| Receiver authority | Does the operation require `is_authorized`? |
| Delivery mode | Must the receiver participate now, or may it collect later? |
| External effects | Which actors, grants, and callbacks can execution involve? |
| Compatibility | How does a new deployment handle old stored messages and state? |

This table defines documentation obligations. It does not assert that the current IDL automatically represents or enforces every item.

## Keep events separate from execution messages

Events provide observations. Messages drive execution. Combining those roles creates ambiguity about races and provenance. The executor treats events and async messages as different outcome classes. [Execution engine][execution-full].

Use events for observations such as:

```text
BatchCompleted
CapacityAdded
AuthorityChanged
```

Use messages for operations such as:

```text
MoveUnits
RegisterWeight
ReadState
Complete
```

Only public execution contributes published program events. The runtime discards private handler events. A whole-execution simulation can reveal diagnostics that do not appear in the committed private transaction. Do not treat simulation output as a mechanism for privacy-preserving notifications. [Private event mode][private-events-code], [public event mode][public-events-code].

If a private operation needs a public announcement, explicitly send the permitted information to a public actor. After validating the message, that actor can emit an event. Both the public message and event reveal their contents. [Event visibility][events-guide], [boundary disclosure][privacy-guide].

## Related pages

- [Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox)
- [Public and private execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution)
- [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation)

---

[Previous: Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Execution cost and observability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability)

[async-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L324-L339
[loader-messages]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L25-L46
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[private-events-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L748-L757
[public-events-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L875-L887
[events-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L727-L746
[privacy-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L470-L515
