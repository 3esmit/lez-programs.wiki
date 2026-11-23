# AMM alternatives comparison

> **Version scope.** All six fork PRs pin LEZ `616256b9`. The message coverage and delivery counts below refer to those revisions. The rc3 study also tests the fork handlers with a native executor. It documents the different oracle used by the rc3-aligned AMM. [AMM case study on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study) · [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

This comparison covers the five alternatives to the PR #488 baseline in `3esmit/lez-programs`. It assumes public pools and public holdings. Portability means adoption in the current LEZ environment. The findings refer to the commits listed below, checked on 2026-11-20.

The shared coordinator is the recommended default for this AMM. It shares reply checks and settlement across nine messages and retains the existing client requests. The AMM calculates from live state within the user's limits. [Coordinator PR #16](https://github.com/3esmit/lez-programs/pull/16)

## Comparison

| Criterion | Strongest fit | Weakest fit |
| --- | --- | --- |
| Efficiency | **Checked Token #15** reduces actor deliveries where reads dominate. A liquidity removal with distinct public holdings uses four fewer deliveries. A swap uses the same count without a protocol fee transfer and two more with one. [PR #15](https://github.com/3esmit/lez-programs/pull/15) | **Bounded policy #14** adds an interpreter while retaining the ordinary reads, settlement, and canonical formula. It has the weakest efficiency case for this AMM. [PR #14](https://github.com/3esmit/lez-programs/pull/14) |
| Simplicity | **Coordinator #16** shares reply checks and completion logic. Clients send the existing requests. [PR #16](https://github.com/3esmit/lez-programs/pull/16) | **Checked Token #15** adds exact balance and supply inputs, Token commands, credit acknowledgments, and retries when expected state changes. [PR #15](https://github.com/3esmit/lez-programs/pull/15) |
| Privacy | **All five tie on ledger confidentiality** for public pools and holdings. **Coordinator #16** minimizes added request data because it adds no public fields. [PR #16](https://github.com/3esmit/lez-programs/pull/16) | **Checked Token #15** puts the most balance data directly in the request. These balances already exist in public state. The request records the snapshot the caller expects. [PR #15](https://github.com/3esmit/lez-programs/pull/15) |
| Portability within LEZ | **Coordinator #16** uses the existing clients, Token Program, and runtime. [PR #16](https://github.com/3esmit/lez-programs/pull/16) | **Atomic callback #13** and checked Token #15 require an extended Token deployment. **#13** also changes the transaction entry point and needs callback encoding and immediate delivery. [PR #13](https://github.com/3esmit/lez-programs/pull/13) · [PR #15](https://github.com/3esmit/lez-programs/pull/15) |
| Reusability | **Atomic callback #13** supplies an authenticated deposit to a compatible receiver in another application. **Coordinator #16** offers the most reuse inside this AMM. [PR #13](https://github.com/3esmit/lez-programs/pull/13) · [PR #16](https://github.com/3esmit/lez-programs/pull/16) | **Client quote #12** has the least direct reuse across applications. Its quote types encode this AMM's reserves, LP supply, and settlement amounts. [PR #12](https://github.com/3esmit/lez-programs/pull/12) |
| Overall fit for this AMM | **Coordinator #16** combines shared implementation with the existing API and live calculation. It is the recommended default. [PR #16](https://github.com/3esmit/lez-programs/pull/16) | **Bounded policy #14** adds seven optional routes and an interpreter. The existing formulas still determine every accepted amount and price. It fits a requirement to check caller-supplied arithmetic. [PR #14](https://github.com/3esmit/lez-programs/pull/14) |

## Conditions behind the ranking

The efficiency counts come from tracing successful message paths with distinct public participants. The comparison has no execution-cost, fee, or latency benchmark. Guest tests ran in development mode. An acknowledgment, a larger request, or a stale quote can change the total cost. The checked Token approach therefore has a different result for each operation. [Checked AMM paths](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/src/checked.rs) · [Checked removal](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/src/remove.rs) · [Token acknowledgments](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/token/src/conditional.rs)

Public requests and balances remain visible under the public execution model. Fewer state replies alone do not establish stronger privacy. A comparison with private holdings would need a separate analysis of messages that cross the public boundary. [LEZ transactions](https://github.com/logos-blockchain/logos-execution-zone/blob/moudy/lez-books/docs/lez-guide/src/build/transactions.md)

The coordinator is an internal AMM module. Its code shares AMM-specific read and completion steps. The callback exposes a generic Token entry point that other programs can use for deposits. [Coordinator code](https://github.com/3esmit/lez-programs/blob/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744/programs/amm/src/coordinator.rs) · [Callback code](https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/token/src/atomic_transfer.rs)

## Compared revisions

Every branch provides the original 12 public AMM messages. The coverage column counts messages that use the alternative or have an optional route for it. All six PRs target `comparison/pr488-base` at `803b490b` and use the same LEZ runtime.

| PR | Pattern | Compared commit | Alternative coverage |
| --- | --- | --- | --- |
| [#11](https://github.com/3esmit/lez-programs/pull/11) | Exact PR #488 baseline | [`3e93f625`](https://github.com/3esmit/lez-programs/commit/3e93f62520f9cc606ed67b82b38b87519e3bd30c) | All 12 use the baseline |
| [#12](https://github.com/3esmit/lez-programs/pull/12) | Client quote | [`4bff44d6`](https://github.com/3esmit/lez-programs/commit/4bff44d61ca7682e402e3f65a71ba6379ca5bcce) | 4 of 12 |
| [#13](https://github.com/3esmit/lez-programs/pull/13) | Atomic deposit callback | [`ad002a96`](https://github.com/3esmit/lez-programs/commit/ad002a9678d721c3656a7b4ad52b12c180a5d70c) | 3 of 12 |
| [#14](https://github.com/3esmit/lez-programs/pull/14) | Bounded policy | [`df37f279`](https://github.com/3esmit/lez-programs/commit/df37f279b7a506a22274a78e33832d23dfa2e14b) | 7 of 12 |
| [#15](https://github.com/3esmit/lez-programs/pull/15) | Checked Token | [`c5f32b44`](https://github.com/3esmit/lez-programs/commit/c5f32b449e311c252fed361c0424f837d24afe5b) | 9 of 12 |
| [#16](https://github.com/3esmit/lez-programs/pull/16) | Shared coordinator | [`444d5788`](https://github.com/3esmit/lez-programs/commit/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744) | 9 of 12 |

Each PR lists the affected messages, the reason for each original route, and its validation results. The concrete examples connect these implementations to the payment and redemption patterns. [AMM concrete examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples#amm-implementations-in-the-fork) · [Token composition index](https://github.com/3esmit/lez-programs/wiki/Token-Composition)
