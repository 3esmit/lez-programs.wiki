# LEZ Actor Composition

This index collects the implementation studies. For the runtime model, authority rules, and rc3 test results, start with [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research).

How do programs on LEZ 0.4.x read another actor’s state, authorize a transfer, and settle several effects in one transaction? This index connects the AMM implementations, Token examples, and proposed SPEL and runtime changes.

## AMM actor flows

The public AMM uses messages to read reserves and LP supply before it settles a swap or liquidity change. Start with the original flow, then compare the five alternatives. Each pull request describes the AMM messages it covers and links to the implementation.

- [AMM comparison table](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison) compares efficiency, simplicity, privacy, portability, reuse, and overall fit.
- [Concrete AMM examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples#amm-implementations-in-the-fork) connect all six PRs to code, tests, and worked amounts.

| What to compare | Fork pull requests |
| --- | --- |
| How the AMM resumes after a reply | [Original flow from upstream PR #488](https://github.com/3esmit/lez-programs/pull/11) · [Shared coordinator](https://github.com/3esmit/lez-programs/pull/16) |
| Who checks a proposed calculation or balance | [Client quote](https://github.com/3esmit/lez-programs/pull/12) · [Bounded calculation policy](https://github.com/3esmit/lez-programs/pull/14) · [Checked Token commands](https://github.com/3esmit/lez-programs/pull/15) |
| How the AMM receives a funded deposit | [Atomic Token callback](https://github.com/3esmit/lez-programs/pull/13) |

## Token Composition

The original examples follow a payment with fixed amounts and a two-asset redemption. The redemption calculates its payouts from reserves and the current LP supply.

- [Worked examples and code](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples) show amounts, actor messages, and failure cases.
- [Token example catalog](https://github.com/3esmit/lez-programs/wiki/Token-Composition) lists the four comparison branches, ten original snapshots, and validation results.
- [Branch map](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches) identifies which examples use the existing Token Program and which need an extension.

## SPEL and runtime proposals

- [SPEL support for LEZ 0.4.x](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x) uses the six AMM pull requests to specify message encoding, actor planning, simulation, and guest helpers.
- [Composition alternatives](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research) compares ways to coordinate state reads and settlement.
- [LEZ runtime proposals](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals) describe extensions for scoped authority, temporary continuations, isolated policy execution, and authenticated reads.
