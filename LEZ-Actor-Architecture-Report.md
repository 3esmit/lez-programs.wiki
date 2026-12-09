# Actor Architecture and Message Processing in Logos Execution Zone 0.4

> **Historical scope.** This report describes LEZ `616256b9`. Its release summary records what the earlier study found. The rc3 study uses the release tag as its baseline. Use the research guide for the actor model at `v0.4.0-rc3` (`bafd07be`). [Actor model and message processing on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-and-Messages) · [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

## Scope, version, and executive conclusion

An important versioning caveat comes before the architecture discussion. This report examines LEZ runtime revision `616256b9c9efd2c28d4f7683b7b5d2348df7314e`. That commit is the reference for evaluating the guarantees described here. The `dev` branch moves and should not be used retroactively to assert an earlier revision's behavior.

The original release search recorded **`v0.4.0-rc1`** at `1806e87` and found no final `v0.4.0` release. GitHub also dates the [rc3 prerelease](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3) to 11 November 2026. The analysis below uses its stated source revision. The project itself documents that tags represent releases. It also documents that it does not promise backward compatibility during the current phase.

**Stable release note.** The later tags are `v0.4.0` (`a255b42c`) and `v0.4.1` (`34782113`). For the stable handler contract, use explicit actor grants when following this report’s callback and hybrid examples. [Stable release comparison](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3#what-changed-from-stable-040-to-041) · [Stable actor grants](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy)

Therefore, “LEZ 0.4.0” in this report means the 0.4 actor API generation. Claims about runtime semantics refer specifically to `616256b9…`, unless stated otherwise. [Release history][releases], [Version policy][version-policy].

The central architectural comparison is with Erlang, Akka/Pekko, Orleans, Actix, and LabVIEW Actor Framework. **A mental model for LEZ should not assume a persistent mailbox per actor and an autonomous task consuming it.**

A LEZ actor is essentially an identity composed of `(account_id, program_account_id)`. The first selects the account that stores the state. The second selects the program deployment that interprets that state and the message. An account can contain state for several programs. A program can act on many accounts. The same program logic can operate on public or private actors. [Actor model][actors-guide], [Deployment and upgrades][programs-guide].

The runtime executes a **transactional message graph**, not a collection of independent processes. Synchronous messages expand this graph immediately. The executor uses a LIFO stack. It explicitly documents that each transition and its subtree finish before the next sibling. This gives deterministic depth-first semantics.

Asynchronous messages have special semantics that depend on destination availability/privacy. They may be promoted and executed in the same transaction or persisted in the global mailbox for later collection. The runtime separately maintains `work_stack`, events, asynchronous messages intended for the mailbox, and authorization context. [Execution engine][execution-full], [Messages and handlers][messages-guide].

This distinction changes almost all “best practices” imported from other actor models. Useful concepts from NI Actor Framework, Erlang/OTP, Pekko, Orleans, and Actix include:

- **State ownership.**
- **Typed protocols.**
- **Isolation.**
- **Explicit state machines.**
- **Separation of identity and authority.**
- **Message compatibility.**
- **Reentrancy protection.**
- **Observability.**

Supervisor trees, per-actor mailbox sizing, scheduler fairness, long-lived actors running loops, ask-timeouts, and mailbox-based backpressure do not transfer literally.

Erlang maintains a mailbox per process and guarantees ordering between messages from the same sender. Pekko processes mailbox messages sequentially. Orleans serializes turns per activation by default. Actix delivers messages through the actor's mailbox/context. LEZ addresses a fundamentally different problem: transactional composition and proof across state slots. [Erlang processes][erlang], [Pekko actor model][pekko], [Orleans scheduling][orleans], [Actix context][actix].

The technical conclusion is that the current model provides a strong foundation for composable blockchain applications. It offers precise actor identity, state ownership, atomic calls, sender/runtime/PDA-based authorization, public/private execution, and explicit delayed delivery.

The largest gaps are not a “need for more Actor Framework”. They are a **missing protocol layer above the primitives**, particularly:

- typed/versioned message contracts.
- standard continuations.
- reentrancy policies.
- declarative authorization requirements.
- call-graph/cost introspection.
- an async message lifecycle.
- tools that make these invariants checkable at compile time or through the IDL.

The application examples below illustrate how these runtime properties support authenticated conversations and settlement:

- `Pending` acts as an explicit continuation.
- `Settling` acts as a reentrancy guard state.
- Sender and authorization are different concepts.
- Settlement depends on the atomicity of the synchronous tree.

The most important caveat is to distinguish runtime-proven properties from application choices and behavior that still requires private/hybrid tests. Examples use generic AMM, Token, Oracle, and inventory roles. State names and pseudocode illustrate protocols, not mandatory runtime variants.

## The implemented execution model

### An actor is state plus a code deployment

LEZ's conceptual definition is:

```text
Actor = {
    account_id,
    program_account_id
}
```

The documentation explains that `AccountData` contains states indexed by `program_account_id`. Thus, `(pool_id, amm_program_id)` and `(pool_id, oracle_program_id)` are distinct actors despite sharing the same `account_id`. This permits placement/co-location without mixing logical ownership. A handler directly reads only the state of the actor it is executing. To observe another actor's state, it must send a message. [Actor model][actors-guide].

This also means that **the program deployment address is not the ImageID**. The ImageID identifies the RISC Zero binary, while `program_account_id` identifies a deployment of that program. The same binary can be deployed at different addresses, resulting in independent protocols and namespaces. This is particularly relevant to AMM, Token, and Oracle: authenticating only “which code” would be insufficient, and the protocol should generally authenticate the configured deployment. [Deployment and upgrades][programs-guide].

One practical consequence is that interfaces should explicitly distinguish three concepts:

| Concept | Meaning | Common mistake |
|---|---|---|
| `AccountId` | Account location/identity | Treating it as a complete actor identity |
| `program_account_id` (`AccountId`) | Deployment that interprets the message/state | Confusing it with the ImageID |
| `Actor` | The `(account, program)` pair | Comparing only one half to authenticate a reply |

A request/reply protocol can store `expected_account` **and** `expected_program` to validate replies. This is a protocol detail, not a cosmetic one. An example AMM state type can make `Config`, `Pool`, `Pending`, and `Settling` explicit. These are application variants. [Example application states][old-state].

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

Public account contents are visible to clients. The guest state-access rule still restricts an ordinary handler to its own actor state. [Account model][actors-guide].

### An invocation is a transition, not a “thread turn”

A handler receives `ReceiveInput`, including the receiver, runtime-provided sender, `is_authorized`, previous state, and message bytes. It produces a transition containing new state, synchronous messages, asynchronous messages, events, and a validity window. The sender is execution metadata, not a trusted field inside the user's payload. [Messages and handlers][messages-guide].

The runtime implements this through `ExecutionEnvironment::handle_message` and maintains staged states inside the executor. The `TransitionView::staged_state` interface exposes the concept of intermediate state already produced within the current execution. [Execution engine][execution-full].

An important property follows:

> An actor can be invoked more than once within the same transaction, and a later invocation can observe the state staged by the previous invocation.

This is why LEZ must treat reentrancy as an architectural property. Two threads do not run on the actor simultaneously, but **logical reentry occurs as the call tree expands**.

This is closer to reentrant calls between smart contracts than to two Erlang actors processing mailboxes simultaneously.

### Handler input, response, and proof binding

An invocation consumes a `ReceiveInput`. Its fields are:

| Field | Meaning |
|---|---|
| `receiver` | The complete actor receiving this message. |
| `from: Option<Actor>` | Runtime-provided sender provenance. |
| `is_authorized` | Whether the receiver account is authorized for this invocation. |
| `pre_state` | This actor's current state, including earlier staged changes in this transaction. |
| `message` | Payload bytes to decode according to the application protocol. |

A transaction-authored synchronous root has `from: None`. Collection of a stored async message starts another transaction with `from: Some(original_sender)`. A root invocation therefore does not always mean an absent sender. An actor with no stored state has an empty `pre_state`. [Input contract][input-code], [root construction][root-code].

The handler returns a `Response`:

| Field | Effect |
|---|---|
| `post_state` | Replaces actor state when present. `None` preserves it. |
| `sync_messages` | Requests synchronous deliveries. |
| `async_messages` | Requests deliveries that can execute now or become eligible private mailbox publications. |
| `events` | Produces event outputs, subject to execution placement. |
| `validity` | Restricts the transaction's valid block or timestamp range. |

The standard `actor_entrypoint!` handles guest input, Borsh decoding, and the committed transition. Its `raw` form leaves payload decoding to the handler. The raw form is useful when sender and state determine which message family is valid. [Handler entrypoint][messages-guide], [entrypoint code][entrypoint-code].

#### A proof binds a response to its input

A committed `Transition` contains the input and response. The runtime checks that the committed input matches the delivery it constructed. Private verification binds the handler receipt to that same transition. The standard entrypoint preserves this input echo. [Input echo][echo-guide], [transition processing][transition-code].

This establishes provenance for an honest deployed program. It does not make an arbitrary program's business logic trustworthy. Handlers still validate acceptable senders, authority, state transitions, and payload values. A reply authenticates its source, not every assertion that source chooses to make. [Input echo assumptions][echo-guide], [authorization model][authorization-guide].

### Synchronous messages form a depth-first call tree

The executor explicitly maintains a LIFO `work_stack`. The code comment says that “each transition executes in order and its subtree completes before the next sibling”. [Execution engine][execution-full].

Thus, for:

```text
A
 ├─sync→ B
 │        └─sync→ C
 └─sync→ D
```

the logical order is:

```text
A
B
C
logical return to B
logical return to A
D
```

There is no direct `return value` from B to A. If A needs information from B, B sends a reply message to A. This reply is another invocation of actor A. [Messages and handlers][messages-guide].

This mechanism explains why an application needs a continuation such as `Pending`: the initial invocation's Rust locals are gone when the reply returns. The operation in progress must be serialized as state.

The architectural consequence is significant:

**Continuation state is part of LEZ protocol logic.**

This is not an AMM workaround. Any nontrivial request/reply protocol that needs multiple external reads eventually needs one of the following strategies:

```text
state = Ready(...)
state = WaitingForFoo { original_request, expected_actor, ... }
state = WaitingForBar { ... }
state = Settling { ... }
```

or an equivalent abstraction generated by the SDK.

#### Scheduling detail and diagram

The executor maintains a LIFO work stack. For one response, synchronous messages run in their listed order before promoted async messages from that same response. Each delivery's subtree finishes before the next sibling starts. This is deterministic depth-first execution. [Scheduling code][scheduling-code].

```mermaid
flowchart TD
    A["A: emits sync B, then sync D"] --> B["B: emits sync C"]
    A --> D["D"]
    B --> C["C"]
```

The invocation order is `A → B → C → D`. If C fails, D does not run. An async delivery promoted by B can run inside B's subtree before D. The rule does not mean “all synchronous messages everywhere precede every asynchronous message”. Unpromoted publications do not execute their receivers in this transaction. [Work stack and traversal][execution-code], [promotion scheduling][scheduling-code].

### “Async” does not simply mean “execute later”

This is probably the easiest aspect to misinterpret.

In LEZ, an `AsyncMessage` can be delivered immediately when the destination is declared public or selected for valid private promotion. Otherwise, an eligible private message may persist for later collection. An undeclared public actor does not simply become “mail for later”. The executor keeps publication candidates separately, and settlement checks whether publication is valid. [Messages and handlers][messages-guide], [Execution engine][execution-full].

Therefore:

```text
sync      ≠ blocking thread call
async     ≠ background task
mailbox   ≠ the normal mailbox of every actor
```

Conceptually more precise names would be:

```text
SyncMessage        = transaction-bound call
AsyncMessage       = deliver-now-or-persist-private-message
```

Even if the current names remain for compatibility, this distinction should be much more prominent in the SDK and IDL.

#### Delivery cases

| Delivery case | Behavior | Protocol implication |
|---|---|---|
| Sync to a declared, admitted public actor | Executes inside the transaction. | Failure prevents application settlement. |
| Sync to a participating private actor | Executes through the private execution context. | The transaction must supply the necessary private execution evidence. |
| Sync to an unavailable private actor | Cannot complete this transaction. | Use a deferred protocol if participation cannot be arranged. |
| Async to a declared, admitted public actor | Executes immediately in the transaction. | It still does not inherit PDA grants. |
| Async to a selected, participating private destination | Executes immediately through promotion. | Correctness must account for the selected execution context. |
| Async to an eligible private destination without promotion | Becomes a mailbox publication if publication validation succeeds. | Sending and receiving occur in separate transactions. |
| Omitted public destination | Not a general deferred-public-call mechanism. | Declare required public participants and satisfy admission rules. |

Sources: [delivery rules][messages-guide], [declaration and admission][transactions-guide], [publication validation][publication-code].

```mermaid
flowchart TD
    M["AsyncMessage"] --> P{"Declared public actor?"}
    P -->|"yes"| NOW["Execute now<br/>subject to admission and execution checks"]
    P -->|"no"| Q{"Private execution selected and available?"}
    Q -->|"yes"| PRIVATE["Promote into current execution"]
    Q -->|"no"| E{"Eligible private publication?"}
    E -->|"yes"| STORE["Store after publication validation"]
    E -->|"no"| FAIL["Delivery cannot settle as requested"]
```

Use sync when correctness depends on the receiver accepting an effect in the same transaction. Use async when the protocol permits independent, later processing. An immediate async path can be atomic, but the word “async” alone does not promise that path.

The core executor can produce publication candidates. Settlement separately validates whether those candidates can become committed publications. For a public sender, an unbound destination can fail with `UnboundAsyncDestination`. Do not equate “queued by the executor” with “stored successfully”. [Publication checks][publication-code].

### Public and private are placement/execution properties, not actor subclasses

LEZ uses the same account/actor structure and the same program for public and private state. The difference is where the information is stored and how execution is proven. The program does not choose “I am a private actor”. The same handler can operate in both contexts. [Actor model][actors-guide], [Public and private state][actors-guide].

The pinned runtime has three execution perspectives:

```text
WholeExecution
PrivatePart
PublicPart
```

The private side builds a boundary containing `PrivateToPublic` and `PublicToPrivate` messages and subtree end markers. The public side reexecutes/replays the proven public calls and checks whether live messages crossing from public to private match the committed boundary. A mismatch produces `CrossMessageMismatch`. [Execution engine][execution-full], [Boundary replay][boundary-code].

This is an important feature: public/private integration is not merely a guest convention. The runtime contains structural evidence of the message sequence that crosses the boundary.

The executor also filters private authority when crossing certain boundaries. Private grants do not become public authority just because a message crosses into the public part. The appropriate private context restores retained grants when execution returns to a private subtree. [Grant filtering][private-grant-filter-code], [private grant restoration][private-grants-code].

#### Execution perspectives and boundary verification

| Perspective | Purpose |
|---|---|
| `WholeExecution` | Execute the full graph during preparation, simulation, or ordinary public transaction execution. |
| `PrivatePart` | Execute private handlers and record their public/private boundary. |
| `PublicPart` | Execute public handlers against the proven boundary during validation. |

The boundary records private-to-public calls, public-to-private deliveries, and subtree boundaries. Public handlers really execute during public replay. They are not replaced by private assertions about what public code would do. [Execution modes][boundary-code], [hybrid validation][hybrid-code].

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
    S-->>P: Accept matching boundary or reject transaction
```

This diagram shows the verification relationship, not a network callback that resumes a private proof already in progress. The private proof commits its expected boundary. Public validation checks that live execution matches it.

A changed destination, payload, or relevant authorization envelope can break boundary reconciliation. A live public-to-private mismatch produces `CrossMessageMismatch`. The boundary must also be completely and correctly consumed. [Boundary replay checks][boundary-code].

Inherited private grants are filtered from public disclosure and handled through the private execution context. A predicted private grant is not itself public authority. Crossing a boundary does not grant arbitrary permission to a public subtree. [Private authorization handling][private-grants-code].

#### Privacy follows the data path

| Data path | What the protocol exposes |
|---|---|
| State inside a private actor | The contents remain private. Commitments and update metadata are public. |
| Private-to-public or public-to-private boundary | Actor addresses, message bytes, and the disclosed authorization envelope are public. |
| Public sender's stored private message | Sender, destination address, and payload are clear. The recovery note is encrypted. |
| Private sender's sealed stored message | The publication contains a commitment and encrypted note. |
| Blinded sender presentation | The account address is a pseudonym. The actor's program address remains visible at a public boundary. |

Sources: [Published transaction fields][privacy-guide], [private publications and addresses][private-guide], [program disclosure][programs-guide].

Do not place a secret in a message to a public actor and expect private state to hide it. Reusing a pseudonym also makes its repeated uses linkable. Fresh blinded addresses can separate relationships, but privacy still depends on the recipient's knowledge and the fields disclosed by the transaction.

A private sender that seals to a blinded destination needs recipient key material and the blinding factor. That counterparty can know the underlying account. Blinding therefore does not promise anonymity from every private counterparty. [Address privacy limits][private-guide].

### Sender and authority are orthogonal

LEZ makes a useful distinction that should remain a core principle:

```text
input.from            → who sent this message?
input.is_authorized   → is this execution authorized to act for the receiver account?
```

A message can come from a known actor without spending authority. An invocation can have authority without its payload coming from a specific application entity. The documentation also warns that anyone can deliver a message to a public actor: the receiver's `account_id` alone does not authenticate the originator. [Authorization][authorization-guide].

PDA grants are particularly interesting. `Delivery` carries `inherited_authorizations`, an inheritance indicator, and `pda_seeds`. The runtime derives authorization in the call context. [Execution engine][execution-full].

In an example AMM, this permits a flow such as:

```text
AMM(pool actor)
   └─ sync + vault seed
        → Token(vault actor)
              debit(...)
```

without giving the AMM a conventional private key for the vault. The correct practice is to use seeds as specific as possible to the instance/resource and never turn broad domain seeds into generic spending capabilities. The authorization documentation recommends exactly this per-instance scope. [Authorization][authorization-guide].

#### Four independent checks

These checks answer different questions:

| Check | Question |
|---|---|
| Sender provenance | Which actor produced this delivery? |
| Receiver authorization | May this invocation act with this receiver account's authority? |
| Public actor declaration | Did the transaction declare this complete public actor as a possible participant? |
| Account admission | Is this public account already known or supported by valid admission evidence? |

An expected sender can lack receiver authority. A receiver can have authority while the sender is not an allowed application caller. Declaring an actor does not grant spending authority. Declaring a fresh account's actor does not, by itself, establish account admission. [Authorization][authorization-guide], [transaction construction][transactions-guide], [admission code][admission-code].

#### Authenticate the complete actor

Compare the sender account and program when the protocol expects a specific counterparty. A payload field such as `claimed_owner` is an assertion from the sender. It is not runtime provenance.

For private actors, sender addresses can be blinded presentations. The expected actor must use the presentation agreed by the protocol. Do not assume every private sender exposes its canonical account ID. [Sender identity][authorization-guide], [sender presentation code][sender-code].

#### Authorization is not message-specific consent

`is_authorized` can follow from a transaction credential, an inherited grant, or a valid PDA seed grant. A public signature makes the account's credential available across the transaction. Other programs in that transaction can invoke actors on that authorized account. The flag does not prove that the owner separately approved each nested payload. [Authorization limits][authorization-guide], [authorization calculation][authorization-code].

Application policy should state whether a command accepts:

- A directly authored root, with receiver authorization.
- A specific trusted actor, with receiver authorization where required.
- An internal actor of the same deployment, with additional account or role checks.
- An authenticated notification that requires no spending authority.

For a command restricted to a directly authored root, check authorization and `input.from.is_none()`. That policy deliberately excludes a collected async message, whose original sender remains present. [Owner-initiated operations][authorization-guide], [root provenance][root-code].

#### PDA grants follow synchronous call subtrees

A PDA grant derives receiver authority from the calling program's deployment and the supplied seed. Knowing the seed is insufficient for an unrelated program to issue that grant. Grants can flow through synchronous descendants of the granted delivery. A grant attached to one child does not automatically reach an unrelated sibling. [PDA authorization][authorization-code], [synchronous inheritance][scheduling-code].

```mermaid
flowchart TD
    C["Controller"] -->|"sync with vault seed"| V["Vault actor: authorized by grant"]
    V -->|"sync descendant"| H["Inherited grant context"]
    C -->|"separate sync sibling"| S["No grant inherited from V"]
    V -.->|"promoted async"| R["PDA grant context cleared"]
```

The diagram tracks the vault grant only. Independent transaction credentials can still authorize accounts on any of these paths. Promotion does not turn async into a synchronous grant carrier. A promoted async delivery clears inherited PDA grants and attached seeds while retaining independently available transaction credentials. [Async authority reset][async-auth-code].

Derive seeds for an instance and resource role, such as `vault(order_id, asset_id)` or `registry(namespace_id)`. Avoid a broad seed that authorizes unrelated resources. Review the authority a seed gives the entire permitted subtree, not only the first message. [Instance-specific PDA guidance][authorization-guide].

### Atomicity comes from the transaction, not from `Complete`

Public execution produces a `PublicOutcome` containing final states, events, and async messages. The transaction applies the outcome as a unit. The transaction documentation states that a failure during execution discards the operation's state changes. [Execution engine][execution-full], [Transactions][transactions-guide].

In this application pattern, `Settling` and the `Complete` self-message serve another purpose. They prevent a callback from reentering an apparently stable state while external effects are still executing.

The correct distinction is:

```text
transaction atomicity
    ≠
reentrancy protection
    ≠
protocol completion marker
```

`Settling` solves the second problem. `Complete` solves the third. The runtime solves the first.

This decomposition keeps transaction atomicity, reentrancy protection, and protocol completion distinct.

#### What failure rolls back

A failed application execution does not commit its staged actor changes, events, or mailbox publications. However, a chargeable public execution can still consume fees and advance signer nonces. “Application effects revert” does not mean “the entire chain state is unchanged”. [Charged failure behavior][charged-failure-code], [settlement output][settlement-code].

A delayed async receiver runs in a later transaction. Its failure cannot roll back the sender's earlier committed transaction. If completion must be atomic, design the operation around participants available in the same transaction. [Delayed delivery contract][async-code].

#### Validity windows are half-open

Handlers contribute block and timestamp windows. The runtime intersects those windows. An empty intersection fails. Settlement checks the resulting window against the transaction's block and timestamp. Bounds use `[from, to)`: the lower bound is inclusive, and the upper bound is exclusive. [Validity types][validity-code], [settlement validation][settlement-code].

For example:

```text
Handler A: [100, 160)
Handler B: [120, 180)
Combined:  [120, 160)
```

In this example, 120 is valid and 160 is not. An application promising an inclusive user deadline must convert that policy explicitly and handle integer limits. It must not silently reinterpret the runtime's upper bound.

## Capabilities and gaps in the current model

The assessment below distinguishes **properties established by the runtime/docs**, **application patterns illustrated by the examples**, and **gaps or missing abstractions**.

| Topic | Current state | Assessment |
|---|---|---|
| State ownership | A handler directly accesses only its own actor state. Other information requires messages. [Actor model][actors-guide]. | Strong |
| Actor identity | `(account_id, program_account_id)` distinguishes state location from deployment. [Actor model][actors-guide], [Deployment and upgrades][programs-guide]. | Strong |
| Multi-program account | An account can host state slots for several programs. [Actor model][actors-guide]. | Powerful, but requires tooling to prevent confusion |
| Deterministic call ordering | Depth-first work stack. A subtree finishes before its sibling. [Execution engine][execution-full]. | Strong and composable |
| Atomic synchronous composition | A subtree failure can invalidate the transactional execution. [Messages and handlers][messages-guide], [Transactions][transactions-guide]. | Strong |
| Replies | Ordinary messages. The requester must authenticate the sender. [Messages and handlers][messages-guide]. | Correct, but requires substantial boilerplate |
| Reentrancy | Possible through callbacks in the same call tree. There is no automatic actor policy. [Messages and handlers][messages-guide]. | Needs an explicit pattern |
| Authorization | Sender, account authorization, and scoped PDA grants are separate. [Authorization][authorization-guide], [Execution engine][execution-full]. | Very good foundation |
| Public/private composition | The runtime represents and verifies the boundary between private and public execution. [Execution engine][execution-full], [Boundary replay][boundary-code]. | Strong differentiator |
| Delayed async | Private destinations can receive stored messages. Async messages can also be promoted. [Messages and handlers][messages-guide], [Execution engine][execution-full]. | Useful, but semantically complex |
| Conventional per-actor mailbox | Not the general execution model. | Should not be added just to imitate Erlang |
| Backpressure | No application-level flow-control contract equivalent to stream systems. | Gap for high-volume async protocols |
| Request correlation | Manual. An application can avoid IDs by allowing a single outstanding read. [Application example](https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/reads.rs). | Simple now, but limits protocol concurrency |
| Continuations | Manual through enums such as `Pending`. [Example application states][old-state]. | Important ergonomics gap |
| Reentrancy guard | Manual through `Settling`. [Example application states][old-state]. | Should become an SDK standard |
| Message schema versioning | Borsh bytes are part of the protocol. The docs warn that old async messages can survive an upgrade. [Deployment and upgrades][programs-guide]. | Major risk without tooling |
| Interface contracts | Rust types/IDL exist, but there is no first-class actor interface equivalent to a typed actor protocol. | Gap |
| Authority declaration | Guards reside in handlers and are not formally described as part of the interface. | Auditability gap |
| Resource/call budgeting | Developers reason manually about fan-out, call depth, state reads, and proving cost. | Gap |
| Lifecycle | No conventional `spawn/start/stop/supervisor`, because it does not fit the model. | Not necessarily a gap |
| Observability | Events and outcomes exist, but a high-level call/reply/authorization trace is not the primary contract. | Tooling gap |
| Upgrade safety | Deployment identity helps, but persistent async messages and Borsh make upgrades delicate. [Deployment and upgrades][programs-guide], [Version policy][version-policy]. | High priority |

A useful conceptual distinction also exists between LEZ and other actor systems. NI Actor Framework encapsulates operations in message classes that usually dispatch to actor methods. Erlang/Pekko/Actix use inboxes. Orleans uses turn-based scheduling per grain. [NI Message:Do][ni-message], [Erlang processes][erlang], [Pekko actor model][pekko], [Orleans scheduling][orleans].

The most useful equivalence is:

| Classic actor system | LEZ analogy | Where the analogy breaks |
|---|---|---|
| Actor identity | `Actor { account, program }` | LEZ does not imply a live task |
| Private actor state | `ActorState` | Can be public or private |
| Message protocol | Borsh payloads | Delivery also carries proof/authorization semantics |
| Actor turn | A handler invocation | Several invocations can belong to the same transaction |
| Ask/reply | Message + reply message | A reply causes reentry and needs continuation state |
| Mailbox | Private async mailbox | Not the normal queue for all calls |
| Supervision | Transaction failure / application recovery | No equivalent parent actor lifecycle |
| Reentrancy | Usually avoided by a single mailbox turn | LEZ callbacks can reenter during the same transaction tree |

This suggests a guideline: **LEZ's high-level abstraction should be “transactional stateful actors with message protocols”, not “distributed processes with mailboxes”.**

## Best practices immediately applicable to LEZ 0.4

### Treat actor boundaries as ownership boundaries

Create actor state when an entity should own its state and invariants, not merely to call a function.

A generic AMM can use this division:

```text
(config_id, AMM)          → namespace policy/configuration
(pool_id, AMM)            → pool invariants and accounting
(holding_id, Token)       → balance/token ownership
(lp_definition, Token)    → LP token issuance
(pool_id, Oracle)         → Oracle state associated with the pool
```

This avoids duplicating Token rules inside the AMM and preserves a single semantic authority over debit/mint/burn. `Config` and `Pool` are application states that express different responsibilities. [Example application states][old-state].

The corollary is: do not create an actor merely as a namespace for stateless functions. In LEZ, this introduces messages, serialization, call depth, and possibly proving cost without meaningful state isolation.

### Authority over data stays with its owner

A read reply is a snapshot. It does not transfer authority over the underlying variable. If another actor can change that variable, a cached copy needs an explicit consistency rule.

For example, an Order can store the quantity it reserved without becoming the authority over Inventory's total stock. If the application copies total stock, it must define when the copy is refreshed and which operations can invalidate it. Mutation checks still belong to Inventory.

Separate recorded application quantities from raw balances. A transfer directly into a holding does not automatically execute another program's accounting policy. Define whether such transfers affect pricing, capacity, rewards, or only a later reconciliation operation. This is a protocol choice, not an automatic consequence of account co-location.

### Keep dependency selection outside untrusted operation data

Authenticate replies from the configured deployment and account. Validate the decoded response against the expected role. A correctly authenticated reply from an incompatible implementation can still violate application assumptions.

An external command should describe intent and limits. It should not substitute trusted balances, policy settings, or dependency deployments unless the protocol explicitly permits and authenticates those changes.

For administration, a participant can speak through its own actor of a trusted program. That actor checks receiver authorization before forwarding the operation. The receiving actor then authenticates both the forwarding account and its trusted program. This avoids treating an arbitrary account field as proof of ownership. [Participant actors and forwarding][authorization-guide].

### Model messages as domain operations, not generic setters

Prefer:

```text
SwapExactInput {
    input_holding,
    output_holding,
    amount_in,
    min_amount_out,
    deadline
}
```

over an equivalent of:

```text
SetInput(...)
SetOutput(...)
SetAmount(...)
SetDeadline(...)
ExecuteSwap
```

The first expresses an atomic intent. The second creates artificial intermediate states and temporary invariants.

This lesson also scales well in NI AF and classic actor systems. Messages should represent a protocol, not disguised shared memory. The reason is even stronger in LEZ because each additional round trip can affect execution-tree size and the proof.

### Separate four protocol categories

I would recommend a uniform convention across LEZ programs:

```rust
pub enum CommandV1 { ... }       // supported external input
pub enum InternalV1 { ... }      // protocol messages between deployment actors
pub enum ReplyV1 { ... }         // authenticatable replies
pub enum EventV1 { ... }         // non-executable observation
```

For example, an application can use `Message`, `Internal`, `StateReply`, and dependency-specific Token/Oracle messages for these roles.

However, **`Internal` should never mean “safe because the enum is named Internal”**. The LEZ docs explicitly recommend using `input.from` to decide which family can be decoded. [Messages and handlers][messages-guide].

The order for reliable handling is:

```text
1. Inspect the current state.
2. Inspect the runtime sender.
3. Determine the permitted message family.
4. Decode that family.
5. Validate the complete sender.
6. Validate the required authorization/capability.
7. Apply the transition.
```

This reduces the surface for cross-protocol confusion and avoids depending only on Borsh decode failure.

### Authenticate the Actor, not payloads that claim an identity

Never accept:

```rust
Internal::AdminAction {
    claimed_admin: AccountId,
    ...
}
```

as proof that the admin sent the operation.

The trusted origin is `input.from`. For sensitive operations, compare:

```text
from.account_id
AND
from.program_account_id
```

when the contract requires a specific actor. A pending read should apply this check to its expected reply.

Also, do not confuse this with `is_authorized`. The ideal policy should be explicit:

```text
required_sender = Actor(...)
required_receiver_authorization = true|false
required_pda_capability = ...
```

instead of a single generic concept of “authorized”.

### Make continuations explicitly typed

A serialized `Pending` state is a valid continuation pattern for 0.4. However, I would avoid a monolithic `Pending` carrying many `Option<T>` values as the protocol grows.

Prefer:

```rust
enum PoolState {
    Ready(Pool),

    ReadingConfig {
        pool: Pool,
        request: Operation,
        expected: Actor,
    },

    ReadingInputHolding {
        pool: Pool,
        request: Operation,
        config: ConfigSnapshot,
        expected: Actor,
    },

    ReadingVaults {
        ...
    },

    Settling {
        next: Pool,
        settlement_id: SettlementId,
    },
}
```

instead of:

```rust
Pending {
    config: Option<_>,
    pool: Option<_>,
    holdings: Vec<_>,
    remaining: Vec<_>,
    ...
}
```

when complexity grows beyond a few stages.

The benefit is that impossible states become harder to represent. A `ReadingInputHolding` cannot accidentally exist without config, and a `Settling` cannot be confused with a read-reply stage.

An application can keep `Pending` relatively controlled by permitting **one outstanding request per actor**. This is a useful simple starting point. Avoiding request IDs and protocol concurrency introduced merely because other actor frameworks have them prevents an entire class of ordering/correlation bugs.

### Use reentrancy guards for every operation with external effects

The practical rule should be:

```text
If the actor publishes new stable state
and then calls external actors,
assume callbacks/reentrancy.
```

Therefore:

```text
Ready
  ↓ validate / compute
Settling(next_state)
  ↓ external calls
Settling(next_state)   // callbacks rejected or strictly permitted
  ↓ self Complete
Ready(next_state)
```

is an excellent LEZ pattern.

In this pattern, `Settling` means external calls are in progress. Only the actor's own completion should unlock the state. The dispatcher must enforce that policy.

I would extend this rule. Callbacks during `Settling` should be **denied by default**, with a small allowlist of messages explicitly safe for reentry. Do not allow “any message that does not mutate much”.

This matters even more because the depth-first scheduler lets an external call complete its subtree before the caller executes the next sibling. [Execution engine][execution-full].

### Order settlement as Checks → Effects → External interactions → Commit marker

The classic “checks-effects-interactions” pattern needs an adaptation for LEZ:

```text
Authenticate inputs/replies
        ↓
Validate all invariants
        ↓
Compute entire intended stable state
        ↓
Stage Busy/Settling(next stable state)
        ↓
Emit narrowly scoped external effects
        ↓
Self-completion last
```

Do not partially update `Ready` between external calls.

Use sync for effects that must all be atomic. Use async for notifications that can survive and be processed later.

**If correctness depends on the receiver accepting the effect, do not use async as a gas/proof optimization.** The documentation emphasizes that the sender of a stored async message does not later receive equivalent failure propagation. [Messages and handlers][messages-guide].

### Choose sync or async by failure semantics

A useful matrix is:

| Need | Delivery |
|---|---|
| The effect must participate in the same commit/rollback | `SyncMessage` |
| Must carry a scoped PDA grant | `SyncMessage` |
| Must read state and receive a reply now | `SyncMessage` |
| A third party's private destination may be unavailable | `AsyncMessage` |
| A notification can be processed later, and independent failure is acceptable | `AsyncMessage` |
| “I want parallelism” | Neither one alone |
| “I want to reduce call depth” | Redesign the protocol. Do not use async blindly |

### Bound fan-out and depth as protocol resources

In LabVIEW AF, the danger of many messages usually appears as queue backlog/latency. In LEZ, the dominant cost differs. Each message can mean more serialization, guest executions, declared public actors, private witnesses, boundary evidence, and proving work.

Therefore, each public API should have a documented **complexity envelope**:

```text
max synchronous calls
max actors touched
max read/reply rounds
max async emissions
max public/private boundary crossings
max serialized continuation bytes
```

An example AMM can read config and holdings sequentially. The number of read/reply pairs grows linearly with the number of snapshots. Repeated serialization of a growing continuation can make total byte and execution costs grow faster. For a workload of 50–100 reads, measure these costs before copying this pattern.

### Derive PDAs by capability, not only for address convenience

A seed that authorizes more accounts/actions than an operation actually needs grants excessive capability.

Semantically, prefer:

```text
vault(pool, token)
fee_holding(config, token)
lp_lock(pool)
```

over broad seeds such as:

```text
amm_authority(config)
```

used for everything.

LEZ's documented principle is to make PDA derivation instance-specific to prevent cross-instance grant reuse. [Authorization][authorization-guide].

During code review, treat each emitted `pda_seeds` like an `approve()` or a capability token. **Exactly what is the maximum authority this seed can grant to the subtree?**

### Version bytes as a persistent protocol

Borsh enum discriminants and field order are the wire protocol. This matters even more in LEZ because an async message for a private actor can remain stored and be collected after a program upgrade. The deployment documentation itself highlights this scenario. [Deployment and upgrades][programs-guide].

The rule should be:

```text
Never reorder published variants.
Never change the meaning of existing bytes.
Never reuse a discriminant.
Prefer append-only changes when compatible.
For a semantic change, introduce V2.
```

Example:

```rust
enum Message {
    V1(CommandV1),
    V2(CommandV2),
}
```

or explicit envelopes:

```rust
struct ProtocolEnvelope {
    protocol_id: [u8; 8],
    version: u16,
    payload: Vec<u8>,
}
```

For async messages that can persist, I would also add a `not_after`/validity policy to the protocol when old messages are dangerous.

#### Schema and IDL obligations

An IDL can describe payload and state layouts for tooling. It does not replace runtime sender checks, receiver authorization, or state-machine validation. A schema that says a message exists is not evidence that every caller may send it.

For each message contract, document:

| Contract item | Example question |
|---|---|
| Wire identity | Which version and variant select the message? |
| Accepted state | Can this message run while another operation is waiting? |
| Sender policy | Must the sender match one actor or a trusted deployment? |
| Receiver authority | Does the operation require `is_authorized`? |
| Delivery mode | Must the receiver participate now, or may it collect later? |
| External effects | Which actors, grants, and callbacks can execution involve? |
| Compatibility | How does a new deployment handle old stored messages and state? |

This table is a documentation contract. It does not claim that the current IDL automatically expresses or enforces every item.

### Do not use events as callbacks

Events are observability outputs. Messages are the execution protocol. Mixing them creates race/provenance ambiguity. The executor explicitly treats events and async messages as distinct outcome classes. [Execution engine][execution-full].

Use an event for:

```text
SwapCompleted
LiquidityAdded
AuthorityChanged
```

and a message for:

```text
Transfer
Mint
ReadState
Complete
```

Only public execution contributes published program events. Private handler events are discarded. A whole-execution simulation can expose diagnostic information that does not appear in the committed private transaction. Do not mistake simulation output for a privacy-preserving notification mechanism. [Private event mode][private-events-code], [public event mode][public-events-code].

If a private operation requires a public announcement, explicitly send the permitted information to a public actor. That actor can emit an event after validating the message. The public message and event reveal their contents. [Event visibility][events-guide], [boundary disclosure][privacy-guide].

### Preserve core logic that is independent of privacy

Since the same program logic can operate on public or private actors, the best design avoids:

```text
if public { business rule A }
else { business rule B }
```

unless the difference is part of protocol security.

Ideally:

```text
business semantics
    independent of placement

delivery/proof/admission concerns
    handled by runtime + transaction builder
```

This is one of LEZ's largest architectural benefits and should be protected. [Actor model][actors-guide], [Public and private state][actors-guide].

For privacy, it is also useful to use blinded/private addresses as per-relationship pseudonyms instead of reusing a stable identity when unnecessary. The private mailbox documentation suggests fresh addresses per counterparty/campaign/conversation. [Private accounts and mailbox][private-guide].

## Private mailbox protocols

The global mailbox supports deferred messages to private addresses. It is not an ordinary queue that every LEZ actor consumes through a background loop. The recipient chooses when to collect a stored message by constructing a private transaction. [Mailbox model][private-guide].

### Publication and collection

For public senders, a destination needs a recovery binding already on chain or introduced by the same privacy-preserving transaction. A plain public transaction cannot introduce a new binding itself. Private senders seal messages to the recipient and do not need that public recovery binding. [Recovery binding rules][private-guide].

On collection, the receiver sees the original sender. The proof establishes message membership and publishes a message nullifier. The same stored publication cannot be successfully consumed twice. This is different from preventing two separate publications that contain the same application request. [Collection semantics][private-guide], [root construction][root-code].

For an application where duplicate effects matter, define an operation identifier and a policy for repeated requests. Do not assume an application ID replaces sender authentication or the runtime's publication nullifier.

### Receiving authority and spending authority

A regular private account can collect with a nullifying key without supplying its spending authorization key. If the owner supplies spending authority, an incoming payload can invoke an authorized operation. Sender authentication and payload policy remain necessary.

Wallets should inspect the message and request spending authority only when the user approves its meaning. The reference wallet's collection path defaults to receiving without spending authority. [Private key roles][private-guide], [collection consent][authorization-guide].

### Define stale-message behavior

A stored message can arrive after state changes or a program upgrade. Its receiver runs the program deployed when it is collected. A durable protocol should define:

- Which schema versions remain accepted.
- How expiry and obsolete requests are recognized.
- Whether repeated application requests are idempotent.
- Whether an obsolete message is consumed without an effect or rejected.
- How the receiver validates its current state independently of the sender's old assumptions.

These are application rules. They are not automatic retry, expiry, or dead-letter services provided by the message type. An application envelope might contain:

```text
NoticeV1 {
    operation_id,
    not_after_timestamp,
    payload
}
```

Specify timestamp units and expiry inclusivity in that protocol. Keep unsupported-version handling compatible with the intended collection policy. A later refusal cannot notify the earlier sender through transaction rollback. [Async upgrade contract][async-code], [program upgrades][programs-guide].

## Applying the model: a generic AMM protocol

A generic AMM illustrates how to use LEZ's architecture instead of directly porting an account-list-based smart contract design. Its actors exchange authenticated messages, scope PDA grants, and settle required effects in one transaction. The account/program pair identifies each expected reply.

### Design choices and their rationale

**Config/Pool separation.** Config represents the namespace and shared dependencies. Pool represents invariants and specific accounting. This reduces duplication and makes sense as actor ownership. [Example application states][old-state].

**Token owns the actual balance.** The AMM should not implement its own parallel debit/credit logic. It calculates, and Token executes the authorized mutation.

**Replies authenticated by the complete actor.** Storing account + program is necessary because the same account under another deployment is not the same counterparty. [Application example](https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/reads.rs).

**Narrow PDA grants.** Vault, LP lock, and fee holdings have separate seeds. This is appropriate capability design.

**`Pending` for read continuations.** In the current model, choosing one outstanding read at a time is conservative and reduces complexity.

**`Settling` + self-`Complete`.** This reusable pattern protects the interval during external calls. The final self-message restores the saved stable state after the preceding subtrees complete.

**Fully synchronous settlement where atomicity is necessary.** If Token or Oracle rejects, the swap should not appear complete. This matches sync's transactional semantics. [Messages and handlers][messages-guide], [Transactions][transactions-guide].

**Oracle mock separate from AMM semantics.** A mock can validate the integration boundary and failure propagation. It does not establish production TWAP behavior, observation accumulation, or price-history correctness.

### Consistency rules for a mature protocol

Consider **cached LP supply** in a generic AMM. If the configured Token protocol permits direct holder burns, these burns can reduce supply while the pool retains its `total_supply`/accounting snapshot. The sources then diverge. Subsequent operations may use a stale denominator. Whether direct burns are allowed and how they affect remaining holders are explicit protocol choices.

This illustrates a general rule:

> If another actor is the authoritative owner of a mutable variable, do not keep a copy as truth without a protocol that preserves equivalence.

There are three plausible solutions:

| Solution | Safety | Cost | Recommendation |
|---|---:|---:|---|
| Read the LP definition/Token total supply before a relevant operation | High | +1 read/reply | Best immediate fix |
| Make Pool/AMM the exclusive authority for burn/mint | High if Token can express this | Lower runtime cost | Good if these are the intended semantics |
| Maintain a cache + reconciliation | Medium | More complexity | Avoid |

For an AMM, I would prefer authenticated supply reads or an explicit protocol that controls all relevant supply changes. A restricted-supply design could combine these properties:

- The AMM is the mint authority.
- Direct user burns do not change economic supply outside the protocol.
- Critical operations can still validate supply when the threat justifies the cost.

Reduce the use of `Option` inside `Pending` as new operations make stages harder to audit. A compact state can represent stages through `config: Option`, `pool: Option`, `remaining`, and similar fields. This is acceptable while small. Further complexity favors a continuation enum discriminated by stage.

I would also include an internal `operation_id` only for tracing, **not to enable concurrency yet**. Something like:

```rust
struct OperationId([u8; 16]);
```

derived deterministically from transaction context or operation data could appear in events/traces without becoming authorization.

### Worked protocol: swap

This state diagram shows the application protocol. A callback observes the staged state, so each state must define which messages it accepts.

```mermaid
stateDiagram-v2
    Pool --> Pending: Start operation and request state
    Pending --> Pending: Authenticate reply and request next state
    Pending --> Settling: Validate snapshots and stage effects
    Settling --> Pool: Exact self-sent Complete
```

The diagram assumes successful handlers. A failed required effect aborts the application transaction, as described in the rollback rules.

An illustrative protocol can be expressed as follows:

```text
Stable state:
Pool(P0)

User/root
  → Pool/AMM : SwapExactInput(req)

Pool/AMM:
  authenticate/validate envelope
  state := Pending::ReadConfig {
      pool: P0,
      request: req,
      expected: Actor(config_id, amm_program)
  }
  sync → Config/AMM : ReadState
```

Then:

```text
Config/AMM
  → Pool/AMM : StateReply(config)

Pool/AMM:
  require input.from == expected
  validate/configure next stage
  state := Pending::ReadInputHolding { ... }
  sync → Token(input_holding) : ReadState
```

This continues until the required snapshots are available.

After the reads:

```text
validate:
  deadline
  token identities
  vault identities
  balances >= recorded reserves
  amount/slippage
  fee arithmetic
  invariant

compute:
  next_pool
  token effects
  oracle effect

state := Settling(next_pool)

sync → Token(input)       debit/transfer
    └─ async credit       → vault
sync → Token(outputVault) debit with vault PDA grant
    └─ async credit       → user
sync → [fee effects]
sync → Oracle(pool)       UpdateCurrentTick with scoped grant
sync → self              Complete
```

This example requires immediate delivery of every settlement credit. Each destination must be declared public or selected for valid private promotion. A delayed publication can settle before its receiver accepts the credit. Thus, this settlement pattern must reject routes that would defer a required credit. [Scheduling][scheduling-code], [publication validation][publication-code].

Under LIFO/depth-first execution, each subtree finishes before the next sibling. [Execution engine][execution-full].

`Complete` must then require:

```text
input.from == self Actor
state == Settling(_)
message == Internal::Complete
```

and do only:

```text
Settling(next_pool) → Pool(next_pool)
```

The entire transaction is the commit unit. If a subtree fails, `Complete` does not turn partial execution into success. [Transactions][transactions-guide].

### Worked example: reserve inventory

This example is an application protocol, not a shipped LEZ program. Order runs on its owner's account and stores a configured Inventory actor. Its root command requires `is_authorized` and `from.is_none()`. Inventory enforces its own caller policy and stock invariant.

The owner requests 3 units. Inventory currently has 10 available units. Order first requests availability, then asks Inventory to reserve the requested quantity.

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

The reply does not itself reserve inventory. Inventory checks its current state when processing `ReserveStock`. The read gives Order information for its decision. It does not bypass the authoritative actor's mutation checks.

With all required actors available, successful settlement commits both the reservation and stock change. If Inventory refuses the mutation, neither application change commits. The separate fee and nonce rules still apply.

### Worked protocol: private buyer, public pool

A hybrid scenario is even more instructive:

```text
private user actor
      ↓ private execution
message toward public Pool/AMM
      ↓ recorded as PrivateToPublic boundary
public Pool/AMM executes
      ↓ may send result/effect toward private actor
runtime verifies PublicToPrivate delivery against proven boundary
      ↓
private continuation
```

The pinned runtime records `PrivateToPublic`/`PublicToPrivate` as `BoundaryStep`. On the public side, a live delivery to private must match the predicted boundary, or execution fails with `CrossMessageMismatch`. [Execution engine][execution-full], [Boundary replay][boundary-code].

This suggests a mandatory test for any hybrid DeFi protocol:

```text
Changing a single destination/amount/message byte
in the public→private delivery
must invalidate boundary/proof reconciliation.
```

A suite that extensively tests public actors still does not establish coverage of every private route. Test the relevant hybrid and private conversations explicitly.

### Worked protocol: private async

For a notification that does not need atomic settlement:

```text
Public/Private Actor A
   → async → private Actor B
```

If B is available and selected for promotion in the execution, the message may participate immediately. Otherwise, the message may enter the global mailbox for later collection. The executor explicitly distinguishes stored async messages and maintains promotion counters per placement. [Execution engine][execution-full].

B should therefore be written as a durable consumer:

```text
decode version
check sender
check expiry
check idempotency/dedup if protocol demands
validate current state independently
apply or classify as obsolete
```

Never assume:

```text
“because A sent successfully, B already applied it”
```

This is a crucial semantic difference from synchronous settlement.

## Observability and execution cost

### Trace the protocol, not only the final result

A useful development trace records the receiver, sender, stage change, delivery mode, grant source, and execution cost. Private-state traces require an appropriate local debugging environment. They should not become public telemetry by default.

An illustrative trace for the inventory example is:

```text
Root   author → Order       Reserve(3)
State  Order                Ready → Waiting
Sync   Order → Inventory    ReadAvailability
Sync   Inventory → Order    AvailabilityReply(10)
State  Order                Waiting → Settling
Sync   Order → Inventory    ReserveStock(3)
State  Inventory            Available(10) → Available(7)
Sync   Order → Order        Complete
State  Order                Settling → Reserved
Commit application effects after transaction validation
```

These trace labels are illustrative. They are not a documented command or promised built-in trace format.

### Bound work at the protocol level

Public handler invocations consume a shared transaction cycle budget. Repeated calls and serialization therefore compete for the same budget. Private calls also impose witness and proving work. [Public metering][budget-code], [private proving model][transactions-guide].

For each public command, estimate and test limits for:

- Synchronous call count and call depth.
- Distinct actors and public participants.
- Read/reply rounds.
- Async emissions and possible promotions.
- Public/private crossings.
- Payload, state, and continuation size.

Sequential reads simplify correlation but increase invocations and repeated state serialization. If a protocol needs many reads, measure the actual cost before changing the conversation structure. Any batching design must preserve state ownership, sender checks, and the receiver's mutation invariants.

A persistent mailbox is not automatic application flow control. A high-volume deferred protocol must define acceptable work, admission rules, and receiver-side processing policy. It must also tolerate recipients that do not collect promptly.

## Test matrix

An adequate LEZ suite should test **protocol semantics** as well as business logic. The matrix below applies to generic AMM, Token, Oracle, and other actor protocols.

| Category | Case | Property to prove |
|---|---|---|
| Identity | Reply from the same account, wrong program | Rejected |
| Identity | Reply from the same program, wrong account | Rejected |
| Identity | Root author sends `StateReply` bytes | Does not become a legitimate actor sender |
| Auth | Correct sender without receiver authority when required | Rejected |
| Auth | Correct authority, wrong sender program | Rejected |
| PDA | Seed from another pool | Does not authorize the current vault |
| PDA | Seed from the same namespace but another role | Does not authorize |
| PDA | Grant used by a sibling outside the intended subtree | Does not leak |
| Reentrancy | External callback during `Settling` | Rejected |
| Reentrancy | Legitimate self `Complete` | Restores state |
| Reentrancy | Forged external `Complete` | Rejected |
| Ordering | B emits C and A also emits D | C's subtree completes before D |
| Atomicity | Token debit fails | Pool/oracle/other application token effects revert |
| Atomicity | Invalid credit destination | Entire operation fails if settlement requires sync/immediate completion |
| Atomicity | Oracle fails after staged transfers | All application effects revert |
| Continuation | Out-of-order reply | Rejected |
| Continuation | Duplicate reply | Rejected after the stage advances |
| Continuation | Correct reply with invalid bytes | Rejected without state corruption |
| Supply | Direct LP burn outside the AMM | Does not create exploitable divergence in cached supply |
| Reserve | Direct vault donation | Does not change the price until `SyncReserves`, if those are the semantics |
| Arithmetic | `u64::MAX`, zero, fee/slippage boundaries | Checked arithmetic |
| Deadline | `now <`, `==`, `>` deadline | Exact inclusive/exclusive rule |
| Public actor set | Omit a required synchronous actor | Transaction rejected |
| Public/private | Altered private→public boundary | Proof/replay rejected |
| Public/private | Altered public→private destination | `CrossMessageMismatch` |
| Public/private | Private authority attempts to leak into a public subtree | Does not become a public grant |
| Async | Delayed V1 delivered after a program upgrade | V1 still decodes or is rejected safely |
| Async | Expired message | Consumed/discarded according to policy |
| Async | Distinct publications repeat an application request | Idempotent behavior when required |
| Versioning | Accidental enum reorder | CI detects ABI diff |
| IDL | Generated schema differs from the committed artifact | CI fails |
| Deployment | Deployment address ≠ ImageID | Routing/auth remains correct |
| Cost | Worst-case swap | Cycles/bytes/calls below budget |
| Fuzz | Arbitrary Borsh bytes per state/sender class | No improper dispatch path |
| Property | `x*y`/fee/share invariants | Invariants preserved across sequences |
| Differential | Old implementation vs. actor implementation | Equivalent economic outputs where expected |
| Collected provenance | Stored message used as transaction root | The original sender remains available for policy checks. |
| Async authority | Promote an async delivery after a PDA-authorized call | PDA grants are absent. Independent credentials retain their meaning. |
| Admission | Declare a fresh public actor without valid account evidence | Declaration alone does not admit the account. |
| Fees and nonces | Chargeable public execution fails | Assertions follow the separate fee and nonce rules. |
| Private identity | Use an agreed blinded sender presentation | Authentication preserves the protocol's pseudonym rules. |
| Privacy | Emit an event from a private handler | It does not appear as a public program event. |
| Publication | Public sender targets an address without a recovery binding | Publication cannot settle as a valid bound delivery. |
| Collection | Attempt to consume the same stored publication twice | The message nullifier prevents successful repeated consumption. |

An application suite should cover the following concrete protocol behaviors:

- Reply authentication.
- Callbacks during settlement.
- Token authorization.
- Actor omission.
- Oracle failure/rollback.
- Namespaces.
- Deployment addresses distinct from ImageIDs.
- LP lock.
- Deadlines.

Coverage should also include private/hybrid execution, mailbox/version upgrades, authoritative supply reconciliation, and property/fuzz tests of state-machine transitions.



## Reference index

Runtime code and guide links identify the examined revision. Application source links use their own immutable revisions. The release index provides historical context. Documentation explains the intended model. Source code takes precedence where a prose description is broader than the implementation.

| Topic | Primary references |
|---|---|
| Accounts and actors | [Guide][actors-guide], [types][account-code] |
| Handler contract | [Messages guide][messages-guide], [input and response types][input-code], [input echo][echo-guide] |
| Ordering and reentry | [Transition processing][transition-code], [message scheduling][scheduling-code], [tests][execution-tests] |
| Sender and authority | [Authorization guide][authorization-guide], [root provenance][root-code], [sender presentation][sender-code], [authorization calculation][authorization-code] |
| Transactions and failures | [Transactions guide][transactions-guide], [settlement][settlement-code], [charged failure][charged-failure-code], [validity windows][validity-code] |
| Private execution | [Hybrid validation][hybrid-code], [boundary handling][boundary-code], [privacy disclosure][privacy-guide] |
| Private mailbox | [Private accounts guide][private-guide], [publication validation][publication-code], [async contract][async-code] |
| Deployment and compatibility | [Programs guide][programs-guide], [program header][header-code], [Borsh specification][borsh-spec] |
| Events and resources | [Events guide][events-guide], [private event mode][private-events-code], [public event mode][public-events-code], [public metering][budget-code] |

The actor-system comparisons explain which assumptions do not transfer to LEZ. They are background references, not LEZ execution specifications. [Erlang][erlang], [Pekko][pekko], [Orleans][orleans], [Actix][actix], [NI Message:Do][ni-message].

[releases]: https://github.com/logos-blockchain/logos-execution-zone/releases

[version-policy]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/README.md#versioning

[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/actors.md

[programs-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/programs.md

[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs

[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/messages.md

[erlang]: https://www.erlang.org/doc/system/ref_man_processes.html

[pekko]: https://pekko.apache.org/docs/pekko/current/typed/guide/actors-intro.html

[orleans]: https://learn.microsoft.com/en-us/dotnet/orleans/grains/request-scheduling

[actix]: https://actix.rs/docs/actix/context/

[old-state]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/core/src/state.rs

[input-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371-L455

[root-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1022-L1038

[entrypoint-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L734-L752

[echo-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/echo.md

[transition-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1176-L1240

[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/authorization.md

[scheduling-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1241-L1292

[execution-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L401-L417

[transactions-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/transactions.md

[publication-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L414-L423

[boundary-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L805-L934

[private-grant-filter-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1154-L1161

[private-grants-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L679-L707

[hybrid-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L278-L371

[privacy-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/privacy/what-leaks.md

[private-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/private-accounts.md

[admission-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1089-L1108

[sender-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1296-L1317

[authorization-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321-L1359

[async-auth-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1276-L1285

[charged-failure-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L117-L174

[settlement-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L426-L468

[async-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L324-L339

[validity-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L588-L627

[ni-message]: https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/actorframework/message/do-vi.html

[private-events-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L711-L716

[public-events-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L841-L846

[events-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/integrate/events.md

[budget-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L90-L114

[account-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/account.rs#L126-L197

[execution-tests]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state/tests.rs

[header-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L510-L524

[borsh-spec]: https://borsh.io/
