# Speaker script

Use this note beside the [slides](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Presentation). Allow about 10 minutes with time to point at the diagrams. The numbered headings match the deck. Read only the quoted text aloud. To present from Obsidian, save the [Markdown deck](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/LEZ-Actor-Presentation.md) in your vault. Enable the Slides core plugin. Open the deck and select **Start presentation** from the command palette. The diagrams load from the wiki. [Obsidian Slides instructions](https://obsidian.md/help/plugins/slides)

## 01 How the AMM moves tokens

*Trace the path from the user to the pool and Token.*

> An automated market maker, or AMM, lets people trade two kinds of tokens through a pool. We will follow one trade, then compare ways to run the same kind of work. The pools and vaults are public. The runtime reference is LEZ release candidate three. The fork examples use an earlier version.

## 02 Each actor owns its state

*Follow the request and the reply.*

> An actor is a program at an account. It keeps its own records. The pool asks the Token actor for a balance and checks who sent the reply. A reply starts a new call, so the pool needs a record of what it asked.

## 03 Pending and staged

*Trace the success path, then the failure path.*

> Pending means the pool saved its request and is waiting for a reply. Staged means the runtime holds changes, including the Pending record, until the transaction succeeds. If a required step fails, the runtime discards the app changes from this transaction. Fees and the transaction counter can still change.

## 04 The pool has two vaults

*Point to the pool record, then to each vault.*

> The pool keeps the rules and the recorded reserves. The Token actors keep the actual balances in two vaults, one for each token. Sending tokens to a vault changes its balance. The pool reads the vaults, and `SyncReserves` can add the excess to its recorded reserves.

## 05 How a swap settles

*Follow the input and output arrows. Pause at `Complete`.*

> The pool checks the replies, prices the trade from its recorded reserves, and checks the user's limit. The user authorizes the input, and the pool authorizes payment from its vault. The runtime delivers `Complete` after the required public credits. This message clears the pool’s busy state. The runtime commits the changes when the transaction succeeds. The fork tests use a recording oracle. The rc3 AMM uses a real oracle that reads the clock.

## 06 How liquidity changes

*Compare what enters and leaves the pool.*

> A share is a claim on part of the pool. To add liquidity, give the pool both tokens and receive shares. To remove liquidity, burn shares and receive both tokens. The pool reads the current share supply before either operation because someone can burn shares outside the pool.

## 07 Redemption depends on live state

*Read the three output pairs. Treat the last two rows as separate cases.*

> In this test, the vaults hold 1,000 A and 2,000 B. Redeem one tenth of the 1,000 shares to get 100 A and 200 B. Read the other rows as separate tests of a donation and a burn. The example uses live vault balances, while the AMM uses recorded reserves until it updates them.

## 08 Actor workflow

*Follow the phases in the diagram.*

> This payment example uses the same idea as the AMM. The processor saves the request, checks the replies, then moves the tokens. It checks the final balances before it clears the busy state. This works with current Token, but every operation needs code for its own steps.

## 09 Reusable coordinator

*Point to the steps inside the program.*

> A shared helper runs the same kind of steps in order. It stores which step comes next and which actor must reply. The AMM can reuse that helper across operations. It still needs to check replies and keep its place.

## 10 Client plan with current Token

*Follow the plan to the state check. Point to the rejection path.*

> The client sends a quote with the reserves, share supply, and expected payout. The program reads Token state and checks the numbers and the formula. If the state changes, the program rejects the quote and the client needs a new one. Current Token can do this, but the program still needs the reads.

## 11 Conditional commands in Token

*Point to the check next to the debit.*

> With this Token extension, each actor checks the expected value when it applies its part of the plan. A burn checks the share supply, and a transfer requires a reply from the actor that receives the credit. This can replace some reads and replies in the AMM. The client needs a new quote if a value in the plan changes.

## 12 Atomic transfer callback

*Follow the deposit, the notice, and the reply.*

> The destination Token actor credits the vault and calls the app. The source Token actor requires an acknowledgment after the app finishes its work. The AMM could start a deposit this way, but it still needs the other values for its calculation. The transaction can still carry the user’s spending permission.

## 13 Bounded calculation policy

*Point to the calculator inside the program.*

> The program reads the facts, then gives them to a small calculator with fixed limits. The calculator returns numbers and the program checks them before moving tokens. This could help if the AMM needs a choice of formulas. The AMM still has to enforce its price rule and the user's limits.

## 14 External calculation policy

*Point to the separate actor and its reply.*

> This example asks a separate actor to propose a payment. The processor checks the actor and the amounts before it spends from a prefunded vault. A payment service can use this pattern for different fee rules. The policy actor can send its own messages, so the AMM would still need to check the price and limit its authority.

## 15 Direct payout

*Follow the 60, the 10, and the 30.*

> The payer knows the amounts at the start. Pay 60, burn 10, and leave 30 with the payer. This works for fixed payouts. An AMM needs the pool state to decide the payout for a trade.

## 16 Token batch and spending permission

*Point to the single source, then to the spending limit.*

> A batch groups independent payments and burns from one holding. A spending permission lets a named actor use a fixed budget for a fixed destination, until it expires. These tools fit payout batches or delegated spending. A swap still needs two vaults and a price rule.

## 17 Prefunded vault

*Point to the two transaction boxes.*

> The payer funds a vault first. The processor spends from it later without the payer's original credential. If the second transaction fails, the earlier deposit stays in the vault and the recovery rules apply. This fits a prepaid service rather than the AMM's single transaction.

## 18 Receipt for each order

*Point to the fixed terms and the refund option.*

> Each order has its own vault and fixed terms. Anyone can try to execute the order later using the current state, and a successful order can run only once. If it fails, the funds stay in the vault. Anyone can retry before expiry. Cancellation or expiry can return the funds. This fits queued orders with a refund path.

## 19 Internal ledger

*Point to the claims inside the program.*

> The program keeps tokens in a vault and gives users claims in its own records. It must set aside the tokens that back those claims. A withdrawal sends the real tokens later. This can fit a service that holds tokens for users, but it changes when the AMM pays the user and who holds the tokens.

## 20 What to try for the AMM

*Compare the two tracks.*

> Keep the current flow as the baseline for calculations during the transaction. Try a shared coordinator if repeated steps make the code hard to maintain. Compare conditional commands if clients can accept a new quote when state changes. Measure the work before calling any option faster.

## Sources

- The runtime reference is LEZ `v0.4.0-rc3`, commit `bafd07be`. The public AMM at `c8c7b34b` passed 16 development-mode integration tests with the real TWAP oracle and clock. [Release](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3) · [AMM tests](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/amm.rs)
- Fork PR #11 reproduces upstream PR #488 at `3e93f625`. Its original guests and the five alternatives use LEZ `616256b9` and a recording oracle. On rc3, all six copies passed a common native test of pool creation and ordinary removal. A further 116 native scenario runs exercised the six alternatives. This count includes shared cases. Each alternative still needs rc3 guest tests for its specific route. [Fork baseline](https://github.com/3esmit/lez-programs/pull/11) · [Results by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)
- The published examples support the comparisons in this talk. [Shared examples](https://github.com/3esmit/lez-programs/tree/examples/token-composition/programs/token/examples), [Atomic callback](https://github.com/3esmit/lez-programs/tree/examples/token-atomic-callback/programs/token/examples), [Conditional commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands/programs/token/examples), [Batch and permissions](https://github.com/3esmit/lez-programs/tree/examples/token-batch-permissions/programs/token/examples), [Token example catalog](https://github.com/3esmit/lez-programs/wiki/Token-Composition) · [Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
