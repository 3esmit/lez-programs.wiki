# In-depth research: composition alternatives in LEZ 0.4

> **Version scope.** This survey records the designs available at LEZ `616256b9`. The release-specific research revisits which guarantees require changes to the executor or private proofs. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) · [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)

Research date: November 13, 2026. Updated: 14/11/2026. Six alternatives only in the programs were implemented after the survey; see [six additional branches](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Implementations). On November 16, 2026, the examples were [reorganized and published in four branches](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches), with all ten original snapshots preserved. This document preserves the analysis and pseudocode of the design. The native proposals of runtime remain unimplemented. No alternative was measured in benchmark. The [additional-examples.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples) and the [comparison.md](https://github.com/3esmit/lez-programs/wiki/Token-Callback-and-Continuations) are separate works.

## Result and recommendation

There are alternatives besides choosing between Token's callback and a consumer state machine. The main differences are who calculates, who owns the assets, where the continuation lives and who guarantees the conclusion.

To preserve current custody, the first recommended experiment is a client-calculated plan, with conditions verified by the actors themselves during execution. New generic commands in Token could compare status and perform local effect together. This may avoid some consumer consultations. The price is to reject outdated plans instead of always recalculating.

For the generic addon requested, a small pure calculus interpreter is another concrete option without changing the LEZ. Token executes a limited language and validates the resulting effects. Economic rules remain in the supplied module; authority and conservation remain in the core of the Token. This requires extension of the Token program and does not give access to the states of its other actors.

To discuss changes in the protocol, the most relevant additional proposals are  post-conditions of the transaction,  Scripts with referenceable results, consumable resources and subtrees with recoverable failure. They solve different problems; none replace all others.

## Scope, method and evidence

Compatibility was assessed against:

- `lez-programs`: `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`, prototype base.
- LEZ: `616256b9c9efd2c28d4f7683b7b5d2348df7314e`, revision fixed by workspace.
- RISC Zero: sources of the `v3.0.5` version for proof composition.

Primary code and documentation of LEZ, Uniswap, Balancer, CoW, Sui/Move, Radix, Agoric, CosmWasm, Solana, Stacks, NEAR and RISC Zero were consulted. The sources are close to the statements. Analogies with other systems are design references; adaptation to LEZ is an architectural inference. External pages in moving branches can change after this query.

Two support studies detail [application, Token and SDK](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Application-Models) and [external execution templates](https://github.com/3esmit/lez-programs/wiki/Token-Composition-External-Models). This document summarizes these studies and adds post-conditions, recoverable subtrees and plans accompanied by proof.

All the code below is pseudocode proposed. No new API name indicates that this API already exists. There was no change of code in this research phase.

## What the LEZ examined already guarantees

An invocation receives its own state and the identity of the sender. The replies are new invocations. The executor applies provisional state before processing descending messages. Therefore, `Pending` is application context; `staged` is the provisional condition of effects on runtime. Transfer context to another structure does not eliminate the information required to continue. [Input of an invocation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371), [implementation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1176).

Token sends out asynchronous credits. A flow that requires atomic receipt must require and verify its execution in the same transaction. Publication for further processing is not credit confirmation. Authorization combines credentials and grants; removing inherited grants does not remove the broad credential from the transaction. [Transfer](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/transfer.rs), [authorisation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321).

Application failure discards its effects, but can preserve fees and nonce. No alternative below promises to undo a transaction that has already committed. [Failure application](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L115).

## Map of alternatives

“Without changing the LEZ” lets you change Token, consumer and SDK. It does not mean automatic compatibility with the current Token or preservation of the same custody model.

| Alternative | Smaller layer that can change | Effect on continuations | Main condition |
| --- | --- | --- | --- |
| Candidate plan and conditional commands | Consumer; Token to compare and execute | You can avoid queries; Token may need to coordinate credit | Check facts at the right time and reject outdated plan |
| Pure module interpreter | Token or consumer | Local calculation avoids a policy callback | External inputs still need authentication |
| Intents and Solver | Consumer/wallet; Token for new authorisation | Separate search and execution; does not eliminate settlement | Signature or registered order shall effectively authorize expenditure |
| Script interpreted | Consumer/SDK | Centralizes counter, registers and continuations | Restricted vocabulary and control of available authority |
| Common Ledger and netting | New consumer; optional Token | Internal operations may become local writes | Accept common custody and other state domain |
| Receipts and actors per operation | Consumer/SDK | Context persists in dedicated claim or actor | Defining single consumption, recovery and transaction boundaries |
| Plan accompanied by proof | Application Checker; native support for efficient composition | You may withdraw the calculation of the main execution | Proof does not automatically show current state or authorization |
| Native script with results | LEZ: entry, executor, ABI and evidence | Context becomes part of the execution of the transaction | Authenticated results and scope of authority per step |
| Linear resources/obligations | LEZ: effects, record of consumption and evidence | Explicit obligation can replace some manual guards | Ballast, emitter and consumption need to be verifiable |
| Post-conditions signed | LEZ: envelope and final validation | Protects conclusion; does not solve intermediate calculation | Reliable adapters for arbitrary asset states |
| Recoverable failure of subtree | LEZ: checkpoint, result and proof | Allows alternative continuation after rejection | Private rejection must be demonstrable, not chosen by the prover |

The four previous proposals — restricted authority, temporary frames, pure external policy and read sets — remain valid and are in [runtime-proposals.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals). They are complementary. References to CPI and transitional storage in the support study clarify these proposals; they have not been counted as new alternatives.

## 1. Candidate plan with distributed validation

Uniswap v2 separates quotation from invariant verification in the core. The consumer proposes a result and the contract checks conditions after operations. The external example shows the difference between looking for a solution and verifying a solution; its call and read rules are not the rules of LEZ. [Prices in v2](https://developers.uniswap.org/docs/protocols/v2/concepts/pricing), [par check](https://github.com/Uniswap/v2-core/blob/master/contracts/UniswapV2Pair.sol) pair.

In proportional redemption, the client could propose reserves, supply and exits. The consumer checks the formula and the minimums. The authenticity of the numbers is only established when their owners check the conditions.

```rust
// PROPOSAL: All Checked commands below are new.
fn redeem(plan: Candidate, signed_intent: Intent) -> ProposedEffects {
    validate_assets_actors_and_recipients(&plan, &signed_intent)?;
    validate_operation_nonce_and_expiry(&signed_intent)?;
    require(plan.expected_supply > 0)?;
    require(plan.shares == signed_intent.shares)?;
    require(plan.out_a == checked_mul_div_floor(
        plan.shares, plan.expected_reserve_a, plan.expected_supply)?)?;
    require(plan.out_b == checked_mul_div_floor(
        plan.shares, plan.expected_reserve_b, plan.expected_supply)?)?;
    require(plan.out_a >= signed_intent.min_a)?;
    require(plan.out_b >= signed_intent.min_b)?;

    // It is not a generic list of internal bytes provided by the client.
    ordered_required_calls([
        BurnChecked { shares: plan.shares,
                      expected_definition_supply: plan.expected_supply },
        TransferCheckedAndConfirmed { from: reserve_a, to: recipient_a,
            expected_balance: plan.expected_reserve_a, amount: plan.out_a },
        TransferCheckedAndConfirmed { from: reserve_b, to: recipient_b,
            expected_balance: plan.expected_reserve_b, amount: plan.out_b },
    ])
}
```

The scheme omits details of serialization, granting authority and internal state of Token. Its implementation needs the following contracts:

1. `BurnChecked` authenticates and debits share holding, linked to the definition expected. Only then sends the corresponding reduction by internal message authenticated. In the definition actor, compares the expected supply and applies the reduction together. If the comparison fails, the debit also rolls back. Holding cannot attest to supply global, and reducing only the definition would violate conservation.
2. Each transfer compares and debits the own holding, with asset, destination and validated authority. Compulsory credit must be concluded immediately.
3. The route between checks and effects must be controlled. Without arbitrary external calls between these steps, the entire sequence can be analyzed. If there are callbacks capable of changing dependencies, new ones are needed verifications, versions or other consistency mechanism.
4. Any mandatory failure aborts the effects of the application. A durable receipt credit deferred does not satisfy `Confirmed`.

The chaining preserves the link between share debit and supply reduction existing in the [current burning](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/burn.rs).

This  does not create global snapshot: different actors check at different times. Balance equality also does not detect changes that have returned to the previous value. If the policy requires detecting this history, revisions need to be kept in all relevant writes.

| Change since quotation | Example implemented with reads | New strict plan |
| --- | --- | --- |
| None: 1,000/2,000 reserves, supply 1,000, redemption 100 | Calculates 100/200 | Confirms 100/200 |
| External deposit of 500 on reserve A | Recalculate 150/200 | Rejects old expectation; client remakes plan |
| Exterior burning of 100 shares, original reserves | Recalculation 111/222 | Rejects expected supply; client redo plan |

With Token unchanged, the consumer can still validate a plan, but needs to get facts by `ReadState` and authenticated answers. Eliminating these queries requires the new conditional commands; it is not enough to rely on the quotation. [Current Reading](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/read_state.rs).

Local comparisons may only disclose acceptance/rejection, rather than the entire balance. This does not guarantee privacy: repeated queries may work as an oracle, and private accounts still require applicable witnesses and links.

## 2. Generic addon as a limited calculation language

An alternative to another actor's call is to compile a deterministic interpreter in Token. The supplied module is data: a sequence of permitted operations.

```rust
// PROPOSAL of language, not an existing plugin mechanism.
enum Op {
    Input(u16), Constant(u128),
    CheckedAdd, CheckedMulDivFloor, Minimum, RequireLessOrEqual,
}

let module = require_approved_hash_and_version(request.module)?;
let values = evaluate_without_io(module, explicit_inputs, limits)?;
let effects = validate_typed_plan(values, owner_budget, allowed_destinations)?;
execute_with_required_settlement(effects)?;
```

The core limits size, instructions, stack, memory and arithmetic. It does not allow sending messages during calculation, arbitrary syscalls or free access to the state. The result becomes a typed plan, subject to the normal Token rules. There is no specific code for each protocol in the core; there is a language and a generic effect validator.

This responds to the idea of addon without changing runtime. However, executing within the Token program does not mean executing over all its actors. The handler receives only its state. Reserves and external supply need authenticated answers, local conditions or other valid evidence. [Input of an invocation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371) invocation.

First experiment: redemption formula with multiplication/division verified, without free loops. There is no evidence that interpreting is cheaper than executing the compiled code. The initial benefit is to separate extensibility from authority, subject to the interpreter’s correctness.

## 3. Intents, Scripts and Persistent Rights

Intents: the user defines maximum expenditure, minimum output, destinations and validity; a solver looks for a solution. CoW offers reference to separate order, solution and settlement. EIP-712 helps with structure and signature domain, but does not provide replay protection by itself. [Solvers](https://docs.cow.fi/cow-protocol/concepts/introduction/solvers), [IPE-712](https://eips.ethereum.org/EIPS/eip-712).

In LEZ, a signature over message bytes does not make `is_authorized` true. A registered order demonstrates consent, but does not preserve the native authorization for a future transaction. Its settlement still requires controlled custody, permission recognized by Token or valid authorization in the settlement transaction. Partial consumption, nonce, cancellation, deployment and deadline need rules. A solver can also learn private limits or never present solution. It is an expansion of the already prototyped permissions, not a new automatic execution guarantee.

Interpreted script: a reusable program stores instruction counter, registers and expected counterparty, executing typed commands. This reduces handwritten state machines, but concentrates `Pending` on the interpreter. An arbitrary external module can still use wide authority present in the transaction; validating only its return does not prevent its own messages.

Receipts and actors per operation: authenticated deposits can generate a consumable right with owner, asset and identification. Each operation can have a PDA of its own for context and responses. This facilitates correlation and durable processes, but requires single consumption, quotas and recovery. Removing the actor cannot erase the only replay protection.

ERC-7540 provides reference to separate pending order, availability and claim; cancellation is not part of its base contract. They are persistent states between transactions, other than a provisional `Pending` in the same execution. [ERC-7540](https://eips.ethereum.org/EIPS/eip-7540).

This model is useful when a private participant is not available for immediate settlement. It does not preserve atomicity between previous deposit and later execution. NEAR's asynchronous callback illustrates the difference: its resolve limits the refund to the balance still available instead of undoing all effects. [NEP-141](https://github.com/near/NEPs/blob/master/neps/nep-0141.md), [resolve](https://github.com/near/near-sdk-rs/blob/master/near-contract-standards/src/fungible_token/core_impl.rs).

## 4. Common Ledger, netting and generic settlement core

Another architecture places economic rights in a ledger under a single actor, keeping real tokens in custody holdings controlled by the program. Internal movements change credits; deposits and withdrawals cross the Token. Balancer is reference to separate custody, internal balances and economic rules. [Vault](https://docs-v2.balancer.fi/concepts/vault/), [internal balances](https://docs-v2.balancer.fi/reference/contracts/internal-user-balances.html).

```text
PROPOSAL
Before: each step transfers assets between separate holdings.
Then: check funding -> change internal credits -> settle outputs.

Obligations: A pays 100 to B; B pays 70 to C; C pays 40 to A.
Result: A pays 60; B receives 30; C receives 30.
```

Uniswap v4 demonstrates sessions with deltas per participant/currency and closing conditioned to the resolution of obligations. Its common custody is part of the design. Swap `Pending` for a temporary map does not reproduce the architecture. [Flash accounting](https://developers.uniswap.org/docs/protocols/v4/concepts/flash-accounting), [PoolManager](https://github.com/Uniswap/v4-core/blob/main/src/PoolManager.sol).

There is also a generic way to receive allocation proposals: the core holds assets and checks the limits of each participant. Agoric Zoe demonstrates a separation between contractual logic, custody and offer protection; outcome security and the possibility of leaving the operation are distinct conditions. [Offer safety](https://docs.agoric.com/guides/zoe/offer-safety), [atomic relocation](https://docs.agoric.com/reference/zoe-api/zoe-contract-facet).

Possible adaptation today: a vault accepts protocols plans, checks for asset conservation and authorized limits, applies internal credits and confirms mandatory external settlement. Economic logic remains outside the core.

The architectural cost is substantial: shared custody, subaccount isolation, state size, concentration of trust and private witnesses. If reserves continue in independent holdings, their transfers are still required. If pools remain separate actors, sharing the vault does not eliminate your messages.

Netting also changes semantics when there are fees, hooks or intermediate restrictions. It may allow for lower initial liquidity; you need to authorize this temporary credit. Zero global sum does not demonstrate discharge: each obligation needs to be resolved. Unidentified donations do not automatically belong to the last user who requested deposit.

## 5. Plan accompanied by proof of calculation

The module can calculate outside the main execution and provide a proof, linked to the policy version, input and intent. The consumer checks this evidence and applies typed effects.

```rust
// PROPOSAL: is not available support for external modules at the base.
let statement = PolicyStatement {
    policy_image, input_commitment, intent_hash, output_plan_hash,
};
verify_policy_proof(statement, supplied_proof)?;
verify_current_state_conditions(plan.state_conditions)?;
validate_authorized_effects(plan.effects)?;
```

A proof proves a computation over inputs. It does not show that the balance used is still current, that the user authorized spending or that the credit was applied. It needs a link with status/authorization and does not replace settlement.

Possible in the program, in principle: include a suitable deterministic checker in the guest. This would be new trusted cryptographic code, with cost and viability not yet evaluated.

Efficient composition by zkVM requires explicit support: in RISC Zero, `env::verify` uses assumptions made available by the host; it is not simply “calling another guest” within the Token. An unsolved claim does not match the cryptographic evidence already verified. [Composition of evidence](https://dev.risczero.com/api/1.2/zkvm/composition), [host v3.0.5](https://github.com/risc0/risc0/blob/v3.0.5/risc0/zkvm/src/host/client/env.rs), [guest v3.0.5](https://github.com/risc0/risc0/blob/v3.0.5/risc0/zkvm/src/guest/env/verify.rs).

In the LEZ code examined, the program host provides `ReceiveInput`; the private proving aggregates receivers of actors to external proof. This does not offer the Token program a generic API to consume an arbitrary policy proof. [Implementation of the programme](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/program/mod.rs#L103) program, [private provision](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/privacy_preserving_transaction/circuit/mod.rs#L292).

Required extension for this second path: evidence format, link between statement and ImageID, supply and resolution of assumptions, public/private verification rules, size/cost limits and proof compatibility. Low priority for small formulas; may interest when searching/calculating a solution is substantially more expensive than checking your proof.

## 6. Native scripts and consumable resources

### Script with results linked to the stage

Sui PTBs allow using results from previous commands. The LEZ adaptation would be a transaction format that explicitly organizes data dependencies. [PTBs](https://www.docs.sui.io/develop/transactions/ptbs/prog-txn-blocks).

```text
PROPOSAL of native format
r0 = call(policy, Calculate(input), authority = None)
assert(r0.payment + r0.burn <= authorized_budget)
call(token_source, Transfer(r0.payment), authority = Restricted(source))
call(token_source, Burn(r0.burn), authority = Restricted(source))
assert_all_required_credits_completed()
```

Changes: transaction entry, return ABI, scheduling, slot types/limits, link to actor and invocation, authority policy and proof journals. Private intermediate values require disclosure policy. A global return without origin would be insufficient; data are not spending rights.

The application interpreter can test the language before these changes. The native difference is to make results and rules of use part of the executor's contract, without storing the entire script in application state.

### Consumable resources and obligations

Move uses the *hot potato* pattern for values that cannot be discarded or stored freely. Radix differentiates transient resources into persistent custody buckets on vaults. [Hot Potato](https://move-book.com/programmability/hot-potato-pattern/), [buckets and vaults](https://docs.radixdlt.com/docs/buckets-and-vaults/).

```text
PROPOSAL of native effects
funds, obligation = borrow(lender, asset, amount)
result = protocol.execute(funds)
repay(lender, result, obligation)
finish_only_if_no_required_resource_or_obligation_remains()
```

The executor would need to register issuance, owner, transfer, division, consumption and scope of execution. The proof would have to preserve uniqueness and links with real effects. The issuer defines economic validity; the runtime does not know that any field called `amount` represents backing tokens.

An application claim can test the interface today, with explicit consumption record. The native difference is to prevent dropout or duplication per executor rule. A Rust type without `Clone` does not give this guarantee between messages. A netting session can use obligations of this type, but each participant/asset must pay off: adding everything and getting zero is not enough.

## 7. Compulsory transaction post-conditions

Today, the consumer can issue his/her own final check, as in the examples. An extension would allow the user to sign conditions that no descendant can omit and that runtime would always check after the effects of the application. Stacks provides reference for transaction-linked conditions. Their modes need explicit scope; SIP-040 adds specific treatment to the originator. This does not automatically equal to knowing all LEZ assets. [Post-conditions](https://docs.stacks.co/learn/transactions/post-conditions), [SIP-040 fixed](https://github.com/stacksgov/sips/blob/f9d629f01f282da92cd159e8d3661a19622f0b0a/sips/sip-040/sip-040-post-conds.md).

```rust
// PROPOSAL: new envelope, fields subject to user signature.
TransactionV2 {
    root: requested_operation,
    required_postconditions: vec![
        GrossSpendAtMost { owner, asset: a, amount: 100 },
        ReceiveAtLeast { recipient, asset: b, amount: 90 },
        NoDeferredRequiredCredits,
    ],
}
```

necessary changes:

- Include conditions in the authenticated content of the transaction and in the private proof.
- Create a limited final phase, without writes that invalidate conditions already tested.
- Define gross expenditure, net variation and receipt; refund does not make these equivalent concepts.
- Define how assets are interpreted: LEZ state is program-defined data. An authenticated, versioned adapter/predicate or a native effects interface is required. An arbitrary event emitted by a module is not reliable accounting.
- Handle deferred credits explicitly, rejecting them when receipt is mandatory. Bind private evidence without disclosing unnecessary balances.
- Define account/asset scope and behavior for unknown effects.

This reduces consumer dependence on remembering all final checks. It does not eliminate the context necessary for calculation and does not prevent disclosure of private data received by a module. Attenuation limits spending authority; confidentiality requires limiting the data provided and controlling its disclosure, including the results of an isolated evaluation. A module without expense authority can still copy your input data to a public message.

## 8. Recoverable faulty subtrees

CosmWasm offers submessages with explicit response and rollback policies of the failed subtransaction effects. The caller can treat a rejection when the chosen mode allows. It is reference to try one route and continue for another in the same external transaction. [Transactions](https://cosmwasm.github.io/core/architecture/transactions), [reply](https://cosmwasm.github.io/core/entrypoints/reply).

```rust
// PROPOSAL: The current LEZ does not provide this TryCall.
TryCall {
    target: route_a,
    request,
    on_proven_rejection: Resume::TryRouteB,
    budget: bounded_budget,
}
```

The examined LEZ executor propagates delivery errors; ABI does not offer recoverable error return to the parent actor. Send a ordinary message `Rejected` may represent cooperative refusal before effects, but does not automatically undo effects of descendants who have already executed. [Executor loop](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1045) executable.

A needs checkpoints extension for all relevant subtree effects: state, messages/outbox, events, admissions, context and validity restrictions. Resource consumption should not disappear with rollback. Fee rules become explicit. Rejection return must identify call, actor and accepted cause.

Private side:The prover cannot claim that one route failed just because it prefers another. The current architecture checks transition journals successfully executed; arbitrary guest failures do not automatically produce this type of proof. The first version could accept only an explicit, typed and proven execution rejection that ended correctly. Panic, cycle limit and other traps continue to abort until there is verifiable contract to treat them. [Program Output](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/program/mod.rs#L178) program, [private verification](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/privacy_preserving_circuit/src/private_backend.rs#L56).

This proposal meets fallback and optional operations. It is not necessary for the basic deposit whose contract is to fail in full when any mandatory effect fails. Misdefined Catch can hide faults that should invalidate the operation.

## How to compare without confusing simplification with contract change

```mermaid
flowchart TD
    A["Result depends on external state?"] -->|No| B["Direct typed commands"]
    A -->|Yes| C["Can the client propose a result?"]
    C -->|Yes, requoting is acceptable| D["Candidate plan + conditions in use"]
    C -->|No, recalculation is required| E["Authenticated reads + continuation"]
    D --> F["Checking authority and completion of each effect"]
    E --> F
    G["Does the team accept shared custody?"] -->|Yes| H["Compare ledger and netting"]
    I["Does it require generic addon?"] --> J["Limited calculation + typed plan"]
    J --> F
    H --> F
```

The redemption of two assets is the best case already available for the next experiment: forces a dependency on reserves and supply. Fixed payment remains useful to measure coordination, authority and rollback, but its known values favor direct distribution.

| Size | What to register or cause |
| --- | --- |
| Freshness | Donation to reserve and burning shares after quotation; change between verification and use |
| Authority | Credential broad present/absent; exchanged destination; module that emits own messages |
| Identity | Actor, program, deployment, asset or receipt of another operation |
| Repeat | Reuse of order, nonce, claim or handle; recreation after context removal |
| Conclusion | Callback absent; credit postponed; failure after burning and first payment |
| Custody | Reimbursement; unidentified donation; sub-account insolvency; previous transaction deposit |
| Privacy | Witness absent; comparison used as oracle; disclosure by module/solver |
| Cost | Serialized invocations, bytes, cycles and actual proof size/time |

Less phases in the consumer can mean more state in Token, interpreter or executable. There is no benchmark that demonstrates gain for new proposals. Previous tests in development mode also do not validate the cryptographic design of new private features.

## Next technical decision suggested

1. Compare strict plan and calculation during execution in the same redemption.Keep Separate reserves. Implement generic predicates in Token only where avoid real communication; measure rejection/re-quotation beyond cost.
2. Try small pure language for addon.Fix module, inputs and limits; exit only as typed plan. This tests the demand without executing External code with unrestricted Token identity or authority.
3.  Discuss native post-conditions along with immediate delivery and authority restricted. They are complementary guarantees of completion and scope, useful to several protocols. They do not justify removing economic checks from the consumer.
4. Evaluate scripts, native resources, and recoverable fault by necessity demonstrated. Private proof and the model of effects make these changes protocol projects, not just SDK helpers.
5. Keep common ledger/netting as an architecture alternative. Only compare as a replacement if the team accepts the differences in custody, liquidity, isolation and access to the private state.

This prioritization is the recommendation of the analysis, not the measurement result. The research step did not change the initial four branches. The next step created [six additional branches](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Implementations), preserving them. The paths, commits and evidence of initial implementations remain in [comparison.md](https://github.com/3esmit/lez-programs/wiki/Token-Callback-and-Continuations), [additional-examples.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples) and [validation.json](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes).

## Dependencies to start implementing

There was no technical impediment to prototyping conditional plan or limited interpreter on the current basis. They require implementation and validation, but do not depend on a previous change of LEZ. Both were prototyped in the later stage; the interpreter implemented stays in the consumer. The interpreter variant within the Token itself remains a proposal.

For the conditional plan, the recommended initial contract rejects outdated expectations, combines comparison and effect on each state owner and requires immediate credit. For the interpreter, the first vocabulary contains only limited calculation; effects pass through the Token validator.

New Token status messages or variants require updating guest, types, IDL, and affected readers. Guest changes can generate a new ImageID; deployment, configuration, and dependent addresses should be explicitly addressed.

Native resources, post-conditions and recoverable failure require additional ABI contracts, authority, metering and private proof. A prototype can start before closing all these details; claiming protocol support or secure integration depends on solving these issues and validating both execution paths.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
