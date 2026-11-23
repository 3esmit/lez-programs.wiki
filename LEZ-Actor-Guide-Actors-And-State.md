# Actors, deployments, and state ownership

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Foundations](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#foundations) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Identify the account and the program](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State#identify-the-account-and-the-program)
- [Put state and invariants under one owner](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State#put-state-and-invariants-under-one-owner)
- [Keep snapshots separate from authority](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State#keep-snapshots-separate-from-authority)
- [Select and authenticate dependencies](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State#select-and-authenticate-dependencies)

## Identify the account and the program

The conceptual actor definition is:

```text
Actor = {
    account_id,
    program_account_id
}
```

`AccountData` indexes actor states by `program_account_id`. Thus, `(workflow_id, coordinator_program_id)` and `(workflow_id, statistics_program_id)` identify different actors on the same `account_id`. Co-location does not combine logical ownership. A handler directly reads only its own actor's state. It must send a message to observe another actor's state. [Actor model][actors-guide].

The program deployment address is not the ImageID. The ImageID identifies the RISC Zero binary. The `program_account_id` identifies a deployment of that binary. Deploying the same binary at different addresses creates independent protocols and namespaces.

Authenticate the configured deployment. Check the image separately when the protocol requires a specific binary. An authorized update can change the image at a mutable header address. Once a header is immutable, the loader rejects updates. [Program header][programs-guide] · [Loader update checks][loader-update].

In rc3 the loader stores either a tagged header or a tagged bytecode segment. An inspector must decode the header at the configured address before it follows the segment chain. The immutable mirror commitment uses the untagged header bytes. [Loader encoding][loader-entry] · [Program lookup and mirror commitment][loader-lookup].

Interfaces should distinguish three concepts:

| Concept | Meaning | Common mistake |
|---|---|---|
| `AccountId` | Account location/identity | Treating it as a complete actor identity |
| `program_account_id` (`AccountId`) | Deployment that interprets the message/state | Confusing it with the ImageID |
| `Actor` | The `(account, program)` pair | Comparing only one half to authenticate a reply |

A request/reply protocol can store both `expected_account` and `expected_program`. Reply validation depends on both fields. This distinction is part of the protocol, not a cosmetic representation choice. A coordinator can use `Policy`, `Ready`, `Pending`, and `Settling` variants to distinguish responsibilities and execution stages. These variants belong to the application. [Handler state and replies][messages-guide].

```mermaid
flowchart LR
    subgraph X["Account X"]
        XP["Actor X, Program P<br/>Application state"]
        XQ["Actor X, Program Q<br/>Separate state"]
    end
    subgraph Y["Account Y"]
        YP["Actor Y, Program P<br/>Another application instance"]
    end
    P["Program deployment P"] --> XP
    P --> YP
    Q["Program deployment Q"] --> XQ
```

Clients can see public account contents. This visibility does not change the ordinary guest handler's access rule: the handler reads only its own actor state. [Account model][actors-guide].

## Put state and invariants under one owner

Create actor state for an entity that should own state and enforce invariants. Creating an actor only to call a function does not provide that ownership benefit.

Consider a workflow that moves resources, allocates capacity, and records observations. Its actors can divide responsibility as follows:

```text
(policy_id, Coordinator)       → namespace policy and dependencies
(workflow_id, Coordinator)     → operation invariants and recorded allocations
(store_id, Ledger)             → resource identity, ownership, and available units
(weight_registry_id, Ledger)   → allocation weights and their authoritative total
(workflow_id, Statistics)      → observations associated with the workflow
```

Coordinator calculates intended effects. Ledger owns resource counts and allocation weights, including their creation, movement, and reduction. Coordinator does not duplicate those mutation rules. `Policy` and `Ready` distinguish namespace policy from the workflow's stable operational state. This division follows the runtime's state-ownership model. [Actor model][actors-guide], [message handlers][messages-guide].

An allocation weight represents a participant's relative entitlement to shared capacity in this example. Ledger stores the individual records and their total. The coordinator can use that total when it calculates proportional allocations. These are illustrative application semantics.

Do not create an actor merely to provide a namespace for stateless functions. That design adds messages, serialization, and call depth, and possibly proving cost. It provides no meaningful state isolation.

## Keep snapshots separate from authority

A read reply contains a snapshot. It does not transfer authority over the underlying value. A cache needs an explicit consistency rule if another actor can change that value.

For example, Order can store its reserved quantity while Inventory remains the authority over total stock. If Order copies total stock, the application must define refresh conditions and operations that invalidate the copy. Inventory still checks whether mutations are valid.

Recorded allocations and actual resource counts can have different meanings. Adding units directly to a store does not automatically execute the coordinator's allocation policy. Define whether an addition changes allocation rates, available capacity, participant benefits, or only a later reconciliation result. Account co-location does not select this policy for the application.

## Select and authenticate dependencies

Authenticate replies against the configured account and program deployment. Then validate the decoded response against its expected role. Even an authentic reply can violate application assumptions if its implementation is incompatible.

An external command should express intent and limits. It should not replace trusted resource counts, policy settings, or deployment addresses unless the protocol explicitly permits and authenticates those changes.

An administrative participant can use its own actor under a trusted program to forward a command. That actor checks receiver authorization before forwarding. The destination authenticates both the forwarding account and the trusted program. An arbitrary account field therefore does not serve as proof of ownership. [Participant actors and forwarding][authorization-guide].

## Related pages

- [Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization)
- [Resource workflow example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow)

---

[Previous: LEZ model and version scope](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Handler input, output, and proof](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Handler-Contract)

[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211
[programs-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L89-L158
[loader-update]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L125-L152
[loader-entry]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L526-L572
[loader-lookup]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L789-L825
[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
