# External models of composition and possible adaptations to LEZ

> **Version scope.** This survey compares other systems with LEZ `616256b9`. Use `v0.4.0-rc3` to assess current execution and authority guarantees. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) · [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)

Date:2026-11-13. Base:LEZ `616256b9c9efd2c28d4f7683b7b5d2348df7314e`; Token `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`.

Architectural research based on primary sources. The proposals of this report have not been implemented or measures. All code blocks are pseudocode. The adaptations to LEZ are inferences, different from the guarantees of the systems cited. See the [summary and recommendations](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research).

## Result

Three relevant alternatives are a script with referenceable results, consumable resources passed between programs and settlement by net balance. They are different abstractions from previous proposals for continuations, native consultations and authority attenuation.

| Idea | Experiment in the current runtime | Possible native extension |
| --- | --- | --- |
| Commands with result registers | Interpreter in a coordinator | Transaction format with typed results |
| Consumable resources and obligations | Claims with backing and consumption record | Linear handles administered by the executor |
| Net settlement | Common custody and internal accounting | Obligation sessions and closing |
| Privileges and Returns of CPI | Reference for message contracts | Complements previous proposals; does not constitute another model of custody |

## 1. Transaction Script with Result Registers

In Sui, a Programmable Transaction Block executes commands in order. Subsequent commands may use previous results by `Result` and `NestedResult`. There are type, move and borrow checks. Dependencies between results do not mean parallel execution. [Semantics of PTBs](https://www.docs.sui.io/develop/transactions/ptbs/prog-txn-blocks) PTBs.

The adaptation would allow describing composition without publishing a program for each sequence:

```text
PROPOSAL — it is not an existing API.
r0 = call(Policy, CalculateDistribution(input))
assert(r0.transfer + r0.burn <= authorized_budget)
call(SourceTokenActor, Transfer(to = recipient, amount = r0.transfer))
call(SourceTokenActor, Burn(amount = r0.burn))
r1 = authenticated_read(RequiredDestination)
assert(required_postcondition(r1))
finish()
```

Registers contain data produced by identified steps. They are not tokens, authorizations or payment vouchers.

Current Runtime: a coordinator interprets a small language, keeping instruction counter, registers and counterparty expected in the provisional state itself. Each authenticated response fills a register. This centralizes the state machine; it does not eliminate its continuations.

The base Token does not return results in this format. Adapters, queries and verification of completion of effects are required. Issue `Transfer` does not confirm credit: the implementation sends `IncreaseBalance` in an asynchronous manner. [Current Transfer](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/transfer.rs).

Native extension: an input format with typed commands and slots would change `RootCall` / `TransactionEntry`, scheduling, results ABI and journals. The executor would validate references to previous steps, types, origin and limits. Private results would need a link within the proof; the disclosure policy would have to define what crosses each frontier. [Current entries](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/circuit_io.rs#L127), [executor](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs).

Continuation frames organize internal control of a program. Scripts organize the composition requested by the client among several programs.

 Limit: an arbitrary policy can send its own messages. If the transaction includes the broad origin credentials, validating only the returned plan does not limit these other paths. The first interpreter must accept typed operations and reliable programs, or use previously isolated funds.

Experiment: Comparing the same payment using the current coordinator and interpreter. Measuring invocations and context bytes; interpreting also costs.

## 2. Resources passed by value and consumable obligations

In the *hot potato* pattern of Move, a value without copy, drop or store abilities needs to be consumed by the appropriate module. The obligation must be linked to the correct object. The guarantee is that it cannot remain open. [Hot Potato](https://move-book.com/programmability/hot-potato-pattern/).

In Radix, buckets transport resources during the transaction, vaults retain resources between transactions and the worktop arranges them between calls. [Buckets and vaults](https://docs.radixdlt.com/docs/buckets-and-vaults/), [worktop and manifestos](https://docs.radixdlt.com/docs/writing-manifests/).

```text
PROPOSAL — it is not an existing API.
budget = withdraw_resource(source, asset, 100)
payment, change = protocol.consume(budget)
deposit(recipient, payment)
deposit(source, change)
require_no_unconsumed_resources()
```

Another resource could represent an obligation, without representing the asset itself:

```text
PROPOSAL — it is not an existing API.
funds, obligation = lender.borrow(asset, amount)
result = execute_strategy(funds)
lender.repay(result, obligation)
require_no_open_obligations()
```

Current Runtime: a program can emit a claim with segregated backing and register owner, asset, quantity, operation and state of consumption. Whoever receives the claim requests its use to the issuer; it prevents reuse and executes movements by Token. Unlike a permit, the claim may represent funds already reserved or right to specific custody.

This does not transform bytes into linear resource. Serialize twice a `Receipt` Rust remains possible. Exclusivity comes from the issuer's registration, and the mandatory completion in the same transaction comes from the program's verification flow. Omit `Clone` does not provide these guarantees.

Native extension: the executor would manage transitory handles. Issuance, transfer, division and consumption would be authenticated effects. Abandoned mandatory resources would prevent completion. Copy bytes from a handle would not create another valid resource.

The protocol would need to define emitters, bond with backing or obligation, permitted operations, disposal, singleness, conservation and prohibition of use outside the original execution. Runtime cannot rely on `asset` and `amount` declared by any guest. It must recognize emitters or treat the resource as an opaque obligation whose economic validity belongs to the issuer.

In Radix, `Proof` means evidence of possession of a resource for authorization, not a zkVM proof. The resource is locked while this evidence exists. Proving possession does not mean delivering payment. [Proofs](https://docs.radixdlt.com/docs/using-proofs/).

Counterexamples: a receipt from the wrong reserve does not settle the original debt; two proofs of ownership are not two deposits. Validate operation, issuer, asset and origin. A claim requires its own rules of transfer, redemption and recovery.

Experiment:Claim with funds held in custody of the program and consumption record, using current Token, before proposing native resources.

## 3. Settlement session by net balance

Uniswap v4 accumulates deltas during `unlock` and requires resolution before closing. `CurrencyDelta` index values per participant and currency; `NonzeroDeltaCount` allows detecting open obligations. Adding all deltas and getting zero is not enough. [PoolManager](https://github.com/Uniswap/v4-core/blob/main/src/PoolManager.sol), [CurrencyDelta](https://github.com/Uniswap/v4-core/blob/main/src/libraries/CurrencyDelta.sol), [NonzeroDeltaCount](https://github.com/Uniswap/v4-core/blob/main/src/libraries/NonzeroDeltaCount.sol).

This composition is linked to PoolManager's common custody. [Flash accounting](https://developers.uniswap.org/docs/protocols/v4/concepts/flash-accounting).

| Gross obligations in the same asset | Net result per participant |
| --- | --- |
| A pays 100 to B | A pays 60 |
| B pays 70 to C | B gets 30 |
| C pays 40 to A | C gets 30 |

Current Runtime: a LEZ program can control common custody and maintain internal rights of participants. A session calculates debits/credits, executes external movements and verifies solvency and completion conditions. Session context can stay in the provisional state and be removed upon completion.

The upstream `flash_swap_initiator` example already demonstrates reading, loan, callback and later verification. It does not implement general netting. [Upstream example](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/test_methods/guest/src/bin/flash_swap_initiator.rs).

With a common ledger, movements between logical reserves can be local updates. With independent Token holdings, real balances continue to require reconciliation by Token. Also putting several pools in the state of a managing actor allows local calculation of them, but changes isolation, granularity, serialization and trust. Sharing only the vault does not eliminate messages between pools that remain separate actors.

Native extension: sessions of obligations registered by the executor could prevent completion before all are resolved. Economic validity continues with the issuer; the executor does not know if an asset discharges one debt in another. Private proof would have to link creation and resolution to real effects. A zero counter provided by the module is not enough evidence.

Conditions that need to be explicit:

- `d[A] = +100` and `d[B] = -100` add zero, but remain open.
- Netting can reduce required intermediate liquidity; set whether credit temporary is allowed.
- Transfer fees, events, hooks and intermediate conditions can economically differentiate the gross sequence and the net result.
- Netting obligations does not authorize spending from the holdings involved.
- Published credit for further processing is not completed settlement.
- an obligation may be resolved by persistent claim if the contract admits; resolution does not necessarily mean immediate external transfer.

The transitional state of EIP-1153 lasts until the end of the transaction and follows frame reversal. These rules do not arise just by using a `Pending` map in LEZ. [IPE-1153](https://eips.ethereum.org/EIPS/eip-1153).

Experiment: Manager with common custody, presented as an alternative custody, compared to separate reserves and the same economic conditions.

## 4. Useful references from Solana

CPI allows passing reduced account privileges and prevents expansion beyond what is allowed, with rules specific to PDAs. [Privileges of ICC](https://solana.com/docs/core/cpi/cpi-execution).

In the examined LEZ, `is_authorized` combines credentials and grants. Remove grants in the promotion of a message does not eliminate transaction credentials. Therefore, copying the expression “CPI without signer” does not reproduce your guarantee. [LEZ authorisation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321).

**Stable 0.4.0 and 0.4.1.** A promoted LEZ message starts without grants. For a synchronous child, the caller selects the held actor grants it will pass and can supply applicable PDA seeds. This changes the permission comparison above. [Stable executor](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528)

Solana also uses a shared return buffer. An internal call can overwrite it; the API identifies the program that wrote the data. The caller needs to verify origin without assuming that the return came from the direct recipient. [Return date](https://solana.com/docs/core/cpi/cpi-cost-model#return-data).

For LEZ, this favors results linked to the stage/call, to the full actor, to the deployment and to the schema. A global `last_return_data` would be insufficient. The synchronization of CPI accounts also does not correspond to recalling a guest LEZ with its state: variables from the previous Rust stack do not survive. [ABI of actors](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371).

## Criteria for testing

Test double-claim, wrong reserve, overwritten result, delayed credit, final failure and misuse of origin credentials. Measuring invocations, state/context bytes and proof cost. External analyses do not demonstrate performance in LEZ. Routes and claims at the level of application allow you to evaluate utility before making guarantees part of the protocol.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
