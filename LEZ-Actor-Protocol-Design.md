# Design an actor protocol

This chapter applies the LEZ `v0.4.0-rc3` contract. The generic inventory example illustrates the design. The Token and AMM cases identify their own test revisions. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3)

Start with one operation that the caller can understand. For an inventory program, a request such as `ReserveStock(order, quantity)` gives the receiver enough information to check the change. Separate messages to set a quantity and submit the reservation would introduce an intermediate state that the protocol must protect.

## Give each message a role

| Role | What the receiver checks |
| --- | --- |
| Command | Check the operation, its limits, and the caller’s authority. Use the configured dependency when the request must reach a trusted implementation. |
| Internal message | Check the actor that LEZ presents and the current phase. A name such as `Internal` grants no access. |
| Reply | Keep the expected sender and reply type with the saved request. One outstanding read can use its phase for correlation. Independent outstanding reads need an explicit way to match replies. |
| Event | Use it for observation. If another actor must make a decision in this transaction, send it a message. |

Use one definition for each message format. An upgrade can encounter older stored state and older messages in a private mailbox. Preserve their meaning or define how the receiver handles each unsupported version. [Application protocols](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Application-Protocols) · [Schema and event rules](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Schemas-And-Events)

## Decide where to calculate

| Requirement | Suitable pattern | What the caller must accept |
| --- | --- | --- |
| The caller knows all amounts. Each authorized action can run without another actor’s reply. | Send the required actions in one transaction. Include each actor that must receive an immediate credit. | A direct payment can omit an intermediate deposit and refund. The event history then differs from a deposit workflow. |
| The result must use the state at execution. The caller accepts any result within limits. | Read from each state owner. Save a continuation before the first read. Calculate after the required replies arrive. | Each read and reply adds a delivery. The program must check the full sender and expected phase before using a reply. |
| The caller approves an exact plan and can request a new quote. | Let the client propose amounts. Let the application check the calculation. For supported Token commands, the state owner can compare and apply a change together. | A change to a required value can invalidate the plan. The new quote needs fresh approval. A plan checked by the consumer can still require read replies. |
| A receiving application must act during a deposit. | Use a transfer with an authenticated callback. Bind the receipt to the expected Token actor, destination, asset, and amount required by the operation. | The receiver and its required effects must complete in the same transaction. The generic Token callback needs a compatible Token deployment. |

The original fork examples use LEZ `616256b9`. The first two contracts use the existing Token interface there. A client quote also works with that interface when the consumer reads and checks the state. Checked commands move specific comparisons into an extended Token Program. [Token experiments](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [AMM case study](https://github.com/3esmit/lez-programs/wiki/LEZ-AMM-Case-Study)

## Decide what survives failure

A shared coordinator can reduce repeated code while each actor keeps its existing authority. A funded receipt changes the contract. Funding commits first. If settlement fails later, the caller has a funded operation to retry or cancel. Define who can recover the funds, when recovery can start, and how the program prevents a second claim.

An internal ledger makes a different promise. One application holds the assets and tracks what it owes each user. Users can receive an internal balance before they withdraw tokens. This fits a service that explicitly offers custody. It changes what a successful payment means to the recipient. [Receipt and ledger examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments)

A further proposal lets the user sign an intent with limits, a recipient, and an expiry. A separate solver can search for a plan. The executing program must match the plan to the intent, check spending authority, and prevent replay. The solver can learn the limits it receives. The intent alone gives no guarantee that the solver will find or submit a plan. [Intents and persistent rights](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research#3-intents-scripts-and-persistent-rights)

**LEZ 0.4.1.** A transaction signature already binds its signing zone. A program that accepts a separately signed intent still defines and checks that intent’s actor, amount, expiry and single-use rule. The runtime verifies the transaction signers against the head state’s zone. [Signed transaction digest](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/transaction_message.rs) · [Ledger authentication](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/validated_state_diff/mod.rs)

## Bound the work and test its order

Set limits on the number of actors, call depth, read rounds, and bytes the application saves between invocations. The public executor shares its cycle budget across the transitions of a transaction. [rc3 execution budget](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L104-L122) Repeatedly encoding a growing continuation can cost more than the individual replies suggest.

For a required callback, test a return to the actor before its external work finishes. Record the actor, sender, phase, delivery mode, and grant source in a local trace. A private payload can reveal more than the trace needs. [Execution cost and observability](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Performance-And-Observability)

## Apply the completion rule to a case

For a two-asset redemption, specify the caller’s outcome in one sentence. **Burn the authorized shares and credit both output holdings at or above the caller’s minimums in this transaction.**

| Point in the operation | What the protocol must establish |
| --- | --- |
| Before calculating | Which reserves and supply determine the payout? A vault balance can include an unsolicited donation. The application decides when that donation enters its recorded reserves. |
| Before burning shares | Does the holding authorize this burn? An authenticated supply reply identifies its source. It gives the caller no authority to spend shares. |
| Before reporting success | Did both required credits execute? An instruction to send assets or a message awaiting collection cannot establish that a recipient received them. |

Run the same three checks on a failure path. For example, make the last required effect fail after the first payout. Compare all application effects with the state before the request. Check fees and nonces separately. On rc3, a chargeable public failure can retain its fee and advance signer nonces. [rc3 public settlement](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L132-L191) For a two-transaction receipt, use the state *after funding* as the starting point for the settlement test. [Protocol validation](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Protocol-Validation) · [Worked examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples)

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
