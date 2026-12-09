# Private mailbox protocols

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Authority and delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#authority-and-delivery) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Publish and collect private messages](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox#publish-and-collect-private-messages)
- [Separate collection from spending consent](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox#separate-collection-from-spending-consent)
- [Define how old messages behave](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox#define-how-old-messages-behave)

## Publish and collect private messages

The global mailbox stores deferred messages for private addresses. A private transaction can collect one as its root, or claim stored messages before its root. The recipient's wallet prepares the transaction. The runtime does not start a background handler when someone publishes a message. [Proof inputs][claim-inputs], [wallet collection][wallet-receive].

A public sender needs a destination recovery binding already on chain or introduced by the same privacy-preserving transaction. A plain public transaction cannot introduce a new binding itself. A private sender seals the message to the recipient and does not need that public binding. [Public publication][publication-code], [private sealing][sealed-message].

**Stable 0.4.0 and 0.4.1.** Private senders can select `Clear` as well as `Sealed`. A clear publication exposes the sender, destination and body and requires a recovery binding for the destination. The 0.4.1 encryption change applies to an account's new state and fee fallback. A mailbox claim still proves message membership and consumes a message nullifier. [Publication modes](https://github.com/logos-blockchain/logos-execution-zone/blob/a255b42c0fc80d1cb219454a3a1f5ec3b5d92115/lee/state_machine/core/src/circuit_io.rs#L323-L326) · [Account notes and durable messages](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy)

At collection, the receiver sees the sender as originally presented. The proof establishes message membership and publishes a message nullifier. The same stored publication cannot be consumed successfully twice. However, two separate publications can contain the same application request. [Message spend][claim-spend], [repeated collection test][claim-replay], [root construction][root-code].

RC3 delivers claims in the supplied order, then the root and its descendants, then the optional native fee transfer. Pre-root claims can therefore change a balance that the root reads. The reference wallet can select eligible pending native credits for managed private accounts up to its limit. This selection excludes the pending message used as the root and does not collect arbitrary application notifications. [Entry order][entry-order], [wallet credit selection][wallet-sweep].

If duplicate effects matter, define an operation identifier and a repeated-request policy. Do not treat that identifier as a replacement for sender authentication or the runtime nullifier.

## Separate collection from spending consent

A regular private account can collect with its nullifying key without providing its spending authorization key. Supplying spending authority can let the incoming payload invoke an authorized operation. Sender authentication and payload policy remain necessary.

Wallets should inspect the message. They should request spending authority only when the user approves the message's meaning. The reference wallet defaults to collection without spending authority for the recipient. If the caller authorizes the same account under another program, that authorization also applies to the incoming message. A separate payer can cover the fee. [Wallet collection][wallet-receive], [fee entry authority][fee-entry-code].

## Define how old messages behave

State or program code can change before a stored message arrives. Collection executes the program deployed at collection time. A durable protocol should define:

- Accepted schema versions.
- How it identifies expired or obsolete requests.
- Whether repeated application requests are idempotent.
- Whether it consumes an obsolete message without effects or rejects it.
- How the receiver checks current state independently of the sender's earlier assumptions.

The message type does not supply automatic retry, expiry, or dead-letter services. The application defines those rules. An envelope might contain:

```text
NoticeV1 {
    operation_id,
    not_after_timestamp,
    payload
}
```

Define the timestamp units and whether expiry includes the boundary value. Keep unsupported-version handling compatible with the intended collection policy. A later refusal cannot notify the earlier sender by reversing the earlier transaction. [Async upgrade contract][async-code], [program upgrades][programs-guide].

## Related pages

- [Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization)
- [Schema compatibility and events](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events)
- [Hybrid and deferred message examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples)

---

[Previous: Immediate message delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Message-Delivery) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Public and private execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution)

[claim-inputs]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L179-L190
[wallet-receive]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2410-L2479
[publication-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L569
[sealed-message]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/sealing.rs#L15-L65
[claim-spend]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/privacy_preserving_circuit/src/main.rs#L67-L94
[claim-replay]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/state/tests/pending_messages.rs#L1139-L1182
[root-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1144
[entry-order]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1108
[wallet-sweep]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L1991-L2058
[fee-entry-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L1674-L1710
[async-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L324-L339
[programs-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L89-L158
