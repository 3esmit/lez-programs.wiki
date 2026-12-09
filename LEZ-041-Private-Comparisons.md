# What an observer can see across systems

These comparisons describe the **general behavior of each system for the operation named**. Ethereum here means an ordinary public ETH transfer, Uniswap means a public v2 pool swap, Tornado Cash means a Classic fixed-denomination pool, and Zcash means a fully shielded transfer. The LEZ row is the mixed swap observed in block 10083.

## Follow the funds

Read each row of the diagram from left to right. The arrows show the path of value. The labels tell you which parts an observer can read.

```mermaid
flowchart LR
    E["Ethereum: public sender"] -->|visible ETH amount| ER["Public recipient"]
    U["Uniswap v2: public token input"] --> UP["Public pair and reserves"] --> UO["Public token output"]
    T["Tornado Cash: public deposit"] --> TP["Pool of equal deposits"] --> TO["Public withdrawal with a proof"]
    Z["Zcash: shielded sender"] -->|shielded amount| ZO["Shielded recipient"]
    L["LEZ: private RTA holding"] --> LP["Public pool and swap amounts"] --> LO["Private RTB holding"]
```

| Operation | What can someone inspecting the ledger learn? | How it compares with LEZ |
| --- | --- | --- |
| Public Ethereum transfer | The sender address, recipient address, and ETH value are public. An address can be tracked even when its owner’s name is unknown. [Ethereum transactions](https://ethereum.org/en/developers/docs/transactions/) | A LEZ private account can update its state without publishing a readable balance under its canonical ID. Its messages to public actors are still visible. |
| Uniswap v2 swap | Traders exchange tokens against a public pair contract. Liquidity providers deposit reserves and receive pool shares. Reserve updates and the amounts in and out of a swap are observable. [Uniswap v2 pools](https://developers.uniswap.org/docs/protocols/v2/concepts/pools) · [Pair contract and swap event](https://github.com/Uniswap/v2-core/blob/master/contracts/UniswapV2Pair.sol) | The LEZ pool and vaults were also public. The trader could spend from a private holding and receive directly into another one. |
| Tornado Cash Classic withdrawal | A public deposit enters a pool for a fixed amount. A later proof authorizes a public withdrawal without specifying which deposit funded it. [Tornado Cash Classic](https://github.com/tornadocash/tornado-core/blob/master/README.md) | Tornado Cash protects the deposit-to-withdrawal link. LEZ can prove a program-specific state change and a message to a public actor. Counting a visit requires neither a deposit nor a withdrawal. |
| Zcash fully shielded transfer | In an ordinary shielded-to-shielded payment, the sending and receiving addresses and the amount are hidden. The transaction fee is public. [Zcash addresses and value pools](https://zcash.readthedocs.io/en/latest/rtd_pages/addresses.html) | The LEZ swap also kept the canonical private IDs out of the transaction. Its public pool request and boundary messages disclosed the trade amounts. |

For the LEZ visit, an observer can tell that the public count increased. For the LEZ swap, the observer can also tell how many tokens changed hands. Both transactions use a private proof. The difference comes from the information each public program needs to do its work.

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · Zero-knowledge proof](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Zero-Knowledge-Proof) | [Next · Properties of mixed transactions](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Properties)
