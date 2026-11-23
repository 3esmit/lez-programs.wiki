# LEZ Actor Protocol Roadmap and PR 488 Case Study

> **Version note.** The case study uses the AMM and runtime revisions listed below. Its roadmap records proposals for that baseline. Use the rc3 study to identify the guarantees that still require runtime changes. [Runtime guarantees and proposals for rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements) · [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

This document contains implementation-specific analysis and proposed work. The [general LEZ actor guide](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Architecture-Report) explains runtime behavior and reusable application patterns.

## Scope and evidence

The original case study describes AMM implementation [`bcb6fd84c54561b0be54c8f79b96fabfadfa000a`][old-revision] in [PR 488][pr]. Its runtime dependency is LEZ [`616256b9c9efd2c28d4f7683b7b5d2348df7314e`][runtime].

On 12 November 2026, the inspected PR head was [`3e93f62520f9cc606ed67b82b38b87519e3bd30c`][new-revision]. That revision already implements the LP-supply reconciliation discussed below. It must not be presented as an outstanding fix at that inspected head. Later branch changes require another comparison.

This consolidation inspected source and test definitions. It did not rerun the AMM test suite. Runtime facts, application choices, historical findings, and proposed tooling are identified separately.

The [original AMM source tree](https://github.com/logos-blockchain/lez-programs/tree/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm) contains the implementation examined in the initial analysis.

## AMM state and responsibility boundaries

| Actor | Responsibility |
|---|---|
| `(owner_or_authority, AMM)` | Checks account authorization and forwards namespace or administrative requests. Forwarding preserves its state. |
| `(config_id, AMM)` | Stores dependency deployments, fee policy, and admin authority. |
| `(pool_id, AMM)` | Stores token pair, vault addresses, LP definition, recorded reserves, and LP accounting supply. |
| `(holding_id, Token)` | Owns token identity and actual balance, including user holdings, vaults, fee holdings, and the permanent LP lock. |
| `(lp_definition_id, Token)` | Owns LP definition, authoritative supply, and mint authority. |
| `(pool_id, Oracle)` | Holds Oracle state for the pool. Integration tests use a recording mock. |

The AMM computes prices, liquidity shares, and intended transfers. Token performs actual balance mutations and enforces token authorization. Sharing an account address with Oracle does not make Oracle state directly readable by the AMM. [State definitions][old-state], [Token transfer][token-transfer], [Oracle contract][oracle-contract].

Configuration separates namespace policy from pool accounting. A pool stores `config_id` and reads authenticated configuration for each operation. In the inspected implementation, fee settings and dependency addresses are fixed after initialization. `UpdateConfig` rotates authority. [Configuration handlers][config-code].

Recorded reserves differ from vault balances. Direct deposits can increase a vault without changing recorded reserves. Operations require balances to cover those reserves. `SyncReserves` explicitly incorporates excess balances. These donation semantics are an application decision. [Reserve synchronization][sync-code], [integration coverage][new-integration].

### PDA roles and authorization

| PDA | Seed inputs |
|---|---|
| Config | Owner, nonce, and config domain tag. |
| Pool | Config address and sorted token definition addresses. |
| Vault | Pool address and token definition address. |
| LP definition | Pool address and LP-definition domain tag. |
| Permanent LP lock | Pool address and lock domain tag. |
| Protocol fee holding | Config address, token definition address, and fee domain tag. |

Sorting the pair gives the same pool for reversed token arguments within a namespace. Config-dependent derivation permits independent pools for the same pair. Fee holdings aggregate one token's fees within that namespace. [PDA helpers][pda-code].

The AMM grants individual PDA seeds to specific synchronous calls. A grant can continue through that call's synchronous subtree. It does not automatically reach unrelated siblings or Token's async credit messages. The AMM grants the permanent lock seed for initialization, not for ordinary debits. Its public API does not provide arbitrary-message forwarding. [Settlement construction][settlement-code], [pool initialization][creation-code], [runtime authorization][runtime-auth].

### Entry points establish different kinds of authority

| Operation | Initial receiver and checks |
|---|---|
| `Initialize` | Owner's AMM actor requires account authorization, derives the config, and forwards with its seed. |
| `UpdateConfig` | Current authority's actor requires authorization. Config authenticates the forwarded sender against stored authority. |
| `NewDefinition` | Config validates the namespace and introduces the pool with its seed. Deposit and initial LP holdings authorize their Token operations. |
| `AddLiquidity` | Pool reads state. Deposit holdings authorize transfers. The initialized LP holding receives minted tokens. |
| `RemoveLiquidity` | LP holding authorizes burn. The AMM grants vault debit authority. |
| `SwapExactInput`, `SwapExactOutput` | User input holding authorizes debit. The AMM grants output-vault and applicable fee debits. |
| `SyncReserves` | Permissionless operation with authenticated vault reads and reserve checks. |
| `CreatePriceObservations`, `CreateOraclePriceAccount` | Explicit pool requests with a validated window and pool-authorized Oracle call. |
| `WithdrawProtocolFees` | Current authority's actor forwards an authorized request. Config authenticates authority and spends the derived fee holding. |
| `ReadState` | Requires an actor sender for the reply. Busy AMM states reject ordinary reads. |

Pool creation is not restricted to the namespace admin. Authority to administer the namespace and authority to spend the contributing holdings are separate. [Administrative forwarding][config-code], [pool creation][creation-code], [dispatcher][new-dispatch].

## Authenticated reads and settlement

The guest uses `actor_entrypoint!(raw amm_program::handle_message)`. Current state and sender provenance determine how payload bytes are decoded. Public commands, AMM internal messages, state replies, Token messages, and Oracle messages cross different trust boundaries. [Guest entrypoint][guest-code], [message definitions][message-code], [dispatcher][new-dispatch].

`Pending` retains the original request, pool snapshot where applicable, configuration snapshot, expected sender account and program, remaining reads, and collected holdings. A swap reads configuration, input holding, output holding, vault A, and vault B sequentially. One outstanding read avoids a parallel reply-aggregation protocol. [Original read state machine][old-reads], [pending state][old-state].

At the later head, liquidity additions and removals also enter `ReadingLpSupply` after the holding reads. This additional stage reads the authoritative LP definition before pricing liquidity. Swaps do not acquire that extra supply-read stage. [Updated read state machine][new-reads], [updated state variants][new-state].

```mermaid
stateDiagram-v2
    Pool --> Pending: Start and authenticate sequential reads
    Pending --> ReadingLpSupply: Add or remove liquidity
    ReadingLpSupply --> Settling: Authenticate supply and calculate
    Pending --> Settling: Other pool operation
    Settling --> Pool: Exact self-sent Complete
```

Settlement stages `Settling(next_state)` before external effects. The dispatcher accepts only `Internal::Complete` from the exact receiving actor while settling. Completion restores the saved stable state. Transaction success remains responsible for committing application effects. [Busy-state dispatch][new-dispatch], [settlement builder][settlement-code].

### Swap conversation

```mermaid
sequenceDiagram
    participant U as Transaction author
    participant P as Pool AMM actor
    participant C as Config AMM actor
    participant T as Token actors
    participant O as Oracle mock
    U->>P: SwapExactInput
    P->>C: ReadState
    C->>P: Authenticated StateReply
    loop Input, output, vault A, vault B
        P->>T: ReadState
        T->>P: Authenticated StateReply
    end
    Note over P: Validate and calculate<br/>Stage Settling
    P->>T: Transfer input into vault
    P->>T: Transfer output with vault PDA grant
    opt Protocol fee is nonzero
        P->>T: Initialize fee holding and transfer fee
    end
    P->>O: UpdateCurrentTick with pool grant
    P->>P: Internal Complete
```

Token debits emit async internal credits. For declared public recipients, those credits execute immediately within the transaction. Earlier reads or initialization establish the participants needed by these tested settlement paths. Omitting a required vault causes the integration test to refuse the operation. Public tests do not establish every private promotion or boundary route. [Token transfer][token-transfer], [swap implementation][swap-code], [integration tests][new-integration].

## Oracle and IDL boundaries

The Oracle mock validates the integration contract. It does not implement production TWAP behavior.

| Message | Trigger | Mock behavior |
|---|---|---|
| `CreateCurrentTick` | Pool creation | Records initial price and authenticated source actor. |
| `UpdateCurrentTick` | Reserve-changing operations | Validates source and updates price, or deliberately rejects for rollback tests. |
| `CreatePriceObservations` | Explicit user request | Records a window and rejects duplicates. |
| `CreateOraclePriceAccount` | Explicit user request | Records pair, initial price, and window. Rejects duplicate windows. |

Swap output comes from pool reserves and fees. The Oracle receives the resulting spot price in Q64.64 form. Swaps do not query an Oracle price to calculate output. The mock does not establish observation accumulation, timestamp handling, tick conversion, or TWAP calculation. [Oracle interface][oracle-contract], [recording mock][oracle-mock], [swap logic][swap-code].

The actor IDL describes public messages, state, and events. `Pending` uses explicit expected account/program fields. The original representation change preserved the Actor field order and Borsh layout while making those fields describable by the pinned generator. `AmmEvent::NAME` supplies event metadata. The event selector remains derived from `sha256("amm::Event")[..8]`, with the Borsh event enum as payload. [Original state representation][old-state], [event implementation][event-code], [updated IDL][new-idl].

## Historical LP-supply finding and implemented fix

The review of `bcb6fd84c54561b0be54c8f79b96fabfadfa000a` identified stale LP accounting after a direct Token burn. The declared semantics said that direct burns donate their share to remaining holders. Token reduced actual supply, but the pool retained its older `liquidity_pool_supply`. Later liquidity calculations therefore used the wrong denominator. [Review submission][supply-review], [specific finding][supply-finding].

The concrete path is:

1. An LP holder calls Token's `Burn` directly.
2. Token updates the holding and LP definition.
3. The AMM pool's cached supply remains unchanged.
4. A later `AddLiquidity` or `RemoveLiquidity` reads holdings and calculates with the cached pool supply.

Sender authentication does not prevent this divergence. The direct burn is an authorized Token operation. Reading the affected holdings also does not reveal authoritative total supply. [Original read path][old-reads], [original supply contract][old-state].

**Illustrative arithmetic:** suppose both reserves and cached supply are 10,000. A direct burn of 1,000 leaves actual supply at 9,000. A proportional deposit of 100 units per reserve should mint 90 LP under the intended current-supply rule. Using the stale supply would mint 100. This illustrates the denominator error. The regression tests exercise actual program operations. [Supply regression tests][supply-tests].

### Status at the inspected later head

The fix is present at `3e93f62520f9cc606ed67b82b38b87519e3bd30c`:

- `ReadingLpSupply` is appended to the state enum.
- Additions and removals request the configured Token actor for the LP definition.
- The shared reply guard authenticates both expected account and program before decoding.
- The returned definition replaces the pool snapshot's cached supply before liquidity calculation.
- The read carries no mint-authority PDA seed.
- The minimum-liquidity check runs after reconciliation.

Sources: [updated reads][new-reads], [updated state][new-state], [dispatcher][new-dispatch].

Source tests cover the LP read's sender and grant policy, new liquidity after direct burns, and withdrawals that preserve the intended donation semantics. Their presence was inspected during this consolidation. Passing execution was not independently rerun here. [Unit test][new-unit], [integration regressions][supply-tests].

The earlier analysis considered three options: read authoritative supply, restrict mint/burn paths, or reconcile a cache through a broader protocol. The implemented choice is the first. Restricting direct burns would change the intended token semantics and is not required to describe this fix.

## Evidence limits and further validation

| Area | Inspected evidence | Further validation target |
|---|---|---|
| Reply authentication | Guards and negative unit tests. | Preserve account/program checks in every new continuation stage. |
| Settlement reentry | Busy-state guard and self-completion tests. | Exercise adversarial callbacks on each external-effect path. |
| Token authority | Missing-authority integration cases. | Keep user credentials separate from vault PDA grants. |
| Declared participants | Omitted-vault refusal test. | Cover newly introduced actors and admission requirements. |
| Rollback | Oracle rejection after token effects. | Assert application rollback without incorrectly requiring fee/nonce rollback. |
| Namespace and identity | Separate configs and deployments distinct from image IDs. | Keep dependency and PDA identity tied to the configured deployment. |
| LP supply | Reconciliation and direct-burn regressions at the later head. | Retain these regressions as liquidity logic evolves. |
| Permanent LP lock | Removal and direct-spending rejection cases. | Preserve the absence of a debit grant for the lock. |
| Deadlines | Inclusive application deadline and maximum-value tests. | Keep conversion distinct from the runtime's half-open windows. |
| Oracle | Recording mock and injected failures. | Test actual Oracle history and TWAP behavior when that implementation is integrated. |
| Private/hybrid paths | Runtime supports these paths. | Add application-level proof/replay, promotion, and blinded-identity scenarios. |
| Upgrade behavior | IDL and serialized types exist. | Deliver older stored messages against upgraded state and handlers. |
| Property and fuzz tests | Example-specific unit and integration cases. | Exercise valid operation sequences, malformed bytes, and state/sender classes. |

This table identifies validation work. It does not classify every untested case as a demonstrated bug. [AMM unit tests][new-unit], [AMM integration tests][new-integration], [runtime validity and settlement][runtime-settlement].

## Recommended runtime, SDK, and IDL changes

The following APIs and metadata are proposals, not implemented runtime guarantees. The changes below do not require replacing the actor model. Instead, they aim to expose the runtime's existing invariants and make them checkable.

| Priority | Change | Layer | Compatibility | Main benefit |
|---|---|---|---|---|
| P0 | First-class typed protocol envelopes/versioning | SDK + IDL | Additive | Removes part of the Borsh/upgrade risk |
| P0 | Declarative sender/auth requirements | SDK + IDL | Additive | Auditability/security |
| P0 | Standard request/reply/continuation framework | SDK | Additive | Reduces bugs in manual `Pending` handling |
| P0 | Reentrancy-safe state-machine helpers | SDK | Additive | Standardizes `Settling` |
| P0 | Async mailbox lifecycle metadata | Runtime + protocol | May be additive | Prevents indefinite/obsolete messages |
| P1 | Static call/effect manifest | IDL/tooling | Additive | Composition, transaction building, and auditing |
| P1 | Execution trace / call graph | Runtime/tooling | Additive | Debugging and observability |
| P1 | Resource/proof budget introspection | Runtime/tooling | Additive | Predictable cost |
| P1 | Batch/read composition primitive | SDK/runtime | Additive | Reduces round trips |
| P1 | Explicit async delivery class names | SDK | Alias/deprecation | Removes semantic ambiguity |
| P2 | Protocol capability/interface types | SDK/IDL | Additive | Decouples programs |
| P2 | Compile-time state-machine/codegen | SDK/macros | Additive | Safety for complex protocols |

### Versioned protocol envelope

Today, the Rust+Borsh type is effectively the ABI. The IDL should make the following explicit:

```text
protocol name
protocol version
message selector/discriminant
field schema
direction
delivery semantics
persistability
```

Conceptual example:

```rust
#[lez_protocol(name = "amm", version = 1)]
pub enum AmmCommand {
    SwapExactInput(...),
    ...
}
```

The generated IDL could expose:

```json
{
  "message": "SwapExactInput",
  "protocol": "amm",
  "version": 1,
  "delivery": ["sync-root"],
  "sender_policy": "external",
  "state": ["Pool"],
  "may_emit": [
    "token::Transfer",
    "oracle::UpdateCurrentTick"
  ]
}
```

This would help transaction builders, auditors, and wallet tooling.

### Authorization as part of the interface

Today, a function may require:

```text
from == exact Actor
is_authorized == true
PDA seed X
```

but the policy is scattered across the code.

I would add IDL metadata:

```rust
#[lez_message(
    sender_program = "self",
    receiver_auth = "not-required",
    callable_in = "Pending"
)]
Internal::StateReply(...)
```

and:

```rust
#[lez_message(
    receiver_auth = "required"
)]
Admin::UpdateAuthority(...)
```

This **should not replace runtime checks**. It should generate checks and documentation from a single source.

An audit could then automatically answer:

```text
Who can produce this message?
What authority does it require?
In which states is it accepted?
What capabilities can it propagate?
```

### Standard continuation API

The current ergonomics force each program to rediscover `Pending`.

A helper could be:

```rust
let request = ctx
    .request::<TokenState>(token_actor)
    .expect_reply_from(token_actor)
    .continuation(Continuation::AfterInputRead { ... });
```

The runtime/SDK could generate a correlation token that **does not rely on the payload alone for trust**. It must be associated with the expected sender/state stage.

For the common case of a single outstanding request, a zero-ID API is better and cheaper:

```rust
Await::<ExpectedActor, ReplyType, NextStage>
```

A protocol should pay the cognitive and serialization costs of correlation IDs only when it needs multiple outstanding reads.

### Declarative reentrancy policy

The `Settling` pattern deserves a first-class helper:

```rust
#[non_reentrant]
enum State {
    Ready(...),
    #[busy(allow = [Internal::Complete])]
    Settling(...),
}
```

The macro could generate:

```text
reject external messages
require self sender for Complete
ensure Complete unwraps expected variant
```

This captures one of PR 488's best decisions as a reusable framework pattern.

### Effect manifest

For each command, the IDL should be able to describe the effect envelope:

```text
SwapExactInput
  reads:
    Config
    TokenHolding x4
  sync calls:
    Token.Transfer ≤ N
    Oracle.UpdateCurrentTick ≤ 1
    Self.Complete = 1
  async:
    Token internal credit ≤ N
  actor roles:
    pool, config, input holding, output holding, vaults, oracle
```

Destinations do not need to be entirely static. Parameterized roles can exist.

This would allow:

1. Automatic construction of the public actor set to declare.
2. Detection of an “undeclared actor” before proving.
3. Estimates of proving/execution cost.
4. Detection of accidentally unbounded fan-out.
5. Generation of protocol diagrams and traces.

This is particularly suitable for LEZ because public transactions already need to declare reachable public actors. [Transactions][transactions-guide].

### Make the async mailbox lifecycle explicit

The documentation acknowledges that an old async message can exist for a long time and be delivered after an upgrade. [Deployment and upgrades][programs-guide].

This calls for lifecycle primitives:

```text
protocol_version
created_at / validity
expiration
message class
optional deduplication/idempotency key
```

Ideally, the mailbox should not force every application to invent its own mechanisms for:

```text
expired
superseded
already processed
unsupported version
```

There should also be an explicit failure policy for delayed messages. Since the original sender is not waiting for an atomic response, the receiver should be able to classify:

```text
consume-successfully
consume-as-expired
consume-as-unsupported
retryable
poison/dead-letter equivalent
```

without compromising privacy.

I do not recommend copying Akka/Erlang's dead-letter queue literally. The representation must respect that the recipient can be private and that the message's existence/metadata can itself carry information.

### Deterministic call trace

The `work_stack` and `BoundaryStep` structures already contain enough information to build an excellent tracing tool. [Execution engine][execution-full].

A development trace could show:

```text
#0 Root   user -> Pool/AMM       Swap
#1 Sync   Pool/AMM -> Config/AMM ReadState
#2 Sync   Config/AMM -> Pool/AMM StateReply
#3 Sync   Pool/AMM -> Token/...  ReadState
...
#8 State  Pool/AMM Pool -> Pending -> Settling
#9 Sync   Pool/AMM -> Token/...  Transfer [grant vault(...)]
#10 Async Token/... -> Token/... Credit [promoted]
#11 Sync  Pool/AMM -> Oracle/... UpdateTick
#12 Sync  Pool/AMM -> Pool/AMM   Complete
#13 State Pool/AMM Settling -> Pool
```

With columns for:

```text
actor
sender
state pre/post hash
authorization source
PDA grants
message bytes/schema
public/private
boundary crossing
guest cycles
serialized bytes
```

For LEZ, the most useful equivalent of the Execution Trace Toolkit in systems such as LabVIEW AF would be a **transaction/message graph trace**. It would not be a thread trace.

### Batch reads without a shared-state shortcut

An actor's ability to read only its own state is a good property. It should not be relaxed to “any program can introspect any account”.

However, the read protocol can become easier to use.

One compatible option is to standardize:

```rust
ReadState {
    reply_to,
    projection: ...
}
```

or allow a service actor to reply with an authorized composition of data.

A more aggressive runtime option would be a `read-only call` primitive, semantically equivalent to a sync message+reply. It would operate without the second guest invocation when certain conditions can be proven. This needs care to avoid creating a second authorization semantics or allowing observation that is currently possible only through a message.

I would start with SDK/protocol batching before changing the runtime.

### Interface/capability protocols

The useful equivalent of a LabVIEW Interface, Akka typed protocol, or Rust trait is a **message interface**, not actor inheritance.

For example:

```rust
#[lez_interface("fungible-token", version = 1)]
trait FungibleToken {
    message ReadHolding(...) -> HoldingReply;
    message Transfer(...);
    message Mint(...);
    message Burn(...);
}
```

An AMM could depend on:

```text
FungibleToken v1
```

instead of depending semantically on an entire concrete enum from the `token` implementation.

However, security still requires pinning/configuring the **deployment actor/program that implements the interface**. “Implements the same IDL” does not establish trust.


## Recommended order of work

The recommended roadmap, in order, is:

1. **Preserve the corrected economic invariants and adversarial tests.** The LP-supply correction is already present at the inspected later head. Keep `Settling`, sender authentication, and scoped grants conceptually as they are. Retain the direct-burn regressions. [Implemented correction][new-reads], [regressions][supply-tests].

2. **Formally define the LEZ Actor Protocol Model** in the documentation. Actor ≠ process, Sync ≠ blocking RPC, and Async ≠ background execution. A private mailbox ≠ a universal actor inbox. Reentrancy within the same transaction is possible. Sender and authority are independent. This will prevent implementers from importing incorrect assumptions from Akka/Erlang/AF.

3. **Introduce protocol/version metadata in the IDL and ABI compatibility checks in CI**. This is particularly urgent because the project still declares no general backward compatibility and because persisted async messages can survive upgrades. [Version policy][version-policy], [Deployment and upgrades][programs-guide].

4. **Create official helpers for authenticated request/reply, continuations, and non-reentrant settlement**. The AMM already provides an excellent prototype: `expected Actor`, `Pending`, `Settling`, and self-`Complete`. A framework should reduce boilerplate without hiding the guarantees.

5. **Add declarative authorization/effect metadata** to the IDL. Include permitted sender programs, exact sender roles, receiver authorization, and PDA capability roles. Also include states where a message is accepted and effects it can emit.

6. **Build transaction/message graph tracing and cost profiling** from `work_stack`, `BoundaryStep`, staged states, grants, and guest execution. The necessary runtime structure already exists. [Execution engine][execution-full].

7. **Formalize the async mailbox lifecycle**, with version, expiry, idempotency, and safe handling of unsupported/obsolete messages. Avoid public retry/dead-letter metadata that compromises privacy.

8. **Create an official suite of hybrid public/private protocol tests.** Include boundary mutation, grant leakage, and async promotion. Test equivalence between `WholeExecution`, private proof, and public replay. The runtime already verifies boundary structure. Program tooling should make it easy to test. [Boundary replay][boundary-code].

9. **Add typed protocol interfaces/capabilities**, so AMM, Oracle, Token, and future programs depend on narrow, versioned contracts instead of entire concrete enums. The configured deployment remains the trust anchor. The interface provides compatibility, not authentication.

10. **Only then optimize round trips and batching.** The AMM's sequential continuation is deliberately simple. Before introducing parallel outstanding reads, correlation IDs, or speculative execution, profiling should show that reads/replies are a real bottleneck. Otherwise, the optimization trades cycles for a state machine that is much harder to audit.

The resulting architectural direction is coherent. **LEZ should evolve into a system of transactional, typed, state-machine-oriented, privacy-aware actors**, not a reproduction of a traditional actor runtime.

The architecture already has the hardest primitives: state isolation, deterministic call trees, transaction atomicity, sender provenance, scoped authorization, and public/private proof boundaries. The largest gain will now come from making these properties **declarative, versioned, observable, and difficult to misuse**. Adding scheduling or mailbox abstractions that do not match LEZ's problem would offer less benefit. [Actor model][actors-guide], [Execution engine][execution-full], [Authorization][authorization-guide].


## Sources

| Evidence | Links |
|---|---|
| Historical and inspected revisions | [Original implementation][old-revision], [later inspected head][new-revision], [PR][pr] |
| LP-supply finding and correction | [Review][supply-review], [finding][supply-finding], [updated reads][new-reads], [regressions][supply-tests] |
| Actor protocol | [Messages][message-code], [guest][guest-code], [dispatcher][new-dispatch], [state][new-state] |
| Ownership and custody | [PDA helpers][pda-code], [config][config-code], [pool initialization][creation-code], [Token transfer][token-transfer] |
| Settlement and Oracle | [Settlement][settlement-code], [swap][swap-code], [sync][sync-code], [Oracle contract][oracle-contract], [mock][oracle-mock] |
| Serialized interfaces | [Events][event-code], [IDL][new-idl] |
| Tests and runtime | [Unit tests][new-unit], [integration tests][new-integration], [runtime authorization][runtime-auth], [runtime settlement][runtime-settlement] |

[old-revision]: https://github.com/logos-blockchain/lez-programs/tree/bcb6fd84c54561b0be54c8f79b96fabfadfa000a

[pr]: https://github.com/logos-blockchain/lez-programs/pull/488

[runtime]: https://github.com/logos-blockchain/logos-execution-zone/tree/616256b9c9efd2c28d4f7683b7b5d2348df7314e

[new-revision]: https://github.com/logos-blockchain/lez-programs/tree/3e93f62520f9cc606ed67b82b38b87519e3bd30c

[old-state]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/core/src/state.rs

[token-transfer]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/token/src/transfer.rs

[oracle-contract]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/core/src/oracle.rs

[config-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/config.rs

[sync-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/sync.rs

[new-integration]: https://github.com/logos-blockchain/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/integration_tests/tests/amm.rs

[pda-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/core/src/lib.rs

[settlement-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/settlement.rs

[creation-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/new_definition.rs

[runtime-auth]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321-L1359

[new-dispatch]: https://github.com/logos-blockchain/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/lib.rs

[guest-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/methods/guest/src/bin/amm.rs

[message-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/core/src/message.rs

[old-reads]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/reads.rs

[new-reads]: https://github.com/logos-blockchain/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/reads.rs#L124-L208

[new-state]: https://github.com/logos-blockchain/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/core/src/state.rs

[swap-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/swap.rs

[oracle-mock]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/integration_tests/mocks/src/oracle.rs

[event-code]: https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/core/src/event.rs

[new-idl]: https://github.com/logos-blockchain/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/artifacts/amm-idl.json

[supply-review]: https://github.com/logos-blockchain/lez-programs/pull/488#pullrequestreview-5860127750

[supply-finding]: https://github.com/logos-blockchain/lez-programs/pull/488#discussion_r4538965874

[supply-tests]: https://github.com/logos-blockchain/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/integration_tests/tests/amm.rs#L428-L524

[new-unit]: https://github.com/logos-blockchain/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/tests.rs#L145-L239

[runtime-settlement]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L117-L174

[transactions-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/transactions.md

[programs-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/programs.md

[execution-full]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs

[version-policy]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/README.md#versioning

[boundary-code]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L805-L934

[actors-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/actors.md

[authorization-guide]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/authorization.md
