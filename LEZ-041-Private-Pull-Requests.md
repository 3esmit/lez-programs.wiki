# Pull requests and code status

## The counter example

[Pull request #17](https://github.com/3esmit/lez-programs/pull/17) proposes the `mixed_counter` guest, wallet client, and integration test. GitHub listed it as **open on December 9, 2026**.

| Reference | Value |
| --- | --- |
| Source branch | `research/private-mixed-example-20261208` |
| Target branch | `refactor/lez-v0.4.x` |
| Research branch base commit | `73b901efa04129614f659b60445b2a787d6b6e6a` |
| Tested revision | `4f49a4e14e17d23d3799a855342a49e0dce29bce` |
| Runtime and test network | LEZ 0.4.1 on Logos Blockchain 0.4.2 public testnet |

The guest unit test checked an increment from 41 to 42. The local integration test checked two authorized visits followed by an unauthorized attempt. The public testnet accepted the normal proof for the visit in LEZ block 10052. [Read the three source files and test explanation](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Mixed-Counter-Code).

The `private_inbox` example extends the track with a public queue and owner-proven batches. [Example and pull request](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Async-Pending-Updates)

## Why there is no AMM pull request

The private swap was a **client operation against the existing deployed AMM**. Comparing `programs/amm` on `research/private-mixed-example-20261208` with its base commit `73b901ef` shows no difference. No AMM pull request was opened because there were no AMM changes. [AMM source at the base commit](https://github.com/3esmit/lez-programs/tree/73b901efa04129614f659b60445b2a787d6b6e6a/programs/amm)

The swap client selected the trader’s private token actors, derived fresh blinded aliases, and used `spel` to encode the existing AMM interface’s `swap-exact-input` message. It selected the public pool as root, declared the vaults, fee holding, oracle tick, clock, and payer’s native balance, loaded the deployed program binaries, and called the wallet’s `send_privacy_preserving_tx` path. The sequencer accepted the swap in LEZ block 10083. [See the exact input, output, and transaction ID](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow).

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · The mixed_counter source](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Mixed-Counter-Code)
