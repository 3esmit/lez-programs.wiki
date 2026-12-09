# LEZ Actor Model Research

**Research question.** What does the Logos Execution Zone (LEZ) guarantee when actors exchange messages, and what must each program enforce for itself?

This guide targets LEZ **`v0.4.0-rc3` (`bafd07be`)**. Start with the release behavior and the changes that affect older examples. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)

**Stable release update.** The comparison from `v0.4.0` (`a255b42c`) to `v0.4.1` (`34782113`) covers zone-bound signatures, private-note recovery and deployment limits. Both stable tags already use explicit actor grants. The counter and AMM swap supply separate 0.4.1 testnet evidence for mixed execution. [Stable release comparison](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3#what-changed-from-stable-040-to-041) · [Authority and privacy](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy) · [Testnet evidence](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence#mixed-execution-on-the-041-testnet)

A LEZ actor has an address, a program, and state. During a transaction, one actor can ask another actor to act. The receiver can accept the request, reject it, change its own state, or send another message. These choices also apply to inventory, identity, and other programs that handle no tokens.

## Findings

1. **An actor owns one state slot.** Its account and deployed program identify that slot together. A reply can identify the actor that supplied a value. The owner of the state still decides who may change it. [Identity, handlers, and message processing](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-and-Messages)
2. **The transaction supplies atomicity.** A reply starts another invocation. Before sending a request, an application can save the step it must resume. A later invocation can see a staged change before LEZ commits it. An eligible private message can also travel beyond this transaction. [Worked reservation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Execution)
3. **Authority and privacy depend on the message path.** A sender address, a signature, and a grant answer different questions. A private caller can disclose data when it sends a message to a public actor. [Authority, disclosure, and delayed delivery](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy)
4. **Many improvements belong in programs and tools.** A guest helper can check a reply and its expected phase. A wallet can identify required participants. A guarantee that restricts every descendant call requires a rule that LEZ itself enforces. [Tooling proposals](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Tools-and-Wallets) · [Runtime proposals](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements)

**Design conclusion.** Keep state changes with the actor that owns the state. First standardize how programs version messages, check senders, and complete operations. Test a runtime change when several independent programs need a guarantee that one program cannot enforce. On rc3, immediate delivery with restricted authority was one such candidate. On both stable tags a caller can already require synchronous delivery and choose which actor grants to attach. [Stable grant rules](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L346-L381) · [Original actor roadmap](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Protocol-Roadmap#recommended-order-of-work) · [Runtime improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements)

## Read the research

| Part | Question | Chapters |
| --- | --- | --- |
| **1 · The actor model** | What runs, in which order, and with whose authority? | [rc3 baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) · [Model and message processing](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-and-Messages) · [Authority and privacy](https://github.com/3esmit/lez-programs/wiki/LEZ-Authority-and-Privacy) · [Follow a reservation from request to commit](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Execution) |
| **2 · Protocol design** | How should a program choose its messages, save progress, and handle failure? | [Design an actor protocol](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Protocol-Design) |
| **3 · Improvements to LEZ and its tools** | Which gaps need an executor or proof change? Which can SPEL address? | [LEZ runtime improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements) · [SPEL and the wallet](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Tools-and-Wallets) |
| **4 · Implementation studies** | How do the same rules apply to asset ownership, payments, and markets? | [Token Program improvement proposals](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Program-Improvements) · [Payment and redemption experiments](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [AMM implementation alternatives](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study) |
| **5 · Evidence** | Which source, revision, or test supports each conclusion? | [Method, sources, and limits](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence) |

## How the implementation studies relate

Token and the automated market maker (AMM) are **two applications of the model**. Token illustrates how an actor can authorize a debit, deliver a credit, or acknowledge completion. The AMM illustrates how a consumer coordinates independent owners of balances, supply, and prices.

Four AMM branches use the existing Token interface. Two use separate Token extensions. All six originally used LEZ `616256b9`. Proposed runtime changes offer future design choices. The comparison identifies what each change could simplify and which checks would still belong to the AMM. [Token improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Program-Improvements) · [AMM comparison](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study)

## Scope and method

The original runtime target is the rc3 prerelease. The earlier research and fork guests used a separate revision, `616256b9`. SPEL at `c90ca0bc` pins rc3. [Release comparison](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)

The rc3 core passed 196 library tests, including 74 executor tests. At program revision `c8c7b34b`, 63 Token library tests passed. The guest runs passed 21 Token tests and 16 AMM tests. The AMM used the actual time-weighted average price (TWAP) oracle and clock in development mode. Across the six fork variants, 116 native AMM scenario runs passed on the rc3 executor. The total includes shared cases. Full rc3 guest runs of the six variants remain open. [Test scope and results](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence#what-ran-on-rc3)

The study compares the executor and handler contracts with established actor systems. It then uses generic protocols to explain the rules and fork tests to check specific implementations. Each proposal names the layer that would enforce it. The available measurements do not establish a general performance ranking. [Research evidence](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)
