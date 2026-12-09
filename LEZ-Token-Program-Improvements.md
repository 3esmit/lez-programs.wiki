# How should Token serve other actors?

The fungible Token Program in `lez-programs` owns two kinds of facts. A holding records the asset and its balance. A definition records the supply and mint authority. An application can ask Token for those facts or request a change. Token can serve a pool, a payment processor, or a vault through the same interface. Each application keeps its pricing and settlement rules.

## Which Token contract does rc3 run?

| Program | Scope at LEZ `v0.4.0-rc3` |
| --- | --- |
| Native balance actor in LEZ | Handles `Transfer`, `Credit`, and `ReadState`. A transfer requires authority on the source. A credit requires a message from the native program. The state contains only the native balance. [Native handler](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/native_token.rs#L8-L98) |
| Wrapped token in LEZ | Handles tokens minted through the cross-zone bridge. Its config identifies the permitted minter and source policies. [Wrapped-token messages](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/programs/wrapped_token/core/src/lib.rs#L30-L100) |
| Fungible Token guest in `lez-programs` | Manages asset definitions, holdings, minting, burning, and transfers. The external program revision `cad71fc6` pins rc3. The recommendations below target this guest. [Guest dependency](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/methods/guest/Cargo.toml) · [Public messages](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/core/src/lib.rs#L58-L104) |

The native handler has identical source at `616256b9` and rc3 (`bafd07be`). The external fungible Token’s core types and handler sources also match the historical experiment base. The four experiment branches pin the earlier runtime. Their test results apply to those revisions. [Historical lockfile](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/Cargo.lock#L425-L429) · [rc3 program dependencies](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/Cargo.toml#L50-L54)

## Start with the rc3 application contract

In the external fungible Token, `Transfer` checks authority on the source holding. It stages a debit and sends an asynchronous credit. The destination checks that it holds the same asset before it adds the amount. An ordinary transfer can defer an eligible private credit. Some applications require evidence that the destination received the credit in this transaction. [Transfer implementation](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/src/transfer.rs)

A `Burn` debits an authorized holding. A separate internal message tells its definition to reduce the supply. Token uses the sender program to select its internal command handler. Other programs call the public interface. They can send `ReadState` to a Token actor. The actor returns its state bytes to the caller, which must check the sender account and program. A directly authored root request has no sender actor to receive that reply. [Token dispatch](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/src/lib.rs) · [State reply and tests](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/src/read_state.rs)

LEZ stages the Token actor’s state before it processes child messages. It processes synchronous children first. A promoted asynchronous credit keeps applicable transaction credentials and drops inherited grants. The executor uses the same ordering in both revisions. Token’s callback acknowledgment and exact-state commands belong to separate guest prototypes. Port each prototype before claiming rc3 integration coverage. [rc3 ordering and promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1334-L1402) · [rc3 handler inputs](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L406)

**Stable 0.4.0 and 0.4.1.** A Token debit requested by another actor can use an explicit grant over the source holding. The promoted credit carries no grant to spend from the destination. The receiving handler still checks the credit's sender and token definition. The 0.4.1 testnet swap exercised this distinction with a public pool and two private holdings. [Grant attachment and promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528) · [Recorded deliveries and fees](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow)

## Match the interface to the caller’s requirement

| Caller requirement | Suggested Token interface | Evidence |
| --- | --- | --- |
| Obtain one fact for a calculation | Add a versioned reply for that fact. | Design proposal. The baseline already supports a full state reply. |
| Execute an exact quote | Compare and apply each effect at its owning Token actor. | Conditional commands prototype and [AMM PR #15](https://github.com/3esmit/lez-programs/pull/15). |
| Run a receiver after a credit, within one transaction | Add an explicit transfer with a callback and acknowledgment. | Atomic callback prototype and [AMM PR #13](https://github.com/3esmit/lez-programs/pull/13). |
| Send several independent payments from one holding | Accept a bounded batch of typed payments and an optional burn. | [Batch prototype](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/src/batch.rs). |
| Let another actor spend a limited amount later | Record a revocable permission on the holding. | [Delegated spending prototype](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/src/permission.rs). |

### Return only the fields a caller needs

For example, a pool that mints shares needs current supply after an external burn. A proposed `ReadSupplyV1` request could return just `SupplyV1 { total_supply }`. The pool already knows which definition it asked. It must check the full sender and its pending phase before using the number. A holding query could return a definition ID and balance. Specify the response for an empty actor or an actor of the wrong kind.

Keep `ReadState` for existing clients. A smaller reply reduces the fields a caller receives and its dependence on Token’s storage layout. It still requires a message and an authenticated reply. It cannot make a public holding confidential. For private holdings, define an explicit disclosure rule before exposing any new read. [Existing Token types](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/core/src/lib.rs) · [AMM supply read](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/reads.rs#L124-L134)

### Check expected values where the state changes

In the prototype, `TransferChecked` checks the asset, source balance, and spend authority before it debits the source. It requires the destination to acknowledge the credit. `BurnChecked` checks the holding. The definition checks the expected supply before it applies the decrease. A stale value rejects the operation and rolls back its application effects. [Conditional Token commands](https://github.com/3esmit/lez-programs/blob/c12fcc2db45f76e180fc2710dc7262f34489cb02/programs/token/src/conditional.rs)

For example, a client quotes a redemption with 1,000 A in the vault. A separate deposit adds 500 A. The old request fails. The earlier deposit remains. The caller can approve a new quote. The application checks the payout formula, and each Token actor checks its own state when it acts. Equal values cannot reveal an intervening change that restored the original balance. [Redemption test](https://github.com/3esmit/lez-programs/blob/c12fcc2db45f76e180fc2710dc7262f34489cb02/programs/integration_tests/tests/conditional_commands_redemption.rs)

### Require acknowledgment after the receiver finishes

Use `TransferAndCallAtomic` when successful receipt must trigger application work. The source stages its debit. Its first synchronous self-call dispatches the asynchronous credit. On immediate delivery, the destination credits its holding and sends the receipt to the external receiver. After that receiver’s calls return successfully, the destination acknowledges the source. A later self-call at the source requires that acknowledgment from the expected destination. If the credit needs later delivery, the transfer fails. [Token implementation](https://github.com/3esmit/lez-programs/blob/71357ea38b0e43298496c96a3a2ad2f0bac1c02a/programs/token/src/atomic_transfer.rs)

The receiver must check the Token deployment, sending holding, and receipt fields it relies on. It still needs other actors’ state to price a swap. The callback cannot limit the scope of account credentials already present in the transaction. [AMM receipt checks](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/amm/src/deposit.rs#L25-L63) · [Callback tests](https://github.com/3esmit/lez-programs/blob/71357ea38b0e43298496c96a3a2ad2f0bac1c02a/programs/integration_tests/tests/token_callback.rs)

### Keep batch payments and spending limits explicit

The batch prototype accepts up to 16 payments from one source. It checks the total debit, reduces supply for the burn, and sends each credit with ordinary asynchronous delivery. Choose it for independent payments with known amounts. It lacks the callback route’s mandatory credit acknowledgment. [Batch implementation](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/src/batch.rs)

The permission prototype binds the spender’s account and program, destination, total budget, burn limit, and expiry. The owner can replace or revoke the permission. Token checks the approval generation and the next operation number on each spend. For example, paying 60 and burning 10 leaves 30 from an allowance of 100. In the tested flow, the spender uses its permission without the owner’s credential. An included owner credential can still authorize ordinary Token transfers. [Permission implementation](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/src/permission.rs) · [Permission tests](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/integration_tests/tests/token_permissions.rs)

## Choose the first change

1. Start with narrower replies when callers only need selected facts. Keep the current read-and-recalculate workflow as a comparison.
2. For users who approve exact amounts, compare checked commands against a client plan with ordinary authenticated reads. Measure successful runs and retries after stale quotes.
3. Introduce the callback when a consumer needs an immediate deposit receipt and its failure must undo the transfer.
4. Evaluate batches and spending permissions separately for fixed payouts and delegated payments. They grant different capabilities, even though the prototypes share a branch.

A client can propose a plan that uses ordinary Token reads. The earlier consumer prototype also evaluates bounded arithmetic. An interpreter **inside Token** remains a separate proposal. It would need explicit inputs, bounded work, and a Token check for every proposed effect. The experiments establish no cost advantage for moving it into Token. [Implemented experiments](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [Research on a limited interpreter](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research)

Keep existing Borsh tags and layouts for public commands, stored state, and pending mailbox messages. Add new variants explicitly. Test old bytes on the new guest and new replies against the intended clients. Rebuild and deploy the guest with the rc3 loader. Its header and segment records now carry distinct tags. [rc3 deployment records](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L515-L572) The extension branches are independent. Combining them needs a single allocation of enum tags and new compatibility tests. For each proposed release, test rejection and rollback with real guests. Measure actor deliveries, cycles, transaction bytes, and fees on the same workload. Treat private proof cost as a separate measurement. [Baseline wire types](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/core/src/lib.rs)

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research) · [Token experiments](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [Public AMM case study](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study) · [Runtime improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements)
