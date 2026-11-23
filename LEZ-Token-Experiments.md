# Token experiments

A transfer tells the Token Program how much to move. The application still needs to decide who can spend, how much each party receives, and when the operation is complete. Two experiments isolate these decisions. The payment fixes all amounts in advance. The redemption calculates both payouts from other actors’ state.

## What the tests establish

These fixtures use the external fungible Token guest. They do not exercise LEZ’s built-in native balance actor or its wrapped bridge token. All four experimental branches pin LEZ `616256b9`. The amounts and branch totals below come from runs on that revision. [Fixture lockfile](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/Cargo.lock#L425-L429) · [Native balance handler](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/native_token.rs#L8-L16)

For rc3 (`bafd07be`), the external program revision `cad71fc6` uses the same base Token handlers and wire types. Its guest manifest pins `v0.4.0-rc3`. In rc3, a handler sees its own state and the presented sender. The executor stages effects and processes synchronous children before asynchronous children from the same response. These contracts explain the expected flow. The branch experiments require separate guest runs on rc3. [Token guest manifest](https://github.com/logos-blockchain/lez-programs/blob/cad71fc67d75ec9f6a07fc908f687678de7f7ed6/programs/token/methods/guest/Cargo.toml) · [rc3 handler fields](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L406) · [Executor order](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1334-L1402)

One release change matters when reading balances. In rc3, private execution can process claims before the root and queue a native fee transfer after it. The amounts below track the asset in the external Token Program. A native fee debit belongs to a separate actor. [rc3 entry and fee order](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1066-L1146)

## Pay 60 tokens and burn 10

The payer starts with 1,000 tokens and sets a budget of 100. The beneficiary starts with zero. Three routes reach the same balances through different transfers.

| Route | Source of funds | What happens to the remaining 30? |
| --- | --- | --- |
| Direct distribution | The processor requests a payment of 60 and a burn of 10 from the payer. | The 30 stays with the payer. A starting balance of 70 is sufficient. |
| Processor vault | The payer funds the vault with 100. The processor pays 60 and burns 10 from the vault. | The vault returns 30 to the payer. |
| Token batch | Token debits 100 from one holding. It burns 10 and sends credits of 60 and 30. | The payer receives a credit of 30. The source needs the full 100 before the debit. |

With immediate credits, all three routes end with 930 for the payer, 60 for the beneficiary, and 990 tokens in circulation. The processor-vault route leaves its vault empty. In the workflow test, a required final step rejects the operation after the transfers. The transaction restores all four starting values. [Direct distribution tests](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/token_composition.rs) · [Workflow tests](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/token_workflow.rs) · [Batch implementation](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/src/batch.rs)

## Redeem 100 shares for two assets

In the base case, the user requests a burn of 100 shares and sets minimum payouts of 100 A and 200 B. For each asset, the application multiplies its current vault balance by 100 and divides by the outstanding share supply. It rounds each result down.

| Independent starting state | Vault A | Vault B | Share supply | Payout A | Payout B |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original fixture | 1,000 | 2,000 | 1,000 | 100 | 200 |
| After a separate deposit of 500 A | 1,500 | 2,000 | 1,000 | 150 | 200 |
| After a separate burn of 100 shares | 1,000 | 2,000 | 900 | 111 | 222 |

In the first row, the burn leaves 900 shares. The vaults retain 900 A and 1,800 B. If the user raises the minimum A payout to 101, the request fails. The AMM uses a different input for pricing. It uses recorded reserves, so a vault donation changes the AMM reserve only when the pool adopts it. [Redemption tests](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/token_redemption.rs) · [AMM case study](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study)

## Who checks the inputs?

| Approach | When to use it | What the example checks |
| --- | --- | --- |
| Actor workflow | The application needs values that other actors own. | The processor saves the next step and the expected sender. It checks each reply before it calculates amounts or settles. |
| Shared coordinator | Several operations repeat the same read and settlement steps. | Payment and redemption share one helper. The application still stores the current step and supplies each operation’s rules. |
| Client plan | The user wants to approve exact inputs and outputs. | The application reads current state, repeats the calculation, and rejects a stale plan. A new plan can use the new balances. |
| Conditional Token commands | Token can check a condition at the actor that applies the effect. | The application checks the proposed formula. Each Token actor checks its own balance or supply. A late mismatch rolls back earlier effects in that transaction. |
| Bounded calculation policy | An application needs configurable arithmetic. | A small interpreter can calculate from explicit inputs. It cannot read other actors or send messages. The application checks the outputs before settlement. |
| External calculation policy | A separate program supplies a fee or payout rule. | The processor checks the policy’s account and program, the spending caps, and the minimum refund. A proposed payment of 61 exceeds the cap of 60. |

Consider the separate deposit of 500 A. The live workflow recalculates the payout as 150 A. A client plan for 100 A fails if it still expects 1,000 A in the vault. The conditional route can detect the mismatch during settlement. Its failure restores the share burn in that transaction. The earlier deposit stays in the vault. [Client plan tests](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/candidate_plans_redemption.rs) · [Conditional command tests](https://github.com/3esmit/lez-programs/blob/c12fcc2db45f76e180fc2710dc7262f34489cb02/programs/integration_tests/tests/conditional_commands_redemption.rs)

The bounded payment policy can propose a different split of 20, 10, and 70. The external policy is an actor with its own state. In that example, the processor calls it without a vault grant. The settlement transaction omits the payer’s credential. These choices limit which Token holdings the policy can spend from. [Interpreter tests](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/bounded_policy_payment.rs) · [External policy and processor](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/composition/src/processor.rs) · [Shared coordinator](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/script_coordinator/src/coordinator.rs)

## Who holds the funds when the operation stops?

| Approach | What the holder can observe |
| --- | --- |
| Atomic callback | The destination Token holding receives 100 and calls the processor. After the callback finishes, that holding acknowledges the transfer to the source. The source rejects completion if LEZ defers the credit. A required late failure reverses the payment. |
| Prefunded vault | Transaction 1 moves 100 to the vault. If distribution in transaction 2 fails, the payer still holds 900 and the vault holds 100. The processor owner can return funds to the configured payer. |
| Receipt for one order | The payer funds an order with fixed terms. Later, any participant can request execution. The owner can cancel. At expiry, anyone can request the refund. The application consumes the receipt once. |
| Internal ledger | After a burn of 10, the vault holds 90. Its ledger records a claim of 60 for the beneficiary and 30 for the payer. Each owner can withdraw their claim once. Until withdrawal, the beneficiary’s Token holding stays at zero. |
| Limited spending permission | The owner names the spender actor, beneficiary, spending cap, burn cap, and expiry. Later spends can omit the owner’s credential. Token checks the operation number and the remaining allowance. |

These choices change what counts as completion. For a closed payment network, an internal claim may fulfill the payment. For settlement into a user’s Token holding, that user must receive the credit. In a redemption with outstanding claims, the ledger subtracts those claims before it calculates available reserves. [Callback implementation](https://github.com/3esmit/lez-programs/blob/71357ea38b0e43298496c96a3a2ad2f0bac1c02a/programs/token/src/atomic_transfer.rs) · [Order receipts](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/operation_receipts/src/receipts.rs) · [Ledger withdrawals](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/internal_ledger/src/ledger.rs)

An allowance limits the delegated Token command. In the test, the first spend pays 60 and burns 10 from a cap of 100. The next spend pays 20. A request for 11 then exceeds the remaining 10. Including the owner’s credential would also authorize ordinary Token commands under that account. [Permission tests](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/integration_tests/tests/token_permissions.rs)

## Reproduce a comparison

Each historical branch uses LEZ `616256b9`. The base contains eight example folders. Each extension starts from that base and adds its own Token capability. The historical test totals include shared tests on each branch.

| Published branch | Capability | Recorded tests passed |
| --- | --- | ---: |
| [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples) | Historical base Token Program | 325 |
| [examples/token-atomic-callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback/programs/token/examples) | Transfer with a required callback and acknowledgment | 335 |
| [examples/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands/programs/token/examples) | Token commands with exact state conditions | 349 |
| [examples/token-batch-permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions/programs/token/examples) | Batch payments and limited spending permissions | 339 |

On the base branch, run the two fixtures from the repository root.

```sh
RISC0_DEV_MODE=1 cargo test -p integration_tests --test token_workflow --test token_redemption
```

The tests use public actors and real guests in development mode. They establish application behavior for these fixtures. Production proof cost, fees, and execution time require separate measurements. [Branch revisions and validation](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches) · [All worked traces and test targets](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples)

A separate run used the external program checkout `c8c7b34b`, which pins rc3. All 63 Token library tests passed. All 21 tests in the base Token integration target passed in development mode. They include a successful transfer and rejection when the recipient holds the wrong asset. These rc3 results cover the base program only. [rc3 dependency lock](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/Cargo.lock#L750-L755) · [Token integration tests](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/token.rs#L251-L346)

```sh
cargo +1.94.0 test --locked -p token_program --lib
RISC0_DEV_MODE=1 cargo +1.94.0 test --locked -p integration_tests --test token
```

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
