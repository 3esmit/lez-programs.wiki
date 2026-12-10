# Weak points and limits

## A private balance still leaves a public trail

In LEZ block **10083**, an observer could see which pool traded, when the trade landed, who paid the network fee, and how much the pool exchanged. Neither canonical private holding ID appeared in the serialized transaction. Those public facts can nevertheless help someone associate the trade with other activity.

| What is observable | Why it matters |
| --- | --- |
| Public root and context, program claims, validity window, public state changes, fees, and inclusion time | A distinctive pool, amount, or public fee payer can link activity even when the private actors use fresh aliases. |
| Boundary messages, including their order and payloads | A private root’s payload stays private only to the extent that the program keeps it off the boundary. Copying a real account ID into a message field exposes it even if the sender uses an alias. |
| Aliases and recovery bindings | Reusing an alias links operations that name it. A recovery binding publicly associates an address with an encrypted note. |
| Durable publications | Clear publication exposes the sender, destination, and body. A public handler emits clear durable messages. Settlement requires a recovery binding for the clear destination, either already recorded or supplied in the same transaction. Private execution can also seal a message body under the recipient’s keys. |
| Commitments, nullifiers, and encrypted notes | Observers see these records appear. The reference wallet pads ciphertext to at least 512 bytes. Larger ciphertexts reveal their length. |
| Private action slots | The reference wallet pads to seven private actions. LEZ allows eight, including message claims. The counter transaction’s seven slots cannot be read as a count of visits or people. |

## A favorable price can still fail

The trader set a minimum of **0.9 RTB**, and the proven synchronous delivery carried exactly **0.969653552020704298 RTB**. If live execution produced a different amount, the delivered bytes would differ. Even an amount above the minimum could therefore fail. A deferred payout handles a variable amount only if the program supports that flow. A chargeable execution failure can still incur the fee.

## Participation requires private evidence

A wallet can execute private actors only when it has their required witnesses. The test used separate wallets for the liquidity provider and the trader. The provider had already supplied public liquidity. Both private actors active in the swap belonged to the trader. This example establishes a trade against shared reserves with one owner’s private holdings. It provides no test of two independent owners jointly executing their private handlers.

A public party can publish a credit for later collection, but it cannot force a private recipient to collect it. Applications that need to know when the recipient’s private balance changes must account for that second transaction.

An expired entry can block later updates even when the queue has a cap. [Pending updates to a private account](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Async-Pending-Updates)

## Tool and test limits

- On 0.4.1, the generic wallet CLI program call is public. Its native transfer supports private accounts. For program calls with private actors, `spel` 0.8.1 supports the wallet proof path. The worked examples used wallet clients.
- A funded public payer still needs its native balance actor declared. The counter client initially returned `Can not pay for operation` because it had declared only the payer’s counter state. Adding the native balance view fixed fee pricing.
- The counter proves a valid increment under its program. That program allows repeat visits and establishes no unique-person count.
- Local development receipts exercised logic. Normal proofs were verified separately for the public **testnet** examples. The measurements describe those specific transactions on LEZ 0.4.1.

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · Properties of mixed transactions](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Properties) | [Next · The mixed_counter source](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Mixed-Counter-Code)
