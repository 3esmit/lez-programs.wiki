# Sources and design history

Two earlier studies investigated how one program can rely on a change made by another. They used different execution models. This page records the question each study asked and the evidence behind the later actor report. The current research uses LEZ `v0.4.0-rc3` at `bafd07be`. [Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research) · [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)

## Historical runtime evidence

The architecture report used runtime revision `616256b9`. The AMM case initially used program revision `bcb6fd84`. Those revisions remain useful for reproducing the following observations.

| Question | What the source shows |
| --- | --- |
| What state does a guest receive? | Each invocation receives the receiver’s state slot. The account and deployed program identify the slot. The response can replace its state or keep it. [Account storage and actor identity](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/account.rs#L126-L197) · [Guest input and response](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371-L455) |
| Can a reply see an earlier change? | Yes. The executor stages a response before scheduling its children. For example, a pool can save the expected reply sender. Its next invocation can read that saved value and check the reply. [Staging](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1176-L1240) · [AMM read handler](https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/amm/src/reads.rs) |
| How does the executor order messages? | It runs a synchronous child and its descendants before the next sibling. It places asynchronous messages selected for immediate delivery after the synchronous children of the same response. [Message scheduling](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1241-L1292) |
| What did the AMM test establish about the oracle? | The historical integration test used a recording oracle. That test could check message order and refusal. A later rc3-aligned AMM suite used the actual TWAP oracle and clock. [Historical oracle fixture](https://github.com/logos-blockchain/lez-programs/blob/bcb6fd84c54561b0be54c8f79b96fabfadfa000a/programs/integration_tests/mocks/src/oracle.rs) · [rc3 test evidence](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence) |

## Corrections and limits

The historical reports distinguish source inspection from a test run. Several qualifications affect how to use their examples.

- **Identity and authority.** A reply establishes the sender presented by LEZ. The receiver must also check which operations its caller can authorize. A private sender can use a blinded address. [Sender presentation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1296-L1317) · [Authorization calculation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321-L1359)
- **Deferred delivery.** The executor can select a message for publication. A later failure in that transaction can discard the publication. The recipient must still collect a committed message. An upgrade can occur before collection, so the recipient needs a rule for older message formats. [Historical message contract](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L324-L339)
- **Failure and time limits.** A chargeable public failure can advance signer nonces and charge a fee even when application effects roll back. A runtime validity window includes its start and excludes its end. An application can define a different deadline rule. [Charged public failure](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L117-L174) · [Validity window](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L588-L627)
- **LP supply.** An external burn can reduce the supply known by Token without updating the pool’s cached supply. The PR head examined later, `3e93f625`, already read the live supply before pricing liquidity. The example records the original finding and the fix at that head. [Historical finding and implemented fix](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Protocol-Roadmap#historical-lp-supply-finding-and-implemented-fix)

## Outcome-checked chained calls

An earlier study examined `ChainedCall` in LEZ `51f718d9`. It asked how a pool could accept a downstream asset program while enforcing a specific outcome. A swap provides a concrete requirement. The input holding must pay the agreed amount into the pool, and the output holding must receive the agreed payout. The study proposed four related changes.

1. Attach assertions to a downstream call. Specify a balance change, state hash, or other value that must hold before the caller’s change can commit.
2. Resume the caller with the state after the downstream operation. This would let the caller check the result.
3. Give a downstream program a limited grant for a specific operation. Define the scope, amount, and recipient.
4. Describe the interface and authority constraints in SPEL. Matching message formats would help a client construct the call. The runtime or program would still need to enforce the result.

These were design proposals for the older chained-call interface. In the actor study, a consumer can already check a reply, and the checked Token prototype can compare an expected balance before applying an effect. Runtime-wide authority limits remain a separate proposal. [Historical chained-call ABI](https://github.com/logos-blockchain/logos-execution-zone/blob/51f718d9fb7915ad870d8d421ba20a62b8e8392a/nssa/core/src/program.rs) · [Historical AMM swap](https://github.com/logos-blockchain/logos-execution-zone/blob/51f718d9fb7915ad870d8d421ba20a62b8e8392a/programs/amm/src/swap.rs) · [Checked Token prototype](https://github.com/3esmit/lez-programs/pull/15)

## Plan and apply design

Another design study divided an operation into two phases. In `Plan`, a program would receive account metadata and declare effects. In `Apply`, the program responsible for a state slot would receive that slot’s current data and apply its effect. A guard could check another slot through the program that owns it. The design also considered deferring public effects from private execution until settlement.

For a transfer, the plan could name the token definition once and pass it to two effects. Each holding’s owner would check the definition when applying its debit or credit. When you design an rc3 transaction, identify which participant owns each check and when the transaction can trust its result.

The rc3 guest contract uses `ReceiveInput` and `Response`. The executor stages the receiver’s response and schedules its messages. Use those interfaces when implementing an rc3 actor. [rc3 guest contract](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L469) · [rc3 message execution](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1305-L1403)
