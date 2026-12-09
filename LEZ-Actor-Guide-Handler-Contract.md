# Handler input, output, and proof

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Foundations](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#foundations) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [One invocation produces one transition](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Handler-Contract#one-invocation-produces-one-transition)
- [Bind the response to the delivered input](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Handler-Contract#bind-the-response-to-the-delivered-input)

## One invocation produces one transition

A handler receives `ReceiveInput`: the receiver, runtime sender, `is_authorized`, previous state, and message bytes. It produces a transition with new state, sync messages, async messages, events, and a validity window. Sender provenance comes from execution metadata. It does not come from an identity claimed in the user's payload. [Messages and handlers][messages-guide].

The runtime calls `ExecutionEnvironment::handle_message` and keeps staged state in the executor. The `TransitionView::staged_state` interface represents intermediate state produced earlier in the current execution. [Execution engine][execution-full].

An invocation consumes these input fields:

| Field | Meaning |
|---|---|
| `receiver` | The complete actor receiving this message. |
| `from: Option<Actor>` | Runtime-provided sender provenance. |
| `is_authorized` | Whether the receiver account is authorized for this invocation. |
| `pre_state` | This actor's current state, including earlier staged changes in this transaction. |
| `message` | Payload bytes to decode according to the application protocol. |

**Stable 0.4.0 and 0.4.1.** The rc3 field in the table becomes a method, `input.is_authorized()`, that tests membership of the receiving actor in `input.grants`. A caller can lend a held destination grant with `SyncMessage::with_lent_grant`. [Message and handler types](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L346-L451)

A transaction-authored synchronous root has `from: None`. When a stored message is the root, its recipient sees `Some(original_sender)`. A private transaction can also process claims before its main root. Each claim carries the original sender. An actor without stored state receives an empty `pre_state`. [Input contract][input-code] · [Entry construction][root-code].

The handler returns a `Response`:

| Field | Effect |
|---|---|
| `post_state` | Replaces actor state when present. `None` preserves it. |
| `sync_messages` | Requests synchronous deliveries. |
| `async_messages` | Requests deliveries that can execute now or become eligible private mailbox publications. |
| `events` | Produces event outputs, subject to execution placement. |
| `validity` | Restricts the transaction's valid block or timestamp range. |

The standard `actor_entrypoint!` processes guest input, decodes Borsh, and commits the transition. With the `raw` form, the handler decodes the payload. That form helps when the sender and current state determine the permitted message family. [Handler entrypoint][guest-entry], [entrypoint code][entrypoint-code].

## Bind the response to the delivered input

A committed `Transition` contains both input and response. The runtime compares the committed input with the delivery that it constructed. For a private application handler, the circuit verifies the receipt against that transition and its program image. The circuit runs the built-in native token directly. The standard entrypoint preserves this input echo. [Input echo][echo-guide] · [Private receipt check][private-receipt] · [Transition processing][transition-code].

These checks bind a delivery to the reported transition. The deployed program still defines which payloads and state changes it accepts. Handlers must check the expected sender, authority, and payload. For example, a reply can identify the configured inventory actor yet report a quantity outside the order’s permitted range. [Input echo checks][echo-guide] · [Authorization calculation][authorization-guide].

## Related pages

- [Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization)
- [Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols)
- [Schema compatibility and events](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events)

---

[Previous: Actors, deployments, and state ownership](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity)

[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[input-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L469
[root-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1144
[guest-entry]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L14-L33
[entrypoint-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L751-L778
[echo-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1305-L1328
[private-receipt]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/privacy_preserving_circuit/src/private_backend.rs#L59-L79
[transition-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1286-L1348
[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
