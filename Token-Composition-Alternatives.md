# Token composition alternatives in LEZ 0.4

> **Version scope.** This comparison uses the program interfaces on LEZ `616256b9`. For the guarantees available in `v0.4.0-rc3`, see the release-specific research. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) · [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)

The in-depth research is in [deeper-alternatives.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research), with additional proposals, primary sources and pseudocode. [Token example catalog](https://github.com/3esmit/lez-programs/wiki/Token-Composition) separates implemented code from research. [map of published branches](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches) brings together the examples with unchanged Token and identifies independent callback extensions, conditional commands and batch/permissions.

The choice depends on what facts the protocol needs to obtain before deciding and what authority may be available during each call. `Pending` and `Settling` are application patterns. `staged` describes provisional effects on runtime; a `Pending` state may be staged in the same transaction.

This analysis uses LEZ `616256b9c9efd2c28d4f7683b7b5d2348df7314e` and the base `lez-programs` `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`. [Base manifest](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/Cargo.toml).

## What can be done in the current runtime

| Alternative | Changes | When it helps | Main limit |
| --- | --- | --- | --- |
| Coordinator with typed commands | Consumer programme | Several mandatory operations at a root | Continuations remain necessary when a response determines the next step |
| Direct distribution | Consumer programme and construction of the application | Known amounts and destinations | Custody, events and minimum balance differ from deposit followed by return |
| Prefunded vault | Consumer programme and two transactions | Run without broad credentials of the main wallet | Later failure does not undo previous deposit; requires recovery |
| Cooperative external policy | Consumer programme and policy actor | Separate calculation of the application of the effects | There is no purity imposed by runtime; control authority available |
| Continuation Library | Library/SDK and consumer | Reduce repeat phase code and authentication | Does not delete status, correlation or reentrancy rules |
| Batch typed on the Token | Token Program | Independent effects on a holding | Synchronous and asynchronous have their own order; it does not equal arbitrary script |
| Limited permission in Token | Token and consumer program | Delegate quantity, destination and specific operations | Delegated transaction must omit broad credential and equivalent source grants |
| Transfer with mandatory callback | Token and consumer program | Deliver authenticated facts about receipt | Callback does not automatically provide other reserves or current supply |

Executable examples are in [Additional index](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples). The two initial implementations are in [comparison](https://github.com/3esmit/lez-programs/wiki/Token-Callback-and-Continuations).

## Direct distribution and safe

If the decision is already known, the operation can transfer 60 and burn 10 in the wallet, keeping 30 of the budget of 100. The final balance matches the vault example, but there was no gross deposit of 100 or refund event. The wallet needs 70, while a gross deposit requires 100.

The transaction has a root; a small coordinator produces typed commands. An arbitrary list of commands provided by the client is not automatically a secure protocol. The coordinator validates what he accepts and which accounts he uses.

A vault funded in another transaction allows you to execute without the main wallet credential. Funding and execution in the same transaction do not guarantee this separation: the initial credential remains available to the descendants. The vault needs limits, recovery destination and consumption rules.

PDA Grants depend on the program that issues them. A library can mount the request; a separate coordinating program does not start to control the PDAs of another deployment by knowing the seeds. [SyncMessage and PDA](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs), [authorisation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321).

## Typed Batch and permissions

A batch can check balance and sum before producing independent effects. It should not forward arbitrary bytes to `Internal`: Token trusts that these messages were only issued by its own code after preserving the invariants. Furthermore, synchronous supply reduction precedes asynchronous credits promoted from the same response regardless of the textual order of a list. [Token Dispatch](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/lib.rs), [transfer](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/transfer.rs), [burning](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/programs/token/src/burn.rs).

A quantitative permission may be Token's state: owner approves full actor, destination, accumulated budget, operations, time frame and consumer identification. Token validates and consumes before it takes effect. Separate approval and execution avoid including the broad source credentials during the execution of the module. If this accreditation or equivalent grant is present, the module may use the normal transfer, which verifies `is_authorized`.

A permission signed off-chain would be another variant, but requires real cryptographic verification, domain, nonce, term and link to deployment. It is not enough to add fields with these names. An updateable deployment can also change the code of an already approved spender.

## Calculation, responses and status

Do not read state just to repeat a condition that Token already checks, if the protocol does not need this value to decide. When the calculation depends on the value, reading and continuation are required. `StateReply` authenticates its origin by the sender of the message, but its payload does not contain a request identifier. The consumer must check account and program, expected phase, asset and applicable conditions. [ReceiveInput and StateReply](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371).

A continuation library can centralize these checks. Context returned in messages requires integrity, authentication and correct consumption; returning bytes from the client does not turn them into authority. Cache is only safe for configuration whose immutability is actually established.

A normal external policy can write its own state and send messages. The cooperative example validates the result and does not pass it vault grants or main wallet credential. This reduces available authority, but is not a pure runtime mode. Compiling a calculation library, communicating with an actor and execute code in a sandbox are three distinct contracts.

The additional proportional redemption queries reserves and current supply. External share burns change the denominator; deposits in the reserves change the numerators. A receipt notification does not replace these reads. PR 488 also distributes reading, calculation and settlement between modules, with dependencies that an isolated hook does not eliminate. [PR 488](https://github.com/logos-blockchain/lez-programs/pull/488), [source examined](https://github.com/logos-blockchain/lez-programs/tree/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm).

## Which requires a new guarantee of runtime

Four proposals are detailed in [runtime-proposals.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals):

1. Immediate delivery with explicit removal of inherited credentials and grants.
2. Temporary application context with authenticated frames and returns.
3. External evaluation with purity and resources imposed by runtime.
4. Read sets authenticated, linked to the point of execution and to private proof.

The native token helper `custody_transfer` builds a call with seed; does not automatically implement a generic allowance. The upstream example `flash_swap_initiator` shows reading, external call, and later verification, including pending context. It is a test reference, not a production module without continuation. [Native Token](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/native_token.rs#L105), [flash test swap](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/test_methods/guest/src/bin/flash_swap_initiator.rs).

## How to compare results

Compare available authorization, read or disclosed data, atomicity border, delayed effects, reentrancy, replay and code updates. Compare the same initial states when the contract is equivalent; register custody differences and minimum balance when it is not.

No benchmark has been performed. Less phases or lines show no lower cost of proof or higher performance. Tests in development mode exercise guests, but do not validate the security of actual proofs. Application rollback can preserve fees and nonce. Public support does not imply private support or aliases.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
