# Token composition in numbers

> **Version scope.** The worked amounts come from Token and AMM fixtures on LEZ `616256b9`. For the `v0.4.0-rc3` program runs, see the case studies. [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [AMM case study on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study)

Follow the same payment and redemption through the implemented prototypes. Each diagram shows who acts, what changes, and where the transaction ends. Names such as **Payer** and **Processor** stand for the test actors.

- **Payment.** The payer starts with 1,000 tokens. The operation uses a budget of 100. It pays 60, burns 10, and leaves or returns 30 to the payer. After settlement, the payer holds 930, the beneficiary holds 60, and the total supply is 990.
- **Redemption.** Vaults start with 1,000 A and 2,000 B. The share supply is 1,000. The user burns 100 shares and receives 100 A and 200 B. The app checks user limits of 100 A and 200 B.

Each example starts from its own test fixture. Amounts describe application state. Fees and transaction counters follow the runtime rules. The fixtures use public actors and guests in development mode. The redemption example illustrates an AMM operation with live vault balances. PR 488 uses recorded reserves and locks a minimum number of shares. See the [implementation notes](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Implementations) and the [AMM port](https://github.com/logos-blockchain/lez-programs/pull/488).

The AMM PRs apply these patterns to the pool API. See the [AMM implementations](#amm-implementations-in-the-fork) and the [comparison table](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison).

## 1. Actor workflow

**Implementation code** · [Actor workflow](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/actor_workflow/src/receiver.rs)

The AMM uses this continuation model in [baseline PR #11](https://github.com/3esmit/lez-programs/pull/11).

The payer authorizes 100 tokens. The processor saves the request and checks the sender of each state reply. It then distributes the tokens and checks the final state. The current Token Program supports this flow.

```mermaid
sequenceDiagram
    participant U as Payer
    participant P as Processor
    participant T as Token actors
    U->>P: Request payment of 60 and burn of 10 from 100
    Note over P: Pending saves the request
    P->>T: Read payer, vault, and beneficiary holdings
    T->>P: Payer 1000, beneficiary 0, vault 0
    Note over P: Check each reply sender and prepare settlement
    P->>T: Move 100 from payer to vault
    P->>T: Pay 60, burn 10, return 30 from vault
    P->>T: Read final state
    T->>P: Payer 930, beneficiary 60, vault 0
    Note over P: Complete and return to Ready
```

The test also checks that the burn leaves a total supply of 990.

**Failure.** The test rejects at completion after the token effects. The payer keeps 1,000, the beneficiary and vault stay at zero, and supply stays at 1,000. This shows what a mandatory failure can undo in one transaction.

## 2. Direct distribution

**Implementation code** · [Direct distribution](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/composition/src/processor.rs#L264)

The processor sends a payment and a burn from the payer’s holding. The remaining 30 of the budget stays with the payer. The transaction needs a balance of 70, because no action sends 100 to the vault.

```mermaid
flowchart LR
    P["Payer holds 1000"]
    C["Processor sends two commands"]
    B["Beneficiary receives 60"]
    X["Token burns 10"]
    E["Payer keeps 930"]
    P --> C
    C --> B
    C --> X
    B --> E
    X --> E
```

**Boundary case.** The payer can start with exactly 70. A test pays 60 and burns 10. The payer and vault end at zero. Use this approach for a fixed payout with known amounts.

## 3. Prefunded vault

**Implementation code** · [Prefunded distribution](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/composition/src/processor.rs#L264)

The payer sends 100 to the processor vault in **transaction 1**. The processor uses its own vault authority in **transaction 2**. It pays 60, burns 10, and returns 30 without the payer’s credential.

```mermaid
flowchart TD
    F["TX 1 commits: payer 900, vault 100"]
    Q{"TX 2: does distribution succeed?"}
    S["Commit: payer 930, beneficiary 60, vault 0, supply 990"]
    R["Reject: payer 900, vault 100, supply 1000"]
    H["Later recovery: payer 1000, vault 0"]
    F --> Q
    Q -->|Yes| S
    Q -->|No| R
    R -->|Processor owner authorizes recovery| H
```

**Use.** A prepaid service can process an approved distribution once. Failure in transaction 2 leaves the deposit from transaction 1. The processor owner can recover the funds only to the configured payer.

## 4. External calculation policy

**Implementation code** · [External policy](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/composition/src/processor.rs#L273)

The payer funds the vault first. The processor asks a separate actor for the payment and burn amounts. The processor checks the policy actor’s account and program, the amount limits, and the minimum refund.

```mermaid
sequenceDiagram
    participant P as Processor
    participant Q as Policy actor
    participant T as Token actors
    Note over P,T: Earlier transaction funded the vault with 100
    P->>Q: Request quote for 100
    alt Valid quote
        Q->>P: Pay 60 and burn 10
        P->>P: Check maximums of 60 and 10, and minimum refund of 30
        P->>T: Pay 60, burn 10, return 30
    else Excessive quote
        Q->>P: Quote pay 61, burn 10
        P->>P: Reject the distribution
        Note over T: The earlier vault balance of 100 remains
    end
```

**Use.** A prepaid service can ask a separate actor to calculate a fee or payout. The policy can write its own state. In this example, the transaction omits the payer’s credential and the processor sends no vault grant to the policy.

## 5. Proportional redemption

**Implementation code** · [Proportional redemption](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/redemption/src/redemption.rs)

The AMM removal uses recorded reserves and current LP supply. See [baseline PR #11](https://github.com/3esmit/lez-programs/pull/11) and the [AMM amounts below](#liquidity-removal-with-recorded-reserves).

The user authorizes a burn of 100 shares. The processor reads both vaults and the share supply. It multiplies each vault balance by the fraction of shares to burn and rounds down. It checks the user’s minimums before it moves tokens.

```mermaid
sequenceDiagram
    participant U as Share holder
    participant P as Redemption app
    participant T as Token actors
    U->>P: Redeem 100 shares, minimum 100 A and 200 B
    P->>T: Read share holding, supply, vaults, and recipients
    T->>P: Supply 1000, vault A 1000, vault B 2000
    P->>P: Calculate 100 A and 200 B, then check minimums
    P->>T: Burn 100 shares and pay 100 A and 200 B
    P->>T: Read the six final values
    T->>P: Shares 900, supply 900, vaults 900 A and 1800 B, recipients 100 A and 200 B
    Note over P: Return to Ready
```

| Change before redemption | Supply before burn | Vaults before payout | Output for 100 shares |
| --- | ---: | --- | --- |
| None | 1,000 | 1,000 A and 2,000 B | 100 A and 200 B |
| A separate deposit adds 500 A | 1,000 | 1,500 A and 2,000 B | 150 A and 200 B |
| A separate burn removes 100 shares | 900 | 1,000 A and 2,000 B | 111 A and 222 B |

**Failure.** On the original state, a minimum of 101 A rejects the request. A failure after both outputs also restores the pre-redemption state. These are separate test cases.

## 6. Client plan with current Token

**Implementation code** · [Payment app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/candidate_plans/src/payment.rs), [Redemption app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/candidate_plans/src/redemption.rs)

The AMM version adds exact quotes for both swaps and both liquidity changes. See [client quote PR #12](https://github.com/3esmit/lez-programs/pull/12).

The client proposes a redemption of 100 shares for 100 A and 200 B. The app reads current Token state and checks the formula. During the test, a separate deposit adds 500 A after the client makes the plan.

```mermaid
sequenceDiagram
    participant C as Client
    participant P as Redemption app
    participant T as Token actors
    C->>P: Plan expects vault A 1000 and output 100 A
    P->>T: Read current balances and supply
    T->>P: Vault A holds 1500
    P-->>C: Reject stale plan
    Note over P,T: The previous deposit stays
    C->>P: New plan expects vault A 1500 and output 150 A
    P->>T: Read and check current state
    P->>T: Burn 100 shares and pay 150 A and 200 B
```

**Trade-off.** The client controls the quoted amounts. The app still reads Token state and checks the formula. If the client proposes 101 A for the original reserves, the app rejects the incorrect result even when all the input values match.

## 7. Conditional commands in Token

**Implementation code** · [Payment app](https://github.com/3esmit/lez-programs/blob/c12fcc2db45f76e180fc2710dc7262f34489cb02/programs/token/examples/conditional_commands/src/payment.rs), [Redemption app](https://github.com/3esmit/lez-programs/blob/c12fcc2db45f76e180fc2710dc7262f34489cb02/programs/token/examples/conditional_commands/src/redemption.rs), [Conditional Token commands](https://github.com/3esmit/lez-programs/blob/c12fcc2db45f76e180fc2710dc7262f34489cb02/programs/token/src/conditional.rs)

The AMM version checks Token conditions across nine operations. See [checked Token PR #15](https://github.com/3esmit/lez-programs/pull/15).

Use the same stale plan. The app checks the formula from the proposed values. In this version, the extended Token Program checks each expected value as it applies the plan.

```mermaid
sequenceDiagram
    participant C as Client
    participant P as Redemption app
    participant H as Share holding
    participant D as Share Token definition
    participant V as Vault A Token actor
    C->>P: Redeem 100, expect supply 1000 and vault A 1000
    P->>P: Check the proposed formula
    P->>H: BurnChecked for 100 shares
    H->>D: DecreaseSupplyChecked expects supply 1000
    D->>D: Check supply, then reduce it to 900
    P->>V: TransferChecked expects 1000 A and pays 100 A
    V->>V: Reject because vault A holds 1500
    Note over P,V: Roll back this transaction's share burn and other writes
```

**Result.** The earlier 500 A deposit stays. The test submits a new plan and receives 150 A and 200 B. On success, Token requires a credit acknowledgment and the app checks final holdings and supply. This avoids state-read replies to the app. Each Token actor checks its own state at the time it acts.

## 8. Bounded calculation policy

**Implementation code** · [Payment app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/bounded_policy/src/payment.rs), [Redemption app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/bounded_policy/src/redemption.rs), [Policy interpreter](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/bounded_policy/src/policy.rs)

The AMM version accepts the canonical AMM result for each policy output. See [bounded policy PR #14](https://github.com/3esmit/lez-programs/pull/14).

The owner installs a short list of approved calculation steps. In the test, the policy proposes 20 for payment, 10 for burning, and 70 for refund. The app checks those outputs before it moves tokens.

```mermaid
flowchart LR
    I["App reads the 100 budget"]
    P["Policy proposes pay 20, burn 10, return 70"]
    C["App checks caps 60 and 10, and sum 100"]
    S["Settle: payer 970, beneficiary 20, vault 0, supply 990"]
    R["Reject: no application changes"]
    I --> P --> C
    C -->|Valid outputs| S
    C -->|For example, pay 61| R
```

**Limits.** The policy cannot send messages or read another actor. The redemption version takes shares, reserves, and supply as inputs. It rejects an output of 1,001 A from a reserve of 1,000 A. It also rejects 99 A when the user asks for at least 100 A. An AMM that permits custom math still needs to enforce its economic rule.

## 9. Reusable coordinator

**Implementation code** · [Payment app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/script_coordinator/src/payment.rs), [Redemption app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/script_coordinator/src/redemption.rs), [Coordinator library](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/script_coordinator/src/coordinator.rs)

The AMM version shares read and completion steps across nine operations. See [coordinator PR #16](https://github.com/3esmit/lez-programs/pull/16).

The program builds a list of typed steps. The coordinator saves the current step and the expected reply. For a redemption of 100 shares, it reads the same state and calculates the same outputs as the separate redemption app.

```mermaid
flowchart LR
    R["Read vaults 1000 A and 2000 B, supply 1000"]
    W["Save next step while the program waits"]
    C["Check replies and calculate 100 A and 200 B"]
    P["Burn 100 shares and pay both outputs"]
    F["Check final values and return to Ready"]
    W --> R --> C --> P --> F
```

**Result.** One redemption leaves vaults with 900 A and 1,800 B, and supply of 900. A second identical redemption pays another 100 A and 200 B. The coordinator shares code between operations. It still needs to store the information needed to resume.

## 10. Internal ledger

**Implementation code** · [Payment app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/internal_ledger/src/payment.rs), [Redemption app](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/internal_ledger/src/redemption.rs), [Ledger and withdrawals](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/internal_ledger/src/ledger.rs)

The payer sends 100 to the vault. The program burns 10 and records two claims for the remaining 90. A claim gives its owner the right to withdraw tokens later.

```mermaid
flowchart TD
    F["Payer funds vault with 100"]
    B["Burn 10. Vault holds 90"]
    L["Record beneficiary claim 60 and payer claim 30"]
    W["Owners authorize separate withdrawals"]
    E["Payer 930, beneficiary 60, vault 0, claims 0"]
    F --> L --> B --> W --> E
```

**While the claims remain.** The payer’s Token balance is 900 and the beneficiary’s Token balance is zero. Supply is 990. An unsigned withdrawal fails. A second withdrawal of the same claim fails.

**Redemption case.** After the first user keeps claims of 100 A and 200 B, the actual vaults still hold 1,000 A and 2,000 B. The next redemption treats only 900 A and 1,800 B as reserves. This prevents the app from paying the same amount to two users.

## 11. Receipt for each order

**Implementation code** · [Fund, execute, cancel, and expire](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/token/examples/operation_receipts/src/receipts.rs)

In **transaction 1**, the payer funds a unique vault for an order. The app saves the order and its terms. In **transaction 2**, any participant can try to execute the order without the payer’s credential.

```mermaid
stateDiagram-v2
    state "Payer 1000, escrow 0" as Empty
    state "Payer 900, escrow 100" as Funded
    state "Payer 930, beneficiary 60, escrow 0" as Paid
    state "Payer 1000, escrow 0" as Refunded
    [*] --> Empty
    Empty --> Funded: TX 1 funds 100
    Funded --> Paid: TX 2 pays 60, burns 10, returns 30
    Funded --> Funded: TX 2 fails and earlier funds stay
    Funded --> Refunded: Owner cancels or anyone expires the order
```

**Expiry case.** A test sets expiry to 1,000 ms. At 999 ms, the expiry message fails. At 1,000 ms, execution fails and the expiry message can return the deposit.

**Redemption case.** The user can fund the order with 100 shares. If a separate deposit adds 500 A before execution, the order pays 150 A and 200 B from the new reserves.

## 12. Atomic transfer callback

**Implementation code** · [Callback receiver](https://github.com/3esmit/lez-programs/blob/71357ea38b0e43298496c96a3a2ad2f0bac1c02a/programs/token/examples/atomic_callback/src/receiver.rs), [Atomic transfer in Token](https://github.com/3esmit/lez-programs/blob/71357ea38b0e43298496c96a3a2ad2f0bac1c02a/programs/token/src/atomic_transfer.rs)

The AMM version supports both swap modes and liquidity adds. See [deposit callback PR #13](https://github.com/3esmit/lez-programs/pull/13).

The payer authorizes a transfer of 100. Token credits the vault and sends the app a notice. The app checks the sender and uses its vault to pay 60, burn 10, and return 30.

```mermaid
sequenceDiagram
    participant U as Payer
    participant S as Source Token actor
    participant V as Vault Token actor
    participant P as Processor
    U->>S: TransferAndCallAtomic for 100
    S->>S: Debit 100 and mark transfer in progress
    S->>V: Credit 100 and call processor
    V->>P: TokensReceived with amount 100
    P->>V: Pay 60, burn 10, return 30
    Note over V,P: Required callback effects finish
    V->>S: Acknowledge the transfer
    S->>S: Require acknowledgment before finish
```

**Failure.** A callback that rejects after its effects rolls back the whole payment. When the runtime defers the initial credit, the completion check rejects the transfer. The notice supplies the received amount and asset. An AMM still needs any other reserves or supply for its calculation.

## 13. Token batch

**Implementation code** · [Token batch](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/src/batch.rs)

The payer authorizes one batch from one holding. Token checks the total debit of 100. The batch reduces supply by 10 and emits credits of 60 to the beneficiary and 30 back to the payer.

```mermaid
flowchart TD
    S["Holding starts with 1000"]
    D["Token checks and debits the gross 100"]
    B["Definition reduces supply by 10"]
    C["Token credits 60 to beneficiary and 30 to payer"]
    E["Payer 930, beneficiary 60, supply 990"]
    S --> D --> B --> C --> E
```

**Difference from direct distribution.** This batch needs 100 to start. The direct payout needs 70. In the batch failure test, one credit rejects. The debit and supply change roll back.

## 14. Spending permission

**Implementation code** · [Delegated spender](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/examples/permissions/src/spender.rs), [Token permission checks](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/token/src/permission.rs)

The owner authorizes a specific account and program to spend up to 100 from the holding. The approval fixes the beneficiary, caps the burn at 10, and sets an expiry. Each spend uses a new operation number called a nonce.

```mermaid
flowchart TD
    A["Owner approves total 100, burn limit 10"]
    S["Nonce 0 pays 60 and burns 10. Remaining 30"]
    T["Nonce 1 pays 20. Remaining 10"]
    F["Nonce 2 requests 11. Token rejects"]
    A --> S --> T --> F
```

**Result.** After the first spend, the payer holds 930 and the beneficiary holds 60. The remaining burn limit is zero. The next spend pays another 20. The rejected spend leaves the payer at 910 and the beneficiary at 80. The two successful spends omit the owner’s credential. If the transaction includes that credential, ordinary Token commands can use the owner’s broader authority.

## AMM implementations in the fork

These six PRs apply the patterns to the AMM API. Every branch provides the original 12 public messages. Coverage counts the messages that use the alternative or have an optional route for it. Each PR explains the remaining original routes. The comparison page covers efficiency, simplicity, privacy, portability, reuse, and overall fit. [AMM comparison](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison)

| AMM PR | Related example | Alternative coverage | Implementation and tests |
| --- | --- | --- | --- |
| [#11 — Exact PR #488 baseline](https://github.com/3esmit/lez-programs/pull/11) | Actor workflow and proportional redemption | All 12 use the baseline | [AMM reads](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/reads.rs) · [AMM tests](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/integration_tests/tests/amm.rs) |
| [#12 — Client quote](https://github.com/3esmit/lez-programs/pull/12) | Client plan with current Token | 4 of 12 | [Quote types](https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/amm/core/src/message.rs) · [AMM tests](https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/integration_tests/tests/amm.rs) |
| [#13 — Atomic deposit callback](https://github.com/3esmit/lez-programs/pull/13) | Atomic transfer callback | 3 of 12 | [Deposit handling](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/amm/src/deposit.rs) · [AMM tests](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/integration_tests/tests/amm.rs) |
| [#14 — Bounded policy](https://github.com/3esmit/lez-programs/pull/14) | Bounded calculation policy | 7 of 12 | [Policy interpreter](https://github.com/3esmit/lez-programs/blob/df37f279b7a506a22274a78e33832d23dfa2e14b/programs/amm/core/src/policy.rs) · [AMM tests](https://github.com/3esmit/lez-programs/blob/df37f279b7a506a22274a78e33832d23dfa2e14b/programs/integration_tests/tests/amm.rs) |
| [#15 — Checked Token](https://github.com/3esmit/lez-programs/pull/15) | Conditional commands in Token | 9 of 12 | [AMM conditions](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/src/checked.rs) · [AMM tests](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/integration_tests/tests/amm.rs) |
| [#16 — Shared coordinator](https://github.com/3esmit/lez-programs/pull/16) | Reusable coordinator | 9 of 12 | [AMM coordinator](https://github.com/3esmit/lez-programs/blob/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744/programs/amm/src/coordinator.rs) · [AMM tests](https://github.com/3esmit/lez-programs/blob/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744/programs/integration_tests/tests/amm.rs) |

### Liquidity removal with recorded reserves

Start with recorded reserves of 1,000,000 A and 2,000,000 B and a current LP supply of 1,414,213. The user authorizes a burn of 10,000 LP shares. Each payout uses `floor(shares_to_burn * recorded_reserve / current_lp_supply)`. The payouts are 7,071 A and 14,142 B. The minimum LP lock remains in place.

```mermaid
flowchart LR
    I["Recorded reserves 1000000 A and 2000000 B"]
    L["Current LP supply 1414213"]
    C["Calculate outputs for 10000 LP shares"]
    V["Check user limits and authorization"]
    S["Burn 10000 LP and pay 7071 A plus 14142 B"]
    I --> C
    L --> C
    C --> V --> S
```

| Route | What this example demonstrates |
| --- | --- |
| Baseline #11 | The AMM reads holdings and current LP supply, checks limits, and settles the calculated payouts. |
| Client quote #12 | The request also fixes the reserve values, LP supply, and both payouts. A separate LP burn after quotation makes the old quote fail. |
| Bounded policy #14 | The policy must produce the same 7,071 A and 14,142 B. The AMM checks the result against its proportional formula. |
| Checked Token #15 | Token checks exact holdings and LP supply during settlement. A separate unsynced donation of 500 A makes the old vault condition fail. A new condition can keep the same payouts. |
| Coordinator #16 | The shared helper authenticates the read replies and completes settlement for the same request and payouts. |

The generic redemption example above uses live vault balances for its payout formula. The AMM uses recorded reserves. An unsynced donation stays above the recorded reserve until `SyncReserves` adopts it. A separate LP burn changes the supply that the AMM uses. [Removal calculation](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/remove.rs) · [Donation and quote test](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/integration_tests/tests/amm.rs#L983)

### A swap funded by an atomic callback

Start again from recorded reserves of 1,000,000 A and 2,000,000 B. With a swap fee of 30 basis points, an exact output of 500 B requires 252 A. The exact-output formula rounds up at both steps. The client sends `TransferAndCallAtomic` with 252 A and an encoded `FundedDeposit::SwapExactOutput` request. [Swap formula](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/amm/core/src/lib.rs) · [Callback test](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/integration_tests/tests/amm.rs#L478)

```mermaid
sequenceDiagram
    participant U as User
    participant T as Token actors
    participant A as AMM pool
    participant C as AMM config
    participant O as Oracle
    U->>T: Transfer 252 A with exact-output callback data
    T->>T: Credit the pool vault with 252 A
    T->>A: Send authenticated deposit receipt
    A->>C: Request config
    C-->>A: Reply with config
    A->>T: Request required Token state
    T-->>A: Reply with authenticated state
    A->>A: Check required input is 252 A and within maximum
    A->>T: Pay 500 B and apply any protocol fee
    A->>A: Update recorded reserves
    A->>O: Update price
    A->>A: Complete AMM operation
    T->>T: Acknowledge after the callback subtree completes
    T->>T: Require acknowledgment before transfer completion
```

The destination Token actor sends the acknowledgment after the callback subtree completes. The AMM does not send this acknowledgment directly. [Token callback ordering](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/token/src/atomic_transfer.rs)

If the required input changes before execution, the old funded amount fails and the transaction rolls back its application effects. The same callback branch supports exact-input swaps and liquidity adds. For an add at this reserve ratio, caps of 10,000 A and 25,000 B produce deposits of 10,000 A and 20,000 B. Either side can fund the callback. The other holding must authorize its debit, and the AMM reads current LP supply before minting. [PR #13](https://github.com/3esmit/lez-programs/pull/13) · [Liquidity add test](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/integration_tests/tests/amm.rs#L573)

### Run an AMM comparison

Use the branch in the selected PR. Each branch includes the `amm` integration target.

```sh
RISC0_DEV_MODE=1 cargo +1.94.0 test -p integration_tests --test amm
```

The recorded tests use real AMM and Token guests with a recording oracle. They run in development mode. Each PR includes its test counts and validation limits. [Compared revisions and limits](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison#compared-revisions)


## Compare both cases

Each of these variants has a payment guest and a redemption guest. The table shows the usual result before a separate change to the input state.

| Variant | Payment | Redeem 100 shares |
| --- | --- | --- |
| Client plan | Check the plan against current balances. Pay 60, burn 10, and return 30. | Read again and check the plan for 100 A and 200 B. |
| Conditional commands | Check expected state during the debit, burn, and required credits. The same amounts settle. | Check supply and vault balances during settlement. Pay 100 A and 200 B. |
| Bounded policy | A policy can change the split to 20, 10, and 70. | The default policy pays 100 A and 200 B. |
| Reusable coordinator | Run the payment steps with a shared helper. | Run the redemption steps with the same helper. |
| Internal ledger | Keep claims of 60 and 30, or pay those claims out. | Keep claims of 100 A and 200 B, or pay them out. |
| Operation receipt | Fund 100 first. Execute the fixed split in a later transaction. | Fund 100 shares first. Calculate the outputs during later execution. |

## Run the examples

Check out the branch for the example. From the root of that checkout, run the test target in the table.

```sh
RISC0_DEV_MODE=1 cargo test -p integration_tests --test token_redemption
```

| Sections | Branch | Test targets |
| --- | --- | --- |
| 1 | `examples/token-composition` | [token_workflow](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/token_workflow.rs) |
| 2–4 | `examples/token-composition` | [token_composition](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/token_composition.rs) |
| 5 | `examples/token-composition` | [token_redemption](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/token_redemption.rs) |
| 6 | `examples/token-composition` | [candidate_plans_redemption](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/candidate_plans_redemption.rs) |
| 7 | `examples/token-conditional-commands` | [conditional_commands_redemption](https://github.com/3esmit/lez-programs/blob/c12fcc2db45f76e180fc2710dc7262f34489cb02/programs/integration_tests/tests/conditional_commands_redemption.rs) |
| 8 | `examples/token-composition` | [bounded_policy_payment](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/bounded_policy_payment.rs), [bounded_policy_redemption](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/bounded_policy_redemption.rs) |
| 9 | `examples/token-composition` | [script_coordinator_redemption](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/script_coordinator_redemption.rs) |
| 10 | `examples/token-composition` | [internal_ledger_payment](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/internal_ledger_payment.rs), [internal_ledger_redemption](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/internal_ledger_redemption.rs) |
| 11 | `examples/token-composition` | [operation_receipts_payment](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/operation_receipts_payment.rs), [operation_receipts_redemption](https://github.com/3esmit/lez-programs/blob/6ccf1f0b796850759ec8238f9fa066a82e406cd8/programs/integration_tests/tests/operation_receipts_redemption.rs) |
| 12 | `examples/token-atomic-callback` | [token_callback](https://github.com/3esmit/lez-programs/blob/71357ea38b0e43298496c96a3a2ad2f0bac1c02a/programs/integration_tests/tests/token_callback.rs) |
| 13–14 | `examples/token-batch-permissions` | [token_permissions](https://github.com/3esmit/lez-programs/blob/37b0626bbf2c60763887617bb17e73118912f4ed/programs/integration_tests/tests/token_permissions.rs) |

[Branch map](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches) · [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
