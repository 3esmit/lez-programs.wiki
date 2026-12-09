# What mixed transactions make possible

## A private rule can produce a public effect

The counter illustrates the property in its smallest form. In a fully public implementation that stores both tallies in readable state, anyone can query the visitor’s count. In the mixed implementation, the wallet proves that the visitor authorized the call and that the private program incremented the personal tally. The public handler sees the sender’s blinded address and an increment request with an empty payload. A single successful transaction records both effects. The program counts repeat visits as well as first visits.

## Private holdings can trade against shared liquidity

The trader spent from one private token holding, changed public pool reserves, and received into another private token holding in the same transaction. The swap did not require a temporary public holding for the trader to receive the output and then move it back into private state. The public vaults remain available for anyone to inspect. A blinded alias lets the pool address each holding without naming its canonical ID. An alias represents an account and has no separate balance or key.

## Public state can move between proving and inclusion

On LEZ 0.2.4, verification reconstructed public pre-states from the chain. A reserve change could give the verifier a different starting point from the one used to prepare the trade. On 0.4.1, the sequencer executes the public handler at inclusion. Whether a pending call can tolerate a state change depends on what crosses the boundary.

| Call | What can change while it waits? | Condition at inclusion |
| --- | --- | --- |
| Visit with an empty increment message | The public count can increase because other visits land first. | The public handler can still take its current tally and add one. The delivery must match the proven request. |
| Swap with synchronous private output | Reserves can move after the wallet predicts the payout. | The trade must meet its minimum output **and** every boundary message must match. A different exact payout changes the message bytes, even if the price improves. |
| Program designed to defer a variable payout | The actual public payout can be determined at inclusion within the program’s limits. | The program publishes a durable credit. The recipient can collect it in a later transaction with its own proof. |

A **durable credit** is a message recorded for later collection. It lets a program settle a variable amount without requiring the recipient’s private handler to consume it immediately. When the wallet claims the message, it proves membership in the publication log and supplies a message nullifier to prevent a second claim. Collection is a separate step under the recipient’s control. The swap in block 10083 received its output synchronously and created no durable credit.

LEZ includes a separate live-payout fixture for changing public custody balances and a minimum-output failure. It illustrates deferred payout independently of the AMM test. [LEZ 0.4.1 payout tests](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/integration_tests/tests/async_payouts.rs)

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · Privacy across systems](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Comparisons) | [Next · Weak points and limits](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Weak-Points)
