# What the zero-knowledge proof guarantees

Suppose the network receives an empty “increment” message. By itself, that message says nothing about whether the visitor had permission or whether their private tally increased. The wallet supplies **one transaction proof for all participating private execution**. The sequencer can verify that the authorized program produced that message without seeing the tally. A swap with two private holdings and three crossings also carries one transaction proof.

## How the wallet proves the update

A **witness** is private information needed to establish a claim. For an existing private account, the wallet supplies the private state and evidence that its previous commitment belongs to the recorded set identified by a commitment root. Initialization uses a different witness. Possessing evidence about an account and having permission to spend from it are separate conditions.

The **circuit** is the computation whose rules the proof enforces. On LEZ 0.4.1, it runs the private execution engine and checks the private guest programs’ state transitions using RISC Zero assumptions. These are verified claims about guest execution that the circuit relies on. The circuit commits a **journal**, the public result bound to the proof. It includes the public context and the proven execution. Public actor state is absent from the circuit input.

| Question | What the proof establishes | What the sequencer still checks |
| --- | --- | --- |
| Where could the private update start? | Membership of the previous commitment for an existing account, or the initialization conditions for a new one. | The claimed commitment root is acceptable, new commitments are fresh, and nullifiers have not already been used. |
| Which code acted, with whose authority? | The participating private handlers executed under the claimed program images and applicable grants. Each resulting private transition follows that code. | Program-image claims, transaction authorizations, signer sequence numbers, and the validity window. |
| What did the execution produce? | The proof binds the private actions to the execution, including each updated account’s new commitment, encrypted note, and nullifier for the consumed state. The public context and ordered boundary are bound to the same proof. | Public handlers execute against current public state. Each actual boundary delivery must match its proven position and contents. |

The boundary records direction, sender and receiver actors, exact message bytes, grants, seeds, and where a nested call’s deliveries end. This is why the counter can leave its payload empty, yet a change to a single byte in the swap’s synchronous payout can invalidate that delivery. The public result comes from executing the public program at inclusion. A valid private proof alone cannot guarantee inclusion or a particular live price.

## What was checked in practice

The local counter integration test used development receipts to exercise execution and settlement. The separate testnet transaction in block **10052** carried a **223,047-byte** proof that verified locally with development mode disabled. The transaction contained one crossing and seven private actions after wallet padding. The single visit explains both tally changes. The seven action slots do not count seven visitors.

Across the run, five transactions had independently verified private proofs: the visit, initialization of each of the two token holdings, funding of the input holding, and the swap. Each proof belongs to its own transaction. [LEZ 0.4.1 privacy circuit](https://github.com/logos-blockchain/logos-execution-zone/tree/347821138182b9daf09b5a8472ef003d959f51b2/lee/privacy_preserving_circuit)

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · Transaction flow](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow) | [Next · Privacy across systems](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Comparisons)
