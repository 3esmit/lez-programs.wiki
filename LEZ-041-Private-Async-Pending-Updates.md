# Pending updates to a private account

Three producers can post updates while the account owner is offline. Each post changes a public queue. The private tally changes only when the owner processes a batch and the sequencer accepts the transaction. The `private_inbox` example uses positive counter deltas. [Example program][readme] · [Example pull request](https://github.com/3esmit/lez-programs/pull/18)

## What LEZ 0.4.1 does

A **commitment** identifies a version of the whole private account without publishing its contents. For an existing account, the owner supplies its previous state and a path in the commitment tree. A new account can start from a fixed empty state. A **nullifier** lets the sequencer reject reuse of the previous version. The new encrypted note lets the wallet recover the next state. [Account witness][witness] · [Circuit output][output] · [Wallet recovery][recovery]

The sequencer sees the root, nullifier, new commitment, encrypted note and messages that cross the public boundary. The private handler sees its own actor state in plaintext. The proof does not contain the public queue state. The sequencer reads that state at inclusion. [Proof journal][journal] · [Public settlement][live]

A handler receives its own actor state, a message, the sender and any grants. A grant identifies an actor whose authority the call can use. A public handler cannot write another account's private state. In the same transaction, a private handler can accept a credit if the prover supplies the required witness. A nullifying witness can suffice for a credit. The inbox requires the owner's authorization for processing. [Handler input][input] · [Root grants][grants] · [Native credit handler][native] · [Inbox guest][guest]

LEZ also supports **durable messages**. A program can publish a message for later collection. A clear publication exposes the sender, destination and body. It needs a recovery binding for the destination. Private execution can also seal a message. Later, a claim proves message membership and spends a nullifier for that publication. In v0.4.1, delivery of the claim carries no spending grant. The owner chooses which publications to claim. The inbox uses a public queue to enforce order, deadlines and producer reclaim. [Private mailbox guide](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Private-Mailbox) · [Publication checks][publish] · [Clear and sealed messages][seal] · [Message claims][claim] · [Claim authority test][claim-auth]

## How a batch settles

1. The owner chooses an opening and gives producers the resulting **recipient tag**. The tag identifies a public program-derived account (PDA). Each producer signs a separate append. The first append creates the queue without an owner transaction. [Tag and queue derivation][types] · [Guest][guest]
2. The wallet reads the queue. It selects the oldest one or two entries and adds their deltas. It supplies their sequence numbers and total to the private root. Select a blinded sender address to hide the canonical private ID in the public message. [Integration test][tests] · [Sender presentation][presentation]
3. The private root checks its grant and derives the tag from its account ID and the opening. It adds the total to its private tally. Its message to the queue contains the sequence numbers and the total. The opening stays in the private root. [Guest][guest]
4. The wallet sends a transaction with the proof from the RISC Zero receipt. The proof binds the private transition to the exact message that crosses into public execution. The sequencer checks the proof, program image, commitment root and nullifier. [Privacy circuit][circuit] · [Receipt verifier][verify] · [Settlement][settle]
5. The sequencer runs the public handler against the live queue. The handler checks each sequence number, the sum and the expiry. On success, settlement records the private commitment and removes the selected entries together. The block receipt reports success and the fee. [Guest][guest] · [Public settlement][live] · [Block receipt][block]

```mermaid
sequenceDiagram
    participant A as Producer A
    participant B as Producer B
    participant Q as Public queue
    participant O as Owner wallet
    participant Z as Private circuit
    participant S as Sequencer
    A->>Q: Append signed delta
    B->>Q: Append signed delta
    O->>Q: Read pending entries
    Q-->>O: Oldest entries and deadlines
    O->>Z: Authorize and process the selected batch
    Z-->>O: Receipt for the private transition
    O->>S: Submit transaction with proof
    S->>S: Verify proof and check root and nullifier
    S->>Q: Run the proven request against the live queue
    Q-->>S: Return the shorter queue and validity window
    S->>S: Check inclusion block and record both changes
```

The test posts 2 and 3, then proves a batch with total 5. Two producers append 5 and 7 before settlement. The first two entries still match. The first batch sets the private tally to 5. The second sets it to 17. A repeated proof fails the ledger checks. A new request for the first two entries fails the queue check. [Two-batch test][tests]

## What the public queue stores

| Field or rule | Meaning |
| --- | --- |
| Recipient tag | The PDA seed is `owner_id.blinded(&opening)`. Anyone with the tag can locate the same queue. |
| `next_sequence` | The queue assigns this number on append, then increments it. It keeps the cursor when the queue becomes empty. |
| `pending` | Each entry stores `sequence`, `producer`, `delta` and `expires_at`. Reclaim checks the same producer address. The vector length gives the pending count, including expired entries. |
| Head and cap | The head is the first remaining sequence, or `next_sequence` when empty. Four entries fill one tag's queue. |
| Batch | One or two sequence numbers must match the complete selected prefix in order. Reclaim can leave gaps between sequence numbers. |
| Expiry | An append for block `B` can settle only in `B`. Processing must settle before `B + 16`. The producer can reclaim from `B + 16`. |

The handler input has no block height. The guest returns a validity window for the sequencer to check at inclusion. A missed append needs a new target block. An expired entry stays in the queue. Processing removes the selected rows and advances the head. Reclaim removes one row and preserves the order of the remaining rows. The public transaction records which operation removed the entry. [Queue types and limits][types] · [Guest][guest] · [LEZ validity windows][window]

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Processed: Owner processes before expiry
    Pending --> Expired: Block reaches expiry
    Expired --> Reclaimed: Producer reclaims
    Processed --> [*]
    Reclaimed --> [*]
```

## If the owner never processes the queue

| Effect | Consequence |
| --- | --- |
| Private state | An append gives the owner a pending delta. The private tally keeps its last settled value. Producers cannot force collection. |
| Capacity and griefing | Without a cap, each post would increase an abandoned queue. Here, four abandoned entries block new posts to that tag. A producer can occupy all four slots. Other queues keep their own capacity. All transactions still use shared network resources. |
| An expired head | A later entry cannot pass it. Its producer can reclaim it without the owner. If that producer also disappears, the head can block the queue indefinitely. |
| Storage and privacy | The cap bounds current rows per tag. It does not bound the number of tags or the public transaction history. The tag links posts, producers, amounts, expiry blocks and batch times. A known starting tally and all processed deltas can reveal the final tally. |
| Value | Reclaim removes a counter delta. A design that accepts tokens into escrow also needs a refund path. Otherwise the tokens can remain locked. |

Each append, process and reclaim needs a transaction. Its authorized fee payer covers the network fee. A separate payer can sponsor the owner. LEZ prices execution and serialized transaction bytes. The fee formula contains no recurring rent per queue row. Removing a row reduces live state. The public transaction history still records the operation. [Fee calculation][fees] · [Fee settlement][fee-settle] · [Inbox guest][guest]

The example implements a per-tag cap, immediate removal after processing, and producer-only reclaim after expiry. A deposit or an entry fee could raise the cost of spam. A deposit also ties up funds and needs a refund rule. A third-party sweep could free expired slots when the producer is absent. A sweeper needs a reason to pay the transaction fee. These are possible extensions. [Implemented operations][guest]

## Read the code

1. Read `Request`, `Batch`, `Entry` and `Inbox`. Follow `queue_actor` from the tag to the public address. [Wire types and state][types]
2. Read `root` and `receive`. The root authorizes the request. The queue accepts calls from the same program with its PDA grant. [Guest routing][guest]
3. Follow `append`, `consume` and `reclaim`. Compare the upper bound for processing with the lower bound for reclaim. [Queue handlers][guest]
4. Read the integration tests. `PrivateAccount::settle` checks the expected tally against an actual commitment. The tests also exercise an altered total, a non-owner, an expired proof and a full queue. [Inbox tests][tests] · [Private test harness][harness]

All four inbox tests passed locally with normal RISC Zero proving. They also passed with development receipts. The tests submit to `V03State` at chosen block heights. They do not measure network fees or testnet inclusion time. [Test setup][tests] · [Proof submission][harness]

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · The mixed_counter source](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Mixed-Counter-Code) | [Next · Pull requests and code status](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Pull-Requests)

[readme]: https://github.com/3esmit/lez-programs/blob/research/private-async-pending-20261210/programs/private_inbox/README.md
[types]: https://github.com/3esmit/lez-programs/blob/research/private-async-pending-20261210/programs/private_inbox/core/src/lib.rs
[guest]: https://github.com/3esmit/lez-programs/blob/research/private-async-pending-20261210/programs/private_inbox/methods/guest/src/bin/private_inbox.rs
[tests]: https://github.com/3esmit/lez-programs/blob/research/private-async-pending-20261210/programs/integration_tests/tests/private_inbox.rs
[harness]: https://github.com/3esmit/lez-programs/blob/research/private-async-pending-20261210/programs/integration_tests/src/private.rs
[witness]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/circuit_io.rs#L343-L467
[output]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/privacy_preserving_circuit/src/output.rs#L253-L292
[journal]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/circuit_io.rs#L515-L559
[recovery]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/storage/key_chain.rs#L497
[input]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L433-L456
[grants]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1125
[native]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/native_token.rs#L67
[publish]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/validated_state_diff/mod.rs#L599
[seal]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/sealing.rs
[claim]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/circuit_io.rs#L250-L280
[claim-auth]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/lib.rs#L5142
[presentation]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1372
[circuit]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/privacy_preserving_circuit/src/main.rs#L87
[verify]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/privacy_preserving_transaction/circuit/mod.rs#L59-L81
[settle]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/validated_state_diff/mod.rs#L348-L443
[live]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/validated_state_diff/mod.rs#L612-L647
[block]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/common/src/block.rs#L68
[window]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L597-L625
[fees]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/programs/fee/core/src/assess.rs#L12-L47
[fee-settle]: https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/chain_state/src/apply.rs#L410
