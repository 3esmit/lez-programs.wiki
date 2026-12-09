# Actors and state in a mixed transaction

An LEZ **actor** pairs an account ID with a program account ID. One account can hold separate state for different programs. A **handler** is the program code that runs when its actor receives a message. It reads its own previous state and can update it and send messages. The actor called first is the **root**. The counter uses a private root. The swap uses the public pool as its root.

## Where each version of the state goes

Follow one update to an existing private account. The wallet needs its previous state and evidence that the corresponding commitment belongs to a set recorded by the network. A new private account uses initialization evidence instead.

```mermaid
flowchart TD
    W["Previous state in the wallet"] --> E["Private handler executes"]
    M["Evidence for the previous commitment"] --> P
    E --> P["Proof of the update and its boundary messages"]
    P --> S["Sequencer verifies and runs public handlers"]
    L["Current public state at inclusion"] --> S
    S --> N["Accepted private update: nullifier, new commitment, encrypted note"]
    S --> U["Updated public actor state"]
    N --> R["Wallet syncs and reads the new private state"]
```

The old commitment remains in the record. The nullifier lets the sequencer reject a second attempt to consume the same version. Anyone can read the public result. A wallet with the necessary viewing information can also decrypt its new note.

## Who takes part in the swap?

An **automated market maker (AMM)** is a program that quotes exchanges using token reserves. A **liquidity provider** supplies assets to a pool and receives a share. The **trader** exchanges one asset for the other. Here the pool and its vaults are public, and the trader’s two token holdings are private. The wallet prepares the private token updates. The numbered arrows show the three messages that cross between private and public actors, in delivery order. The other arrows show participants and their roles.

```mermaid
flowchart TD
    W["Trader wallet"] --> I["Private account: RTA input holding"]
    W --> O["Private account: RTB output holding"]
    W -->|submits proof and public request| S["LEZ sequencer"]
    F["Trader public account: fee signer"] -->|authorizes fee| S
    S -->|executes at inclusion| P["Public AMM pool"]
    P -->|1. Request transfer of 1 RTA| I
    I -->|2. Credit input| A["Public RTA vault"]
    P -->|request payout| B["Public RTB vault"]
    B -->|3. Credit exact output| O
    A -->|pay protocol share in RTA| H["Public protocol fee holding"]
    P --> T["Public TWAP oracle tick"]
    C["Public clock actor"] -->|supplies time| T
```

| Participant | Responsibility |
| --- | --- |
| Wallet and private token actors | The wallet supplies private evidence for both holdings. One token actor spends RTA under the trader’s authority. The other receives RTB. |
| Public fee signer and sequencer | The signer authorizes payment from its native balance. The sequencer checks the proof and the transaction, runs the public work, and settles the result. |
| Pool, vaults, and fee holding | The AMM pool tracks reserves and applies the trade’s limits. The two vaults hold the actual tokens under the token program. The fee holding receives the protocol’s share of the swap fee. |
| Oracle and clock | A **time-weighted average price (TWAP)** weights prices by how long they applied. The swap updated the public tick, a price observation with a time. Publishing a price over an observation window was a separate operation in the run. |

An **authorization grant** gives a handler permission to act for a specified actor. A root signer authorizes specific actors. A nested call receives only grants passed by its sender or authority derived from a valid program seed. In the counter, the visitor grants permission to update the private tally. The public tally checks that the request came from another actor running the same program.

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · Private transaction basics](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Basics) | [Next · Transaction flow](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow)
