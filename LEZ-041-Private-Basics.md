# Private transaction basics

Imagine a visitor keeping a personal visit count while a venue displays its total visits. Both counts must go up on each visit. Publishing everyone’s running count would let the venue count visits, but it would also reveal how often each visitor returned. The LEZ example keeps the personal tally in the visitor’s wallet and sends the venue a request to increment its own tally.

A **blockchain** records accepted transactions in ordered groups called blocks. A **transaction** requests a change. **State** is the data that survives the change, such as a balance or a tally. A **wallet** manages the account information and authority needed to request changes. Here, privacy concerns what an observer can learn from the ledger, even when they can see that a transaction happened.

## Two ways to keep an account

| | Public account | Private account |
| --- | --- | --- |
| Where can the state be read? | The network exposes the account’s program state. Anyone can read the public tally. | The wallet can read the account contents. The network records cryptographic evidence of the state. |
| Who runs the update? | The sequencer, the component that processes transactions for inclusion in a block. | The wallet runs the participating private program and produces a proof for the sequencer. |
| What can an observer inspect? | The public actor, its state change, and its public messages. | Commitments, encrypted notes, and markers for consumed state. Messages sent to public actors are visible. |

A **commitment** binds the wallet to a particular version of the account while hiding its contents. An **encrypted note** carries the new state in a form the receiving wallet can decrypt. When the wallet uses an existing version, a **nullifier** marks that version as spent. The network can detect a repeated nullifier without publishing the account’s tally.

A **zero-knowledge proof** lets someone check a statement about hidden data without seeing the data used to prove it. In the visit example, the statement is that an authorized call ran the counter program correctly and produced the specified increment request. The verifier can check that statement without learning the visitor’s previous or next count from the proof.

## Three pictures to keep in mind

| Analogy | Picture the visit | Where the analogy stops |
| --- | --- | --- |
| **caixa mágica (magic box)** | The private account is a box the wallet can open, read, and update according to the program. | The ledger has no publicly labeled box whose contents can be followed over time. It records commitments to versions of the account. |
| **bilhete selado (sealed note)** | After the visit, the wallet finds the note addressed to it during synchronization, decrypts it, and reads the new tally. | Sealing protects the contents. Observers still see a note appear and can measure its ciphertext length. |
| **recibo invisível (invisible receipt)** | The venue can check that the visitor followed the rule without opening the box. | The proof itself is visible and verifiable. The hidden part is the private input. Anything the program puts in a public message can be read. |

The **privacy boundary** is where a message passes between private and public execution. A **mixed transaction** changes state on both sides. In the visit, the public program already knows how to add one. The request can therefore have an empty payload, meaning zero bytes of message content. Observers still see that the request was delivered.

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Next · Actors and state](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-How-It-Works)
