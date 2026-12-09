# Public and private execution

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Authority and delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#authority-and-delivery) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Use one actor model in both placements](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution#use-one-actor-model-in-both-placements)
- [Preserve grant scope across the boundary](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution#preserve-grant-scope-across-the-boundary)
- [Track what each data path reveals](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution#track-what-each-data-path-reveals)
- [Keep business rules independent of placement](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution#keep-business-rules-independent-of-placement)

## Use one actor model in both placements

The same pair of fields identifies every application actor: an account address and a program address. The same handler can execute in either placement. The transaction declares public actors and the prover supplies private witnesses. These inputs determine placement. Pure public execution also supports loader calls, which a hybrid execution excludes. [Actor identity][actors-guide], [placement and loader checks][placement-checks].

The pinned runtime defines these execution perspectives:

```text
WholeExecution
PrivatePart
PublicPart
```

| Perspective | Purpose |
|---|---|
| `WholeExecution` | Execute the full graph during preparation, simulation, or ordinary public transaction execution. |
| `PrivatePart` | Execute private handlers and record their public/private boundary. |
| `PublicPart` | Execute public handlers against the proven boundary during validation. |

Private execution constructs a boundary with `PrivateToPublic` messages, `PublicToPrivate` messages, and subtree end markers. Each predicted public-to-private call must name a declared public sender and a witnessed private destination. Public execution replays the proven public calls. It compares each live delivery to the next expected `PublicToPrivate` entry. A difference in that delivery produces `CrossMessageMismatch`. Missing or misplaced entries can produce `BoundaryMismatch`. [Prediction checks][private-grants-code], [boundary replay][boundary-code].

This boundary gives the runtime structural evidence of the crossing sequence. Public/private integration is therefore more than a guest convention. Public handlers actually execute during replay. Private assertions about public behavior do not replace those executions. [Execution modes][boundary-code], [hybrid validation][hybrid-code].

```mermaid
sequenceDiagram
    participant A as Private actor
    participant P as Private execution and proof
    participant S as Public replay
    participant B as Public actor
    A->>P: Produce a call to B
    Note over P: Record PrivateToPublic boundary entry
    P->>S: Proof and committed boundary
    S->>B: Execute the recorded public call
    B->>S: Produce a reply toward A
    Note over S: Match live reply to PublicToPrivate boundary entry
    Note over S: Finish after consuming the entire boundary
```

The diagram represents verification relationships. It does not show a network callback resuming a private proof in progress. The private proof commits the expected boundary. Public validation checks live execution against that commitment.

The verifier checks the proof against the transaction's public context and execution data. Public replay must consume the entire boundary. [Boundary replay checks][boundary-code], [proof verification][hybrid-code].

The proof can include a fee fallback when the payer's starting balance covers the fee transfer by itself. On a chargeable public failure, settlement can apply that fallback. It spends the payer's nullifier, commits the payer's fee-only state, and replays the fee crossing. Of the proposed recovery bindings, only the payer's binding can survive. Without a fallback, the validator returns the error. [Fee fallback][hybrid-code], [fallback conditions][fee-disclosure].

## Preserve grant scope across the boundary

The executor filters private authority at certain boundaries. Crossing into public execution does not turn private grants into public authority. The appropriate private context restores retained grants when execution returns to a private subtree. [Grant filtering][private-grant-filter-code], [private grant restoration][private-grants-code].

Inherited private grants remain outside public disclosure and use the private execution context. A predicted private grant is not itself public authority. A boundary crossing gives no arbitrary permission to a public subtree. [Private authorization handling][private-grants-code].

**Stable 0.4.0 and 0.4.1.** A public actor can receive authority over a private actor under its presented address. The executor checks each grant the sender attaches, and replay checks those grants as part of the ordered delivery. In 0.4.1 the encrypted state produced by the private call also binds its keystream to the post-state commitment. The visible public payload still determines what observers learn. [Stable actor grants](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy) · [Circuit output](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/privacy_preserving_circuit/src/output.rs)

## Track what each data path reveals

| Data path | What the protocol exposes |
|---|---|
| State inside a private actor | The contents remain private. Commitments and update metadata are public. |
| Private-to-public or public-to-private boundary | Actor addresses, message bytes, and the disclosed authorization envelope are public. |
| Public sender's stored private message | Sender, destination address, and payload are clear. The recovery note is encrypted. |
| Private sender's sealed stored message | The publication contains a commitment and encrypted note. |
| Blinded sender presentation | The account address is a pseudonym. The actor's program address remains visible at a public boundary. |
| Optional private fee | The proof exposes the refund target if specified. A fee fallback identifies the payer's action among this transaction's private actions. The fallback alone does not link that action across transactions. |

The transaction also exposes any program image claims. A disclosed image claim names the deployed account and image. An undisclosed claim for an immutable mirrored header carries a membership root. [Published fields][privacy-guide], [sealed message][sealed-message], [image claim types][proof-images], [fee disclosures][fee-disclosure].

Do not send a secret to a public actor and expect private state to hide it. Repeated use of one pseudonym makes those uses linkable. Fresh blinded addresses can separate relationships. Privacy still depends on the recipient's knowledge and the transaction fields that become public.

A private sender sealing to a blinded destination needs recipient key material and the blinding factor. That sender can derive the underlying account. [Recipient address derivation][recipient-address], [message sealing][sealed-message].

When the protocol does not need a stable identity, choose a fresh blinded address for each counterparty, campaign, or conversation. [Sender presentation][sender-presentation].

## Keep business rules independent of placement

The same logic can operate on public and private actors. The preferred design avoids this split unless the difference is part of protocol security:

```text
if public { business rule A }
else { business rule B }
```

The ideal division is:

```text
business semantics
    independent of placement

delivery/proof/admission concerns
    handled by runtime + transaction builder
```

This separation is one of LEZ's largest architectural benefits. It should remain protected as protocols develop. [Actor identity][actors-guide] · [Execution placement][placement-checks].

## Related pages

- [Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox)
- [Schema compatibility and events](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events)
- [Hybrid and deferred message examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples)

---

[Previous: Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols)

[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211
[placement-checks]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1162-L1186
[private-grants-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L713-L742
[boundary-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L833-L977
[hybrid-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L317-L472
[fee-disclosure]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L148-L176
[private-grant-filter-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1266-L1284
[privacy-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L470-L515
[sealed-message]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/sealing.rs#L15-L65
[proof-images]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L35-L105
[recipient-address]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/recovery.rs#L16-L54
[sender-presentation]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1406-L1428
