# Mixed private transactions on LEZ 0.4.1

How can a public counter record a visit without publishing the visitor’s personal tally? On the Logos Execution Zone (LEZ), a wallet can update a private account and prove that it followed the counter program. The public counter needs only an instruction to add one. The network checks the proof and processes the instruction together in one **mixed transaction**.

This guide follows two transactions on **LEZ 0.4.1**, on the **Logos Blockchain 0.4.2 public testnet**. The visit landed in LEZ block **10052**. In block **10083**, a trader spent **1 RTA** from a private holding and received **0.969653552020704298 RTB** in another private holding through a public automated market maker (AMM). RTA and RTB are the two test tokens. Anyone could see the amounts exchanged.

## Reading order

| Step | Page | Question it answers |
| --- | --- | --- |
| 1 | [Private transaction basics](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Basics) | What can a network verify when it cannot read an account? |
| 2 | [Actors and state](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-How-It-Works) | Who holds the data, runs the programs, and checks the result? |
| 3 | [Transaction flow](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow) | How does a visit or a swap go from a wallet into a block? |
| 4 | [Zero-knowledge proof](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Zero-Knowledge-Proof) | What does the proof establish, and what must still pass at inclusion? |
| 5 | [Privacy across systems](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Comparisons) | What can an observer see on Ethereum, Uniswap, Tornado Cash, Zcash, and LEZ? |
| 6 | [Properties of mixed transactions](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Properties) | Which private rules can produce public effects? |
| 7 | [Weak points and limits](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Weak-Points) | What can leak, fail, or require a later transaction? |
| 8 | [The mixed_counter source](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Mixed-Counter-Code) | Where do the guest, wallet client, and integration test implement the visit? |
| 9 | [Pending updates to a private account](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Async-Pending-Updates) | How can producers post updates while the owner is offline, and who can reclaim them? |
| 10 | [Pull requests and code status](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Pull-Requests) | Which code was proposed, and which deployed program did the swap use? |

The counter example is [pull request #17](https://github.com/3esmit/lez-programs/pull/17), from `research/private-mixed-example-20261208` into `refactor/lez-v0.4.x`. For the swap, a client called the existing AMM. Comparing `programs/amm` on the research branch with base commit `73b901ef` shows no difference. No AMM pull request was opened because there were no AMM changes.

[Next · Private transaction basics](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Basics)
