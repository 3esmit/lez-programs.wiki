# LEZ model and version scope

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Foundations](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#foundations) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

**On this page**

- [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)
- [The LEZ model](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#the-lez-model)
- [Which actor-system ideas transfer](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#which-actor-system-ideas-transfer)

## Scope and version

This guide describes LEZ `v0.4.0-rc3` at commit `bafd07be0701398f9bc435f73ab05e9a7936c301`. GitHub marks this tag as a prerelease. The project publishes releases as Git tags and gives no backward compatibility guarantee at this stage. Check other 0.4.x tags separately. [Release tag][release-tag] · [Version policy][version-policy].

The original research examined commit `616256b9`. That snapshot supplied historical examples and explanatory material. The rc3 executor, validator, circuit, and wallet define the behavior described here. The [references](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-References) identify the source for each topic.

The examples use coordinators, resource ledgers, statistics actors, and inventory actors. Their state names and pseudocode describe illustrative application protocols, not required runtime variants or deployed APIs. Keep three kinds of evidence separate: runtime-proven properties, application design choices, and behavior that still requires private/hybrid tests.

## The LEZ model

LEZ executes a transactional graph of messages. It does not execute a set of independent actor processes. Each synchronous message expands the graph immediately. The executor uses a LIFO stack, so a transition and its subtree finish before the next sibling. This produces deterministic depth-first execution.

Asynchronous delivery depends on the destination's availability and privacy. A message may execute through promotion in the current transaction. It may instead persist in the global mailbox for later collection. In a privacy-preserving transaction, selected mailbox claims run in order before the root. An optional fee transfer follows the root subtree. The executor keeps its work stack, events, publications, and authorization context separate. [Entry order][root-code]. [Execution engine][execution-full], [Messages and handlers][messages-guide].

An actor has identity `(account_id, program_account_id)`. The account selects the state location. The program deployment selects the code that interprets the state and message. An account can hold state for several programs. A program can operate on many accounts. The same application logic can serve public and private actors. The loader has different placement rules. [Actor model][actors-guide], [Deployment and upgrades][programs-guide] · [Loader placement][placement-checks].

The report assesses this model as a strong foundation for composable blockchain applications. Its main properties are precise identity, owned state, atomic calls, transaction credentials and scoped program-derived address (PDA) grants, public/private execution, and explicit delayed delivery.

The examples show how these properties support authenticated conversations and settlement:

- `Pending` saves a continuation.
- `Settling` protects the actor against reentry during external effects.
- Sender identity and authorization answer different questions.
- Settlement relies on the atomicity of the synchronous tree.

### Which actor-system ideas transfer

The comparison includes Erlang, Akka/Pekko, Orleans, Actix, and LabVIEW Actor Framework. LEZ should not be understood as a persistent mailbox per actor with an autonomous task that consumes it.

Several ideas from NI Actor Framework, Erlang/OTP, Pekko, Orleans, and Actix remain useful:

- State ownership.
- Typed protocols.
- Isolation.
- Explicit state machines.
- Separate identity and authority.
- Message compatibility.
- Reentrancy protection.
- Observability.

Other concepts do not transfer literally: supervisor trees, per-actor mailbox sizing, scheduler fairness, long-lived actor loops, ask-timeouts, and mailbox-based backpressure. The different execution model changes almost all imported best practices.

Erlang gives each process a mailbox and guarantees message order from the same sender. Pekko processes mailbox messages sequentially. Orleans serializes turns per activation by default. Actix delivers messages through an actor's mailbox/context. LEZ instead addresses transactional composition and proof across state slots. [Erlang processes][erlang], [Pekko actor model][pekko], [Orleans scheduling][orleans], [Actix context][actix].

NI Actor Framework places operations in message classes. Those classes usually dispatch to actor methods. Erlang/Pekko/Actix use inboxes, while Orleans schedules turns per grain. These differences limit the analogy with LEZ. [NI Message:Do][ni-message], [Erlang processes][erlang], [Pekko actor model][pekko], [Orleans scheduling][orleans].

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

The resulting design guideline is to treat LEZ as transactional stateful actors with message protocols. It should not be treated as distributed processes with mailboxes.

## Related pages

- [Actors, deployments, and state ownership](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State)
- [Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity)
- [Capabilities and remaining gaps](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Capabilities-And-Gaps)

---

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: Actors, deployments, and state ownership](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Actors-And-State)

[release-tag]: https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3
[version-policy]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/README.md#L77-L84
[root-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1144
[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs
[messages-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L300-L503
[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L126-L211
[programs-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/program_loader/core/src/lib.rs#L89-L158
[placement-checks]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1162-L1186
[erlang]: https://www.erlang.org/doc/system/ref_man_processes.html
[pekko]: https://pekko.apache.org/docs/pekko/current/typed/guide/actors-intro.html
[orleans]: https://learn.microsoft.com/en-us/dotnet/orleans/grains/request-scheduling
[actix]: https://actix.rs/docs/actix/context/
[ni-message]: https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/actorframework/message/do-vi.html
