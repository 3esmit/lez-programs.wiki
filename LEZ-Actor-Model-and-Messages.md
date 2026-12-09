# The LEZ actor model and message processing

A LEZ actor owns one state entry. A transaction delivers a message to that actor. The deployed program handles the message, can replace the entry, and can send messages to other actors. The transaction determines which effects commit together. An actor can keep state between transactions without running a background process. [Accounts and actors][actors] · [Message handling][messages]

This chapter describes LEZ `v0.4.0-rc3`, commit `bafd07be0701398f9bc435f73ab05e9a7936c301`. The original research at `616256b9` supplies the comparison with other actor systems. The runtime references below point to rc3. [Release][tag] · [Original research and its scope](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Architecture-Report)

## Which state can the handler change?

The address is `(account_id, program_account_id)`. The first field selects the account. The second selects the deployment that owns one state entry on that account. For example, `(alice, token)` and `(alice, registry)` have separate states. A registry handler must send a message to the Token actor to request its balance. Anyone can inspect public account data outside the handler. [Actor storage][actors]

The program loader stores a header at the deployment address. In rc3, the loader tags the stored value as `LoaderEntry::Header` or `LoaderEntry::Segment`. The header identifies the executable by its `image_id`. Two deployments of the same image have different actor addresses. An upgrade can change the image behind a mutable header. A protocol that trusts a sender must check the expected deployment and consider its upgrade rules. [Header and immutability][programs] · [Loader entry tags][loader]

## What crosses the handler boundary?

| Native interface | What the program receives or returns |
| --- | --- |
| `ReceiveInput` | `receiver` identifies the actor. `from` identifies the sender as presented by the runtime. `is_authorized` reports authority over the receiver account for this invocation. |
| `pre_state` and `message` | The handler sees its own current state and the delivered bytes. A later invocation can see an earlier staged change within the same transaction. |
| `Response` | `post_state` can replace the actor state. `None` preserves it. The handler can also return synchronous messages, asynchronous messages, events, and validity windows. |
| `Transition` | The guest commits the received input and the response together to its journal. |

A directly authored root message has no sender actor. At the root of a mailbox collection, `from` identifies the original sender. A signature can authorize the receiver account across several deliveries. The program must still check the sender, message, and current phase for each operation. [Native types][handler] · [Root construction][root] · [Authority rules][authority]

**Stable 0.4.0 and 0.4.1.** Read the rc3 authorization field above as `input.is_authorized()` when porting a handler. The method checks the receiver against the full actors in `input.grants`. Each synchronous sender chooses which held grants to attach to its outgoing message. The 0.4.1 zone check takes place when LEZ authenticates the transaction. [Stable handler input](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L433-L451) · [Grant attachment and promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528) · [Stable actor grants](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy)

The standard `actor_entrypoint!` decodes the message with Borsh. Its `raw` form lets the handler select a message type from the sender and state. Both forms echo the input in the transition. The executor checks that echo against the input it constructed. For a private user program, the circuit checks the journal against the expected image and transition. The native Token built-in runs directly in the circuit. This guarantee depends on the deployed guest echoing its input faithfully. The program still owns the meaning of its response. [Native entry point][entry] · [Executor check][transition] · [Private receipt check][echo]

## In which order do messages run?

Suppose A emits two synchronous messages, first to B and then to D. B emits an asynchronous message to C. The shape of the execution depends on whether LEZ delivers B’s message immediately.

```text
A
├── sync → B
│          └── async → C
└── sync → D
```

If LEZ promotes the message to C, the order is **A, B, C, D**. The executor completes B’s descendants before it starts D. If C qualifies for a private mailbox publication and LEZ defers it, this transaction runs **A, B, D**. C can run when the recipient collects a successful publication. [Delivery order][schedule] · [Private mailbox][mailbox]

The diagram starts at the application root. In rc3, a private execution can process mailbox claims before that root. An optional fee transfer follows the root subtree. The fee entry carries its own payer authorization. [Entry order][root] · [Fee entry][fee]

Within one response, LEZ schedules synchronous messages before promoted asynchronous messages. A reply starts a new invocation. It can reenter an actor before that actor’s earlier operation finishes. A handler can save its expected reply type and sender before it sends the request. [Worked reservation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Execution)

Each response can also restrict the valid block or time range. LEZ intersects the ranges. For example, `[100, 160)` and `[120, 180)` permit blocks 120 through 159. An empty intersection fails the operation. [Validity windows][windows] · [Transition checks][transition]

## Which messages and observations survive?

- **Public state.** The chain exposes the actor’s stored bytes. Ordinary handlers still access only their own actor state. [Account model][actors]
- **Private state.** The chain stores commitments. A call across the public/private boundary discloses actor addresses, message bytes, and the public authorization data. A private handler can use the same program logic as a public handler. The private executor checks that a predicted incoming call targets a private actor. Public replay checks the live delivery against that prediction. [Proof output][privacy] · [Destination check][hybrid] · [Replay check][reconcile]
- **Events.** Public execution can publish events. Private handler events do not enter the public event stream. Use a message when another actor must act. [Event collection][events] · [Private mode][private-mode] · [Public mode][public-mode]
- **Stored messages.** Collection can occur after a program upgrade. Preserve published Borsh tags, field order, and meanings. Give changed semantics a new version. Specify how the handler treats old state, expired messages, and repeated application requests. [Stored message contract][async]

## Which practices transfer from other actor systems?

| Comparison | Practice to keep | LEZ design consequence |
| --- | --- | --- |
| LabVIEW Actor Framework assigns behavior to a message’s `Do.vi`. | Give each message a domain operation and an explicit contract. | A LEZ guest selects behavior from the message bytes, sender, and state. The message carries data. [NI Message:Do][ni] |
| Erlang and Pekko use process or actor mailboxes. | Keep mutable state under one owner. Make request and reply types explicit. | Trace the transaction’s delivery tree. Per-actor queue sizes, mailbox backpressure, and supervisor restarts do not define LEZ execution. [Erlang processes][erlang] · [Pekko actors][pekko] |
| Orleans schedules turns on a grain activation. Actix delivers messages through an execution context. | Identify the conditions under which another message can enter an unfinished operation. | A LEZ reply can enter the actor again in the same transaction. Define permitted phases and senders explicitly. [Orleans scheduling][orleans] · [Actix context][actix] |

The research identifies a common need across these comparisons. Programs need a protocol for their messages as well as a schema for their bytes. For each message, record the accepted caller, required authority, valid phase, delivery mode, and expected effects. These details let a reader determine how an operation succeeds or fails. [Background research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Architecture-Report#best-practices-immediately-applicable-to-lez-04)

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)

[actors]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211

[messages]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L439

[tag]: https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3

[programs]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L510-L537

[loader]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L551-L582

[handler]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L449

[root]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1118

[authority]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1468

[entry]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L759-L781

[transition]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1305-L1340

[echo]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/privacy_preserving_circuit/src/private_backend.rs#L56-L80

[schedule]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1348-L1403

[mailbox]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L568

[fee]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1119-L1144

[windows]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L614-L654

[privacy]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L486-L514

[hybrid]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L725-L736

[reconcile]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L919-L942

[events]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1332-L1347

[private-mode]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L748-L753

[public-mode]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L875-L880

[async]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L324-L339

[ni]: https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/actorframework/message/do-vi.html

[erlang]: https://www.erlang.org/doc/system/ref_man_processes.html

[pekko]: https://pekko.apache.org/docs/pekko/current/typed/guide/actors-intro.html

[orleans]: https://learn.microsoft.com/en-us/dotnet/orleans/grains/request-scheduling

[actix]: https://actix.rs/docs/actix/context/
