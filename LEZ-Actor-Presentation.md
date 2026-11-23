# How the AMM moves tokens

[Speaker notes](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Speaker-Notes)

Public pools on LEZ `v0.4.0-rc3` · Original fork guest tests on `616256b9`

![The user sends a request. The pool checks the numbers. Token moves the assets.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/01-overview.png)

---

## Each actor owns its state

![The pool checks the sender of a state reply. A transfer needs the owner's authorization.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/02-actors.png)

An actor is an account with a program. The pool sends messages to Token actors.

---

## Pending and staged

![The app saves its place. LEZ holds provisional writes until the operation succeeds or fails.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/03-staged.png)

**Pending** saves the request. **Staged** means a change is still provisional.

---

## The pool has two vaults

![The pool records reserves. Token actors hold asset A, asset B, and the share supply.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/04-pool.png)

The pool records its reserves. A direct deposit changes the vault balance. `SyncReserves` updates the record.

---

## How a swap settles

![The pool checks replies, prices the swap, schedules settlement and updates the oracle. A enters vault A. B leaves vault B.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/05-swap.png)

The pool prices the swap from recorded reserves. It checks the user's minimum output or maximum input. On rc3, the oracle reads the clock.

---

## How liquidity changes

![To add liquidity, the pool reads supply, takes both assets and mints shares. To remove liquidity, it reads supply, burns shares and pays both assets.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/06-liquidity.png)

A share gives its holder a part of the pool. The pool reads the current share supply for both operations.

---

## Redemption depends on live state

![The prototype pays 100 A and 200 B at first. A separate donation case pays 150 A and 200 B. A separate share burn case pays 111 A and 222 B.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/07-redemption.png)

**Closest AMM example.** This small test redeems 100 of 1,000 shares. The app checks the user’s minimums.

---

## Actor workflow

![The example saves the request, reads current state, calculates and settles, then checks final balances.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/08-workflow.png)

**Fits the AMM.** The pool can calculate from current state. Each reply needs a saved request and a sender check.

---

## Reusable coordinator

![The program builds a sequence of reads, calculations, checks and token movements.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/09-coordinator.png)

**Fits the AMM.** A library shares the steps between operations. The library still keeps the state needed to resume.

---

## Client plan with current Token

![The app checks the client's plan against current Token state. A stale plan needs a new quote.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/10-client-plan.png)

**Fits a strict quote.** The app checks the amounts and the formula. It still reads Token state.

---

## Conditional commands in Token

![The source checks the expected balance and debits. The destination credits and acknowledges.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/11-conditional.png)

**Fits a strict quote.** Token checks state during settlement. This needs a new Token version. A stale quote fails.

---

## Atomic transfer callback

![Token debits the source and credits the vault. The app runs its callback. Token requires acknowledgment.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/12-callback.png)

**Fits the deposit step.** A callback tells the app what arrived. The pool still needs the other inputs.

---

## Bounded calculation policy

![The app supplies authenticated inputs to a bounded calculator and checks its outputs.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/13-bounded.png)

**Fits custom math.** The app runs a small calculator. The pool must enforce its pricing rule.

---

## External calculation policy

![The app asks a separate actor for an amount, checks the reply and pays.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/14-external.png)

**Use for a payout rule.** The app asks another actor for a number. A pool still needs trusted reserves and its pricing rule.

---

## Direct payout

![From a budget of 100, pay 60, burn 10, and keep the remaining 30.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/15-direct.png)

**Use for fixed payments.** The payer knows the amounts in advance. An AMM must use its pool state.

---

## Token batch and spending permission

![A batch groups effects for one holding. A permission lets a specific actor spend within limits.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/16-batch-permission.png)

**Use for payouts or delegated spending.** The commands control spend. The AMM still coordinates two assets.

---

## Prefunded vault

![Fund a vault in the first transaction. Try the payout in the second. Recover the funds if needed.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/17-prefunded.png)

**Use for prepaid service.** A failed payout leaves the deposit in the vault. The original AMM flow settles in one transaction.

---

## Receipt for each order

![Fund an order first. Later, execute once before expiry, cancel as owner, or refund after expiry.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/18-receipts.png)

**Use for queued orders.** Each order has its own vault. The deposit stays in the vault if execution fails.

---

## Internal ledger

![The vault holds 90 tokens. The ledger records claims of 60 and 30. Users withdraw later.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/19-ledger.png)

**Use for an exchange that holds user tokens.** A claim gives the user a right to withdraw. Unpaid claims reduce available reserves.

---

## What to try for the AMM

![Keep continuations for live calculation. Use a checked plan when the client can ask for a new quote.](https://raw.githubusercontent.com/wiki/3esmit/lez-programs/assets/actor-presentation/20-choice.png)

**Start with live calculation.** Compare the shared coordinator and strict quotes. Measure cost before you choose. [Tests by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)
