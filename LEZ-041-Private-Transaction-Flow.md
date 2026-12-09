# A mixed transaction from wallet to block

A visit changes two counts. Before the wallet submits anything, it can predict the *request* the public counter will receive. The public counter’s starting value can wait until inclusion because the request always means “add one.”

```mermaid
sequenceDiagram
    participant W as Visitor wallet
    participant V as Private visitor actor
    participant S as LEZ sequencer
    participant C as Public counter actor
    W->>V: Authorize visit and name the public tally
    V-->>W: Updated private tally and empty increment message
    W->>W: Prove the private update and expected crossing
    W->>S: Submit proof, private actions, and public context
    S->>S: Verify proof and check current ledger
    S->>C: Deliver the proven increment
    C-->>S: Add one to the live tally
    S->>S: Check delivery and settle
    S-->>W: Transaction included in a block
    W->>W: Sync and decrypt the new tally
```

1. **Choose the actors.** The client selects the owned private visitor, the public tally, and the public payer’s native balance. The tally and payer are the same account here. Their program state and native balance serve different purposes.
2. **Authorize the private call.** The visitor’s handler reads its own tally, treats empty state as zero, and adds one. It sends one synchronous message to the public tally. *Synchronous* means delivery happens within this transaction.
3. **Predict and prove.** The wallet normally simulates both sides to find the messages that cross the privacy boundary and estimate public work. The proof covers the private execution and binds it to the expected crossing. Simulation does not reserve the public tally.
4. **Submit and verify.** The wallet submits the proof, private actions, public context, and expected deliveries. The sequencer checks the proof, signer authority and sequence numbers, validity window, program images, commitments, and nullifiers against the ledger.
5. **Execute the public side.** The sequencer delivers the increment at inclusion. The handler checks the sending program and empty payload, then adds one to its current tally. The actual boundary must match the proven deliveries in order and content. A mismatch fails execution at that delivery.
6. **Settle and read the result.** On success, the network records the state changes and charges the fee. The wallet synchronizes to the included block and decrypts its note. In LEZ block **10052**, each tally went from zero to one. The public account paid **5,232,000 native units**. The on-chain public tally went from absent to `0100000000000000`, the program’s eight-byte encoding of one.

The counter transaction ID is `0b36f88c750d38f7b35bb4ca919a9cf001dc77e79a6db83cf31090b6a0025fe7`.

## Follow the same machinery through a swap

```mermaid
flowchart TD
    A["Wallet selects two owned private holdings and fresh aliases"] --> B["Public pool request: spend 1 RTA, receive at least 0.9 RTB"]
    B --> C["Wallet predicts crossings and proves private token execution"]
    C --> D["Sequencer checks proof and executes pool against live reserves"]
    D --> E["Trade limit passes and all three crossings agree"]
    E --> F["Vaults and fee holding update and private output arrives"]
```

The private holdings had already been initialized, and the input holding had been funded in an earlier transaction. The client called the deployed pool’s existing `swap-exact-input` operation, using blinded aliases for both private holdings. The pool was the public root. The trader’s public account paid the network fee.

| Crossing in delivery order | Sender → receiver | What the message does |
| --- | --- | --- |
| 1. Public to private | Pool → trader’s RTA holding | Requests transfer of 1 RTA to the RTA vault, with the trader’s grant. |
| 2. Private to public | Trader’s RTA holding → RTA vault | Credits the vault with the input tokens. |
| 3. Public to private | RTB vault → trader’s RTB holding | Credits the private holding with the exact output. |

The pool’s instruction to its own RTB vault runs entirely on the public side, so it adds no boundary crossing. The token program can issue a credit asynchronously. The wallet can bring an eligible credit into the same transaction, as happened with this payout.

| What to look for in LEZ block 10083 | Recorded result |
| --- | --- |
| Pool | `2cTJR6vSF8e96bChz5UvhnsGo1Yu8YaUCGrhmXkwozbm` |
| Input / minimum output | 1 RTA / 0.9 RTB |
| Actual output | 0.969653552020704298 RTB, exactly 969,653,552,020,704,298 RTB base units |
| Settlement | Three boundary crossings, zero durable publications, zero recovery bindings |
| Network fee | 6,572,736 native units |
| Transaction ID | `6a1c4b646bf1fd24d5841b1e9c1c7dcf403236f2bc72fb5167fa2a79e0f7fa10` |

The output arrived in the trader’s private RTB holding in the same transaction. An observer could read the pool request, the amounts, and the changes to the public vaults. Neither private holding’s canonical ID appeared in the serialized transaction.

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · Actors and state](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-How-It-Works) | [Next · Zero-knowledge proof](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Zero-Knowledge-Proof)
