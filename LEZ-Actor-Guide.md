# LEZ actor architecture and message processing

This guide explains actor identity, transactional messaging, authority, privacy, and application protocols in LEZ release candidate `v0.4.0-rc3`.

Runtime claims refer to the [release source](https://github.com/logos-blockchain/logos-execution-zone/tree/bafd07be0701398f9bc435f73ab05e9a7936c301) at `bafd07be0701398f9bc435f73ab05e9a7936c301`. Read the [scope and version caveats](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version) before applying them to another revision. All worked examples use generic application roles.

Start with [LEZ model and version scope](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview). Read the Foundations pages in order for the runtime model, or use the task links below.

## Find information by task

| Task | Start here |
|---|---|
| Identify an actor or distinguish a deployment from its binary | [Actor identity](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State#identify-the-account-and-the-program) |
| Inspect handler inputs, outputs, and proof assumptions | [Handler contract](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Handler-Contract) |
| Understand callback ordering or failure rollback | [Transaction execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity) |
| Check sender identity, receiver authority, or PDA grants | [Authorization](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization) |
| Choose between sync, immediate async, and deferred delivery | [Message delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Message-Delivery) |
| Collect private messages or handle stale requests | [Private mailbox](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox) |
| Understand public/private boundaries and disclosed data | [Privacy and hybrid execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution) |
| Design continuations and settlement guards | [Application protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols) |
| Change a message schema or publish an event | [Schema compatibility and events](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events) |
| Estimate execution cost or trace a conversation | [Execution cost and observability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability) |
| Follow a complete application example | [Worked examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#worked-examples) |
| Build a protocol test plan | [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation) |
| Distinguish runtime guarantees from missing abstractions | [Capabilities and gaps](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Capabilities-And-Gaps) |
| Locate the supporting documentation or source code | [References](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-References) |

## Foundations

| Page | Contents |
|---|---|
| [LEZ model and version scope](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview) | Release scope, the execution model, and comparisons with other actor systems. |
| [Actors, deployments, and state ownership](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State) | Actor identity, deployment addresses, ownership, snapshots, and trusted dependencies. |
| [Handler input, output, and proof](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Handler-Contract) | `ReceiveInput`, `Response`, entrypoints, and input echo guarantees. |
| [Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity) | Depth-first ordering, claim and fee entries, replies, staged state, rollback, fees, nonces, and validity windows. |

## Authority and delivery

| Page | Contents |
|---|---|
| [Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization) | Full sender identity, receiver authority, consent, admission, and scoped PDA grants. |
| [Immediate message delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Message-Delivery) | Sync and async semantics, promotion, publication eligibility, and delivery selection. |
| [Private mailbox protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox) | Publication, root collection, batched claims, spending consent, duplicates, expiry, and obsolete messages. |
| [Public and private execution](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Privacy-And-Hybrid-Execution) | Execution perspectives, boundary verification, grant filtering, disclosure, and pseudonyms. |

## Protocol design

| Page | Contents |
|---|---|
| [Application protocols for LEZ 0.4](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols) | Atomic intent, message families, typed continuations, reentry guards, and settlement order. |
| [Schema compatibility and events](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events) | Persistent wire formats, versioning, IDL contracts, and event visibility. |
| [Execution cost and observability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability) | Call budgets, serialization costs, flow control, and protocol traces. |

## Worked examples

| Page | Contents |
|---|---|
| [Resource workflow example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Resource-Workflow) | A coordinator and ledger, authoritative totals, locked weights, and atomic resource movements. |
| [Inventory reservation example](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Inventory-Reservation) | Availability reads, authoritative mutation checks, and joint reservation settlement. |
| [Hybrid and deferred message examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples) | A private initiator with a public coordinator, plus a durable private notification consumer. |

## Validation and references

| Page | Contents |
|---|---|
| [Capabilities and remaining gaps](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Capabilities-And-Gaps) | Established runtime properties, application patterns, and missing abstractions. |
| [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation) | The test matrix for identity, authority, reentry, atomicity, privacy, compatibility, and cost. |
| [References](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-References) | The topic-to-source index and all cited source links. |

Each page includes related topics and previous/next links. Source citations remain beside the claims they support.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research) · [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)
