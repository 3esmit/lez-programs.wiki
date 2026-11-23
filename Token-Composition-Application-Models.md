# Additional alternatives at application level, Token and SDK

> **Version scope.** The design examples use LEZ `616256b9` and its Token interface. The research records which features were tested on `v0.4.0-rc3`. [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

Search for primary sources, consulted on November 13, 2026. Compatibility base: LEZ `616256b9c9efd2c28d4f7683b7b5d2348df7314e` and Token in `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`. The adaptations proposed below are architectural inferences, not implementations tested. Existing examples continue to be described in [additional-examples.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples).

## Result

There are alternatives besides choosing who coordinates callbacks. It is possible to change who calculates, where the economic balances are, how the authorization is presented and how an operation is identified. This may reduce continuations, but each alternative transfers some obligation to another component.

| Alternative | Minimum change | Difference from existing examples |
| --- | --- | --- |
| Candidate plan and validation of invariants | Consumer/SDK | Client chooses result; program checks its admissibility |
| Compare and execute on the actor himself | Token | Condition and local effect on the same invocation without returning all balance |
| Intents with settlement by third parties | Consumer, Wallet-PDA or Token | Authorizes limited result, leaving execution to solve |
| Multi-asset internal Ledger | New consumer or Token with another state model | Internal movements saw local accounting; Token used on the edges |
| Receipt/consumable request and claim | Consumer; Optional Token | A persistent claim identifies the deposit and future execution |
| Actor per operation | Consumer/SDK | Context leaves the central actor and stays at exclusive address |
| Limited pure interpreter | Consumer or Token | Module is data interpreted within the guest, without call to another actor |

None of them requires, by definition, a change in LEZ consensus. This does not mean that all of them work without changes in the Token program, nor that they preserve custody, atomicity or privacy of the previous design.

The current Token issues asynchronous credits. A promise of atomic settlement below requires confirming the mandatory credits within the same execution; an absent private recipient may require rejection or other flow. Durable publishing does not equal the completed receipt. [Current Transfer](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/transfer.rs).

## 1. Candidate plan, local verification and acceptance condition

The Uniswap v2 core does not choose the quote formula for the user: it receives proposed outputs and checks the invariant after the exchange. The code also blocks reentrancy and reads balances after transfers/callback. The useful idea is to separate find a solution from check a solution. [Price documentation](https://developers.uniswap.org/docs/protocols/v2/concepts/pricing), [UniswapV2Pair.swap](https://github.com/Uniswap/v2-core/blob/master/contracts/UniswapV2Pair.sol).

Adaptation to LEZ: the client proposes quantities, destinations, validity and limits. The consumer obtains authenticated states, checks conservation, formula and limits, and accepts or rejects the entire plan. A solver can search many routes off-chain while the guest runs a small checker.

```rust
// Application API PROPOSAL; it does not exist on the examined basis.
struct Candidate {
    operation_id: Hash,
    input_amount: u128,
    output_amount: u128,
    min_output: u128,
    recipient: AccountId,
    expires_before: u64,
}
// The facts come from authenticated answers, not from the client's arbitrary fields.
verify_candidate(&candidate, &authenticated_current_state)?;
execute_typed_effects(candidate)?;
verify_required_postconditions()?;
```

This reduces calculation or search within the program;  does not automatically eliminate reads nor `Pending` . The base provides `ReadState` / `StateReply`, not a general read set of other actors. States and quotes proposed by the client are candidates, never actual proofs. [ReadState](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/read_state.rs), [Handler's contract](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371).

Optional extension in Token:`CompareAndTransfer` can compare definition, balance, or expected revision of the holding itself and produce the transfer in the same invocation. `AssertSupply` could check the definition itself. These are new Token messages; runtime remains the same. Revisions require status and increment in all relevant writes. Balance equality does not detect a change that then returned to the same value.

Conditions in different actors continue to be verified at different times. The protocol needs controlled and post-conditions; this does not create a global snapshot or a blockage. External code between verification and use can invalidate the decision. For private data, a local comparison may disclose only acceptance/rejection, but repeated queries also reveal information. Accounts and witnesses should still participate as required by LEZ.

When to use: Routing, redemptions and allocation whose verification costs less than the search. Test state changed after quotation, exchanged recipient, valid plan for another operation, replay and delayed credit.

## 2. Intents and settlement authorized by result

CoW separates the signed intention from the solver solution. The settlement confers signature, quantity and limit price; approvals are granted to the protocol contracts, not directly to the solvers. [Solvers](https://docs.cow.fi/cow-protocol/concepts/introduction/solvers).

Adjustment: Sign or register an order with input asset, maximum expense, minimum output, recipient, deadline, nonce, deployment and network domain. A third party presents a solution. The settlement checks the order, consumes the filled amount and confirms mandatory effects on the same settlement transaction. Previous registration or deposit has its own commit border.

With token unchanged, a signature placed in the payload  does not make `is_authorized` true. The expense needs to come from program-controlled custody, such as wallet-PDA/scrow, or use a Token extension that recognizes this type of authorization. The current authorization combines transaction credentials and PDA grants. [Executor::authorize](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321).

EIP-712 provides structure and domain separation, but explicitly does not provide replay protection. ERC-2612 adds nonce and deadline to approve permission. ERC-1271 allows contract validation, including state dependent; in LEZ this would be an authenticated conversation with its its own rules, without assuming `STATICCALL`. [IPE-712](https://eips.ethereum.org/EIPS/eip-712), [ERC-2612](https://eips.ethereum.org/EIPS/eip-2612), [ERC-1271](https://eips.ethereum.org/EIPS/eip-1271).

Do not copy the Ethereum signature as if it were native LEZ signature. The code examined uses Schnorr/k256 with prehash check; an intent checker must set its schema and validate the link between key and owner. [LEZ signature](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/signature/mod.rs).

An alternative without new cryptographic scheme is to preregister the order under native authorization; CoW also distinguishes orders `PreSign`. [Signature Schemes](https://docs.cow.fi/cow-protocol/reference/core/signing-schemes). This record proves consent; does not maintain the native credentials available in future transactions. Settlement still depends on the custody of the program, permission recognized by Token or valid authorization in the execution of the expenditure.

When to use: delegated execution, batch and route optimization. This expands the already explored authorization model; does not replace settlement. Disclosure of intention to solve can expose private assets and limits. Cancellation, partial execution, deployment upgrade and relayer that never sends the order need explicit contract. There is no automatic guarantee of better price or availability.

## 3. Internal Ledger with aggregate custody

Balancer separates custody/accounting from pool rules. Internal balances and deltas make it possible to compose operations without an ERC-20 transfer at each step; the separation between balances of each pool remains mandatory. [Vault Architecture](https://docs-v2.balancer.fi/concepts/vault/), [internal balances](https://docs-v2.balancer.fi/reference/contracts/internal-user-balances.html).

Adjustment: a manager actor maintains credits per user, protocol, and asset. The actual tokens are in program-controlled custody holdings, one per asset according to the current Token. After an authenticated deposit, several internal operations change only the ledger. Withdrawals and contributions cross the Token border. A generic kernel checks authorization, asset conservation, and isolation of each subaccount; economic rules may be limited libraries or modules.

```rust
// PROPOSAL of status of application; it is not existing TokenState.
struct VaultLedger {
    credits: Map<(User, Protocol, Asset), Amount>,
    operation_nonces: Map<User, Nonce>,
}
// A flow A -> B -> C changes internal credits; settles only entries/outputs.
```

The benefit comes from placing the necessary data under a single state owner, not releasing access to other states. A new variant of multi-asset Token would also be possible, but it would change its model and its readers.

When to use: frequent operations within the same custody domain. It is not equivalent to keeping the assets directly in the user's wallet. The vault becomes a common point of trust, serialization and cost of status; accounting balance cannot be created before checking funding. Unidentified donations cannot be attributed to the last requester. In private mode, sharing a large state also shares witness obligations; it does not result in individual privacy automatically. No cost gain was measured in LEZ.

## 4. Consumable receipts and request/claim separation

ERC-4626 models shares as asset right. ERC-7540 introduces `Pending → Claimable → Claimed` requests, with request/controller identity and separate redemption. The standard also leaves cancellation out of the basic contract. [ERC-4626](https://eips.ethereum.org/EIPS/eip-4626), [ERC-7540](https://eips.ethereum.org/EIPS/eip-7540).

Adjustment: a verified deposit creates a receipt linked to owner, asset, quantity, operation and status. The protocol consumes this right to execute an action or release assets. An exclusive deposit actor can fix the beneficiary before funding; any subsequent contribution belongs to the right already defined, does not prove who sent it.

It is not enough for the client to present global balance transfer or growth event: `ReceiveInput` does not include authenticated proof of event history. The receipt must be state produced by authenticated execution or evidence verified by an explicit protocol. Consumption, execution, and status update must be atomic within the transaction in which they occur.

When to use: Private participants absent, epoch-based settlement or resources that are only available later. It is evolution of the prefunded vault, with identified right, no solution for atomicity between transactions. It is necessary to define expiration, recovery, double claim, conversion rate and exit when no operator meets the request. Publishing receipts can link depositor and destination; a private receipt requires its own design of disclosure and consumption.

NEAR offers a useful counterexample to the promise of full rollback: `ft_transfer_call` calls the receiver and then resolves the return. The implementation limits the refund to the still available balance of the receiver. This is compensation in an asynchronous flow, does not arbitrarily undo all previous effects. [NEP-141](https://github.com/near/NEPs/blob/master/neps/nep-0141.md), [SDK resolve](https://github.com/near/near-sdk-rs/blob/master/near-contract-standards/src/fungible_token/core_impl.rs).

## 5. An actor for each operation

Inference from the address and state ownership of LEZ:Derive a PDA by `(protocolo, proprietário, nonce)` and store in it the continuation, expected counterparties and limits. The main actor maintains global configuration and invariants. This is application/SDK organization without new runtime. [Actor and AccountId](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/account.rs).

Answers go to the address of the operation; the handler checks phase and complete sender. This avoids confusing responses from different operations and reduces the context mixed in the central actor. It does not eliminate `Pending`, does not make execution parallel and does not authorize modifying global reserves without going through their owner.

When to use: Independent or pending operations for a long period. Requires correct admission and startup, unique identifiers, quotas, closing and protection against recreation/replay. Removing context cannot erase the only evidence of consumption. Private PDAs require witnesses and preservation of aliases; public addresses derived from predictable data may reveal a relationship between operations.

## 6. Generic module as interpreted limited program

Proposal implementable in the program:compile a deterministic interpreter in Token or a consumer.The module is a limited list of calculation operations, not another guest executed with Token's identity.

```rust
// PROPOSAL: Application language, not existing LEZ API.
enum Op {
    Input { index: u16 },
    Constant(u128),
    CheckedAdd,
    CheckedMulDiv,
    Minimum,
    RequireLessOrEqual,
}
// No I/O, external calls, internal messages or arbitrary access to the state.
let values = evaluate_bounded(module_bytes, explicit_inputs, max_steps)?;
let plan = validate_typed_plan(values, owner_limits, allowed_recipients)?;
```

The interpreter limits bytes, operations, stack, memory and arithmetic. Without free loops, the limit of steps is verifiable by the guest himself. The owner fixes hash/version of the module and the allowed data; the kernel validates the effects before running them. This is a concrete form of generic addon without compiling rule of each protocol in Token. The ability to compute on the input itself is already part of the handler; it does not require a new syscall. [Invocation input](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371).

External data continues to require authentication. Running within Token does not give access to all your other accounts. Do not allow arbitrary bytes of `Internal`, host or `dlopen` functions of existing guests. This interpreter would be new trust code and would need testing, auditing and measurement in zkVM. Private entries and public outputs need disclosure policy.

## Suggested priority

First try  candidate plans with validation and local predicates in Token: maintain custody and reveal which reads can be avoided. For the requested addon, evaluate a pure small interpreter before creating arbitrary execution of modules in runtime. Consider ledger internal only if the team accepts the change of custody and state. Receipts and actors per operation help durable flows; they are not substitutes for the atomicity of a transaction.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
