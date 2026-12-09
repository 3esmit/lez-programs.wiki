# The LEZ actor model in a public AMM

An automated market maker (AMM) records reserves and calculates prices. The Token Program owns the balances in the vaults and the supply of liquidity provider (LP) shares. A user can burn shares directly through Token. The baseline AMM therefore reads the current supply before it calculates a withdrawal. [Baseline read logic](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/reads.rs)

## What applies to LEZ v0.4.0-rc3?

The target runtime is LEZ `v0.4.0-rc3` at `bafd07be`. Its executor stages actor state before it delivers child messages. A synchronous message runs before an asynchronous message from the same response. Immediate delivery of an asynchronous message drops inherited grants and keeps applicable transaction credentials. The callback and checked-transfer designs depend on that order and authority. [rc3 executor](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1329-L1403)

The six comparison PRs pin LEZ `616256b9` and SPEL `dbb6aec`. Their guest tests used a recording oracle. The examples and coverage counts below describe those revisions. [Baseline dependency file](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/Cargo.lock#L2157-L2166) · [IDL tool pin](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/tools/idl-gen/Cargo.toml#L13-L15) · [Historical test setup](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/integration_tests/tests/amm.rs#L37-L52)

**The oracle changes the participant list.** The historical test targets the pair `(pool, oracle)`. The rc3-aligned AMM implementation at `c8c7b34b` derives a current-tick address from the pool under the AMM program. It sends the update to that address under the configured oracle program. The time-weighted average price (TWAP) oracle then reads the clock actor. Observation and price operations can also require addresses specific to the configured time window. [rc3 program pin](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/Cargo.toml#L49-L55) · [AMM oracle call](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/amm/src/settlement.rs#L17-L29) · [Test actor list](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/amm.rs#L150-L175)

For an rc3 port, pin the host, guest, and test dependencies together. Rebuild the guest programs and update the deployed program addresses. Follow the participants for the selected oracle route. The rc3-aligned fixture removes the clock declaration to check that a late oracle failure reverses the application effects. Keep that case when comparing alternatives. [Clock failure fixture](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/amm.rs#L840-L860)

**rc3 test result.** On 20 November 2026, all 16 AMM integration tests passed at program commit `c8c7b34b`. The tests executed the AMM, Token, TWAP oracle, and clock on an in-memory `V03State`. They covered direct LP burns, reserve donations, exact-input and exact-output swaps, and rollback after the clock read failed. Development mode executed the guests without generating production proofs. This result covers the rc3-aligned AMM implementation. [rc3 AMM test suite](https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/amm.rs)

Run the suite from that program revision.

```bash
RISC0_DEV_MODE=1 cargo +1.94.0 test --locked -p integration_tests --test amm
```

**Fork compatibility on rc3.** Separate copies of all six PRs used rc3 dependencies for native library tests. PR #13 passed 93 tests. PRs #11, #12, #14, #15, and #16 each passed 92. The original lockfiles still pin the earlier runtime.

A second check ran each fork’s AMM scenarios through rc3’s `WholeExecution`. The fixture called the actual AMM and Token handlers natively. It used a recording oracle and supplied authorization inputs. It omitted the node’s deadline check.

| Fork PR | #11 | #12 | #13 | #14 | #15 | #16 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native AMM scenarios passed | 14 | 20 | 21 | 20 | 25 | 16 |

Equivalent execution of all six fork guest suites on rc3 remains unverified. [rc3 validation details](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)

## Mixed swap on LEZ 0.4.1

In testnet block 10083 the public pool requested a transfer from the trader's private RTA holding and passed its actor grant. The private holding credited the public input vault. The public output vault credited a second private holding. These were the three crossings. The wallet promoted the payout into the transaction, so the trader received the exact RTB output without a later claim. The public messages disclosed the amounts. [Recorded deliveries and fees](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow) · [Tested revisions](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Pull-Requests)

For this route a minimum-output check and a matching boundary are two separate conditions. The sequencer prices the trade against live reserves. Even a better price can change the exact credit bytes promised to the private recipient. A program that needs a variable payout can publish a durable credit for later collection, as illustrated by the separate live-payout fixture. [Public state at inclusion](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Properties) · [Deferred payout tests](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/integration_tests/tests/async_payouts.rs)

## Follow one withdrawal

Suppose the pool records 1,000,000 A and 2,000,000 B. Token reports 1,414,213 LP shares. A user wants to redeem 10,000 shares.

1. The user sends `RemoveLiquidity` with two output holdings, a minimum for each asset, and a deadline. The LP holding authorizes the burn.
2. The pool saves its progress. It reads the configuration, holdings, and LP supply. It checks the sender of each reply before using its value.
3. For each asset, the pool calculates `floor(shares_to_burn × recorded_reserve / current_lp_supply)`. The user receives 7,071 A and 14,142 B if both outputs meet the limits and the operation succeeds.
4. The pool stages settlement. Token burns the shares and transfers each asset from its vault. The pool requests the oracle update and completes settlement. The transaction must include the destination actors for immediate credit. [Removal handler](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/remove.rs) · [Settlement](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/settlement.rs)

A transfer directly into a vault increases its balance. The payout calculation still uses the recorded reserve until `SyncReserves` adopts the surplus. A direct LP burn changes the other side of the formula immediately. [Baseline burn test](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/integration_tests/tests/amm.rs#L475-L520)

The client-quote test makes this difference visible. After the client prepares its quote, a separate transaction burns 10,000 shares. The new supply is 1,404,213. The AMM rejects the old quote with `stale liquidity removal quote`. A fresh quote for the same redemption pays 7,121 A and 14,242 B. The earlier burn stays in effect. [Test](https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/integration_tests/tests/amm.rs#L647-L689) · [Quote calculation](https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/integration_tests/tests/amm.rs#L375-L393)

## Choose who coordinates the operation

All six branches retain the 12 public AMM messages from upstream PR #488. They share the historical runtime pin above. None uses a proposed runtime feature.

| Approach | Who checks what? | When to use it |
| --- | --- | --- |
| Original flow · [#11](https://github.com/3esmit/lez-programs/pull/11) | The AMM saves the next step, checks replies, and calculates from live state. Token enforces holding authority. | Use this exact copy of PR #488 as the reference. Each multi-step handler needs continuation logic. |
| Client quote · [#12](https://github.com/3esmit/lez-programs/pull/12) | The client supplies exact values. The AMM reads live state and checks the quote and user limits. | Use when the caller requires exact terms. A stale quote requires a new request. |
| Atomic deposit callback · [#13](https://github.com/3esmit/lez-programs/pull/13) | The vault credits the input and calls the AMM. The AMM checks the receipt. The vault acknowledges the source after the callback completes. | Use when a transfer should start the operation. The source requires immediate completion. Other applications can reuse the Token callback. |
| Bounded calculation policy · [#14](https://github.com/3esmit/lez-programs/pull/14) | The AMM executes a limited program from the caller. Its output must match the AMM formula. | Use when the protocol needs to check supplied arithmetic. The interpreter adds work and preserves the canonical result. |
| Checked Token commands · [#15](https://github.com/3esmit/lez-programs/pull/15) | Token checks the expected balance or supply at the actor that owns it. The AMM still enforces its formula and limits. | Use when exact state conditions can replace read requests. The caller supplies more values and must refresh stale conditions. |
| Shared coordinator · [#16](https://github.com/3esmit/lez-programs/pull/16) | A module inside the AMM checks each reply’s account and program. It accepts completion only from the settling actor itself. | Use as the default for this public AMM. Nine handlers share the checks. Clients keep the original requests and live calculations. |

## Which messages use each pattern?

**Yes** means the message uses the pattern or has an optional route for it. A dash means the original route still handles it. The baseline implements all 12. [Original message definitions](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/core/src/message.rs)

| Original AMM message | Quote #12 | Callback #13 | Policy #14 | Checked #15 | Coordinator #16 |
| --- | --- | --- | --- | --- | --- |
| `Initialize`, `UpdateConfig`, `ReadState` | — | — | — | — | — |
| `NewDefinition` | — | — | Yes | Yes | Yes |
| `AddLiquidity` | Yes | Yes | Yes | Yes | Yes |
| `RemoveLiquidity` | Yes | — | Yes | Yes | Yes |
| `SwapExactInput`, `SwapExactOutput` | Yes | Yes | Yes | Yes | Yes |
| `SyncReserves`, `CreateOraclePriceAccount` | — | — | Yes | Yes | Yes |
| `CreatePriceObservations`, `WithdrawProtocolFees` | — | — | — | Yes | Yes |
| **Messages covered** | **4** | **3** | **7** | **9** | **9** |

A deposit can fund a swap or one side of a liquidity addition. A withdrawal starts with an authorized LP burn. Configuration changes and a direct state reply need none of these alternative routes. [Deposit handler](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/amm/src/deposit.rs) · [Coordinator](https://github.com/3esmit/lez-programs/blob/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744/programs/amm/src/coordinator.rs)

## What changes in Token or LEZ?

A Token change defines a new way to move or check tokens. A runtime change can give the same guarantee to other kinds of actors. The two Token extensions below are independent. A deployment can use #13 without #15, or #15 without #13. [Existing Token interface](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/token/core/src/lib.rs#L60-L104) · [Token Program improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Program-Improvements)

| AMM approach | Token dependency in the PR | Where a proposed LEZ feature could help | What the AMM must still check or decide |
| --- | --- | --- | --- |
| Original flow #11 | Ordinary state replies, transfers, minting, and burns. | Before a withdrawal, authenticated reads could supply the two vault balances and LP supply at the same execution point. | Select the correct actors, use the recorded reserves for pricing, and preserve the minimum LP lock. A read gives no debit authority. |
| Client quote #12 | Ordinary Token. The client adds a quote to its AMM request. | Staged reads could supply live inputs for the quote check. A revision check could reject a change between that read and settlement. | Compare the client’s amounts with the AMM formula. Apply the user’s limits and deadline. Reject the request when a required input differs from the approved quote. |
| Atomic deposit callback #13 | Extended Token with `TransferAndCallAtomic`, a deposit receipt, and a required acknowledgment. | At the call to the pool, an immediate call with restricted authority could exclude unrelated transaction credentials. | Check the sending vault, Token deployment, asset, destination, and amount. A two-sided deposit still needs authority for its other debit. |
| Bounded policy #14 | Ordinary Token. The AMM runs a limited calculation supplied by the caller. | An isolated evaluation could run an external policy on explicit inputs. It could return a result without access to holdings or spending authority. | Select the policy and inputs. Check its result against the canonical formula and enforce the user’s limits. |
| Checked Token commands #15 | Extended Token with `AssertHolding`, `AssertSupply`, `TransferChecked`, and `BurnChecked`. | After settlement, a signed condition could require minimum payouts to both recipients if LEZ had a trusted way to read those assets. | Check the price and expected state when applying each effect. A final payout check alone cannot establish the state used to price the trade. |
| Shared coordinator #16 | Ordinary Token. The coordinator is an AMM module. | During a read, a transaction-local continuation could hold the next step and resume it once after the required call returns. | Select the expected actor and reply type. Decide which effects must finish before the pool returns to its ready state. |

These are possible uses of the proposed features. The development-mode results below apply to the cited PR snapshots. [Runtime improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements) · [Token callback ordering](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/token/src/atomic_transfer.rs) · [Checked Token interface](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/token/core/src/lib.rs#L109-L131)

## Cost and privacy

On the historical fixtures with distinct public holdings, a successful #15 path uses four fewer actor deliveries for a removal than #11. A swap ties the baseline without a protocol fee transfer. With that transfer, it requires two more deliveries. These counts describe the application paths with the recording oracle. [Checked removal](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/src/remove.rs) · [Token checks and acknowledgments](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/token/src/conditional.rs)

The fork tests use a fee-exempt message on `V03State`. rc3 also has that test API. To compare user fees, use a charged transaction and measure both paths. The historical comparison has no benchmark for cycles, fees, proof cost, or latency. [Comparison test helper](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/integration_tests/src/lib.rs#L52-L71) · [rc3 transaction constructors](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/public_transaction/message.rs#L48-L79)

Pools and holdings are public in this comparison. All six designs expose their ledger balances. The coordinator adds no request fields. Checked commands also record the caller’s expected balance snapshot in the public request. Fewer read messages alone cannot give a public holding confidentiality. [Checked request fields](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/core/src/message.rs#L151-L235)

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
