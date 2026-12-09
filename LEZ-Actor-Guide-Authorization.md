# Sender, authority, declaration, and admission

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Authority and delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#authority-and-delivery) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Treat the checks as independent](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization#treat-the-checks-as-independent)
- [Authenticate the full actor](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization#authenticate-the-full-actor)
- [Account authority does not approve every payload](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization#account-authority-does-not-approve-every-payload)
- [Limit PDA grants to the required capability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization#limit-pda-grants-to-the-required-capability)

## Treat the checks as independent

LEZ separates sender identity from receiver authorization. This distinction should remain a core design principle.

```text
input.from            → who sent this message?
input.is_authorized   → is this execution authorized to act for the receiver account?
```

A known sender can lack spending authority. An invocation can have receiver authority without a payload from a particular application entity. Anyone can propose a call to a public actor. Execution still requires declaration, account admission, and the receiver's own checks. The receiver's `account_id` does not identify the originator. [Authorization][authorization-guide], [account admission][admission-code].

Four separate checks define the context:

| Check | Question |
|---|---|
| Sender provenance | Which actor produced this delivery? |
| Receiver authorization | May this invocation act with this receiver account's authority? |
| Public actor declaration | Did the transaction declare this complete public actor as a possible participant? |
| Account admission | Is this public account already known or supported by valid admission evidence? |

An expected sender can lack receiver authority. A receiver can have authority even when application policy rejects the sender. Declaring an actor grants no spending authority. Declaring a fresh account's actor also does not establish account admission. [Authorization][authorization-guide], [transaction construction][transactions-guide], [admission code][admission-code].

For a public account, admission can follow from existing chain state, a verified signer, or evidence for its public key or PDA. A matching seed on the delivery from the issuing program can also admit its PDA. The executor remembers an admitted account during execution. A client that supplies PDA evidence for admission does not thereby grant authority to spend. [Admission evidence][account-evidence], [public backend][public-admission], [delivery check][admission-code].

## Authenticate the full actor

When a protocol requires a specific counterparty, compare both the sender account and program. A field such as `claimed_owner` is only the sender's assertion. It is not runtime provenance.

Never accept this payload as proof that the administrator sent the command:

```rust
Internal::AdminAction {
    claimed_admin: AccountId,
    ...
}
```

Use `input.from` as the trusted origin. For a sensitive operation that requires a specific actor, compare:

```text
from.account_id
AND
from.program_account_id
```

A pending read should apply this comparison to its expected reply. Do not combine sender checks and `is_authorized` into one vague authorization test. The ideal policy should state each requirement explicitly:

```text
required_sender = Actor(...)
required_receiver_authorization = true|false
required_pda_capability = ...
```

A private sender can use a blinded address. The expected actor must use the address presentation agreed by the protocol. Do not assume that every private sender reveals its canonical account ID. [Sender identity][authorization-guide], [sender presentation code][sender-code].

## Account authority does not approve every payload

`is_authorized` can come from a transaction credential, an inherited grant, or a valid PDA seed grant. A public signature makes the account credential available throughout the transaction. Other programs in that transaction can invoke actors on the authorized account. The flag does not prove that the owner separately approved each nested payload. [Transaction credentials][transactions-guide] · [Authorization calculation][authorization-code].

Application policy should identify which caller forms a command accepts:

- A directly authored root with receiver authorization.
- A specific trusted actor, with receiver authorization where required.
- An internal actor from the same deployment, with additional account or role checks.
- An authenticated notification without spending authority.

For commands restricted to a directly authored root, check authorization and `input.from.is_none()`. This policy deliberately excludes collected async messages because they retain the original sender. [Owner-initiated operations][authorization-guide], [root provenance][root-code].

RC3 can also run a separate native fee transfer after the application root. Its private payer must supply a witness with the authorization key. When that witness permits only fee payment, only the fee entry receives the payer's authority. Do not infer permission for an application debit from the choice of fee payer. [Fee entry authority][fee-entry-code].

**Stable 0.4.0 and 0.4.1.** The account-wide credential in the rc3 example above is historical. A root signer selects full actors. A grant can reach a synchronous descendant when the caller passes it on, or a seed can authorize the target PDA. A promoted asynchronous delivery starts with no grants. In 0.4.1 the ledger also checks a transaction signature against its zone. [Stable actor grants](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy) · [Stable release comparison](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3#what-changed-from-stable-040-to-041)

## Limit PDA grants to the required capability

`Delivery` carries `inherited_authorizations`, an inheritance indicator, and `pda_seeds`. The runtime derives authorization from the call context. [Execution engine][execution-full].

For example, a coordinator can authorize resource consumption from its buffer without holding a conventional private key for that account:

```text
Coordinator(workflow actor)
   └─ sync + buffer seed
        → Ledger(buffer actor)
              decrease_units(...)
```

A PDA grant depends on the caller's program deployment and the supplied seed. An unrelated program cannot issue the grant merely because it knows the seed. The grant can pass through synchronous descendants of the authorized delivery. It does not automatically pass from one child to an unrelated sibling. [PDA authorization][authorization-code], [synchronous inheritance][scheduling-code].

```mermaid
flowchart TD
    C["Coordinator"] -->|"sync with buffer seed"| B["Buffer actor: authorized by grant"]
    B -->|"sync descendant"| H["Inherited grant context"]
    C -->|"separate sync sibling"| S["No grant inherited from B"]
    B -.->|"promoted async"| R["PDA grant context cleared"]
```

This diagram follows only the buffer grant. Independent transaction credentials can still authorize accounts on any shown path. Async promotion clears inherited PDA grants and attached seeds. It retains independently available transaction credentials. Promotion therefore does not make async delivery a carrier for synchronous grants. [Async authority reset][async-auth-code].

Use the most specific seed for the instance and resource. Never turn a broad domain seed into a generic spending capability. A seed that authorizes unnecessary accounts or actions grants excessive capability. Review its maximum authority over the entire permitted subtree, not only the first message. [PDA derivation and grants][authorization-code].

Seeds can identify an instance and role, such as `buffer(workflow_id, resource_id)` or `registry(namespace_id)`. A workflow can separate operational buffers, overhead stores, and a protected baseline allocation:

```text
buffer(workflow, resource)
overhead_store(namespace, resource)
protected_store(workflow)
```

Avoid using this broad capability for every purpose:

```text
namespace_authority(namespace)
```

The protected store holds baseline allocation weights locked against ordinary participant reductions. These weights represent allocation rights, rather than the resources in operational buffers. A separate seed distinguishes this protection from normal buffer operations.

Give each instance a distinct seed so a grant for one instance cannot authorize the equivalent account of another. The runtime binds the issuing program and seed to one account during execution. [PDA family binding][pda-family].

During review, treat each emitted `pda_seeds` value like an `approve()` or capability token. Determine the maximum authority that the seed can grant to the subtree.

## Related pages

- [Actors, deployments, and state ownership](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State)
- [Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox)
- [Public and private execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution)

---

[Previous: Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Immediate message delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Message-Delivery)

[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
[admission-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1190-L1210
[transactions-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L227-L300
[account-evidence]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/transaction_message.rs#L14-L41
[public-admission]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/public_backend.rs#L104-L107
[sender-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1406-L1428
[authorization-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
[root-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1144
[fee-entry-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L1674-L1710
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[scheduling-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1349-L1403
[async-auth-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1372-L1402
[pda-family]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1516-L1546
