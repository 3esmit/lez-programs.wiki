# Proposals for runtime for composition between programs

> **Version scope.** The four proposals address gaps identified at LEZ `616256b9`. For `v0.4.0-rc3`, distinguish the private payer’s fee-only permission from general restrictions on application calls. [rc3 runtime baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) · [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)

This document contains the four initial proposals. [in-depth survey](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research) adds native scripts, consumable resources, post-conditions and recoverable failure of subtrees.

These proposals describe guarantees that LEZ could offer directly. They have not been implemented. All types and methods in the code blocks below are pseudocode of a proposed API, not APIs available.

Base: `lez-programs` on `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`, which fixes LEZ on `616256b9c9efd2c28d4f7683b7b5d2348df7314e`. [Manifesto](https://github.com/logos-blockchain/lez-programs/blob/4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01/Cargo.toml).

Quantitative permissions in Token, message coordination, calculation libraries, and cooperative external policies can be implemented today. They do not depend on the extensions below. See [alternatives](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Alternatives) and [examples implemented](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Examples) examples. The published code is organized in the [four example branches](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches); all use LEZ unchanged. Runtime proposals of this document remain unimplemented.

## Current contract

`ReceiveInput` informs receiver, presented sender, `is_authorized`, its own state and the message. `Response` can change state, send messages and events and restrict expiration windows. `StateReply` contains only state. Each reply is another invocation, no return to the previous Rust stack. [Current ABI](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L371).

The executor applies the provisional state before going through the messages in depth. Synchronous messages precede the asynchronous promoted of the same response. The promotion removes inherited grants but preserves transaction credentials. Public and private paths need to agree on these rules. [Executor](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1176).

**Stable 0.4.0 and 0.4.1.** The contract above describes the research pin. Stable `SyncMessage` already lets a Token caller attach only selected actor grants on a required delivery. An asynchronous credit promoted into the transaction carries none. Read the credential-mask proposal below against that older baseline. Token's own acknowledgment and amount checks remain application decisions. [Synchronous messages](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L346-L381) · [Grant attachment and promotion](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528) · [Updated callback example](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements#example--require-a-callback-while-limiting-its-authority)

## 1. Immediate delivery with restricted authority

Separate delivery, inherited grants and available credentials allows you to require a callback to execute now without granting you the broad authority of the transaction.

```rust
// PROPOSAL: non-existent types and methods.
enum Propagation { PreserveParentScope, Drop }

ResponseV2::keep_state().effect(ImmediateCall {
    to: receiver,
    message: receipt,
    inherited_grants: Propagation::Drop,
    transaction_credentials: Propagation::Drop,
    explicit_pda_seeds: vec![],
});
```

The recipient remains another actor. He does not receive direct access to the state of Token. Missing declared actor, witness or mandatory evidence causes failure; there is no durable publication as an alternative to execution.

`Delivery::inherits_entry_authorizations` is not a credentials mask. Participates in the replacement of hidden private grants at the border. `authorize` consults the account credentials separately. Reuse this field as “remove signature” would give a false guarantee. [Border](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L679), [authorisation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L1321).

necessary changes:

- ABI V2 in `program/mod.rs`: immediate effect and propagation policy.
- `Delivery`, its builders and `Executor::authorize`: effective scope by delivery, applied before combining credentials and grants.
- `process_actor_message`, `deliver`, `disclose` and `cross_message`: scheduling immediate and preservation of scope when crossing the border.
- `BoundaryStep`, `PredictedCrossMessages` and public/private modes: compare the proven policy and prevent replacement of removed grants.

The scope can only decrease as the tree descends. A descendant, including a legacy guest using `send_sync`, does not recover the removed credentials. New PDA grants from the issuer itself are distinct from inherited grants. Attenuation does not need to prohibit that own authority; total isolation would require another contract.

The call does not create witnesses, does not disclose private accounts and does not change promotion indexes implicitly. The first format can use a separate effect from the current list of promotions. Selective lists of credentials stay for an extension that preserves private identities; `PreserveParentScope` and `Drop` are enough for the first version.

Minimum tests: credential removed at first delivery and in the descendants; missing grants after private → public → private; absent witness without durable message; rejected policy tampering; rollback after failure; preserved V1 deliveries. Quantity and destination limits remain Token rules.

## 2. Transaction-local continuations

Temporary frames can save context without saving it in the persistent state. This changes where the context stays; it does not eliminate its need. The model continues using full invocations without suspending the memory of zkVM.

```rust
// PROPOSAL: non-existent types and methods.
ResponseV2::keep_state().call_with_continuation(
    CallSpec {
        to: token_actor,
        message: transfer,
        authority: restricted_scope,
        completion: Completion::RequireReturnAfterImmediateSubtree,
        allow_durable_descendants: false,
    },
    ResumeSpec {
        selector: ResumeAt::AfterTransfer,
        local_data: encode(operation_context),
        reentry: ReentryPolicy::RejectWhileSuspended,
    },
);
// Other invocation, created exclusively by the executor:
ReceiveInputV2::Resume {
    frame_id, selector, local_data, returned_data, current_actor_state,
};
```

A frame links full owner, recipient invocation, selector and completion condition. Return is a dedicated ABI effect, consumable once. Your identifier does not need to be secret: the authority arises from the active frame, not from knowing its bytes. Ordinary messages, duplicate returns, from another invocation or from another transaction cannot complete it.

Required changes: `ReceiveInputV2` and `ResponseV2`; table and frame budget in `Executor`; completion and resuming items in `WorkItem`; opening and consumption in `run` / `process_actor_message`; frame checks open in `Mode::finish`; corresponding records in `BoundaryStep`, proven circuit inputs and Journals. Continuations `WholeContinuation`, `PrivateContinuation`, `PublicContinuation` and `WorkItem::Resume` control the crossing of the executor are not ready for applications. [Current Continuations](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L319).

The first version should reject reentrancy while the owner is suspended and reject durable descendants in mandatory completion operations. Complete an immediate subtree does not confirm deliberately delayed effects. Mandatory frames open at the end cause failure; depth limits, quantity and bytes avoid unlimited context. Failure discards all frames.

Resumption restores the owner’s saved scope, never authority chosen by the recipient. Private context remains inside the proof; exposed commitments need to hide low entropy values, not just apply a simple hash.

A V1 program can only offer technical conclusion of the subtree; the adaptation does not invent data return. `StateReply` legacy continues ordinary message. Returns with value require ABI V2 or adapter with explicit contract.

Minimum tests: correlation between simultaneous frames, false/duplicated return, replay between transactions, nested order, reentrancy, private context absent from the public journal, context tampering, incomplete frame and exceeded budget.

## 3. Isolated policy assessment

A cooperative policy can already be another actor. The proposed extension ensures that an external module receives only explicit data and produces only results, without status, messages, events or credentials.

```rust
// PROPOSAL: non-existent types and methods.
PolicyEvaluation {
    module: ModuleRef { deployment: policy_program, expected_image: policy_image },
    input: encode(PolicyInput { asset, received_amount, configured_limits }),
    resources: PolicyLimits {
        max_input_bytes, max_output_bytes, max_cycles, max_memory_pages,
    },
    resume: ResumeAt::ValidatePolicyPlan,
}
struct PolicyResult {
    evaluation_id: EvaluationId,
    input_commitment: Commitment,
    output: Vec<u8>,
}
```

A compiled library or a limited interpreter implemented as a program are also current alternatives. This proposal is a generic guarantee of runtime for compatible modules. The first version does not allow nested evaluations. Output with prohibited effects should be rejected, not silently discarded.

Necessary changes: ABI of evaluation in `program/mod.rs`; scheduling and correlation in the executor; own operation in `ExecutionEnvironment`; execution with budget in `PublicBackend` and `Program`; own journal in `Simulator`, `Prover` and `PrivateBackend`; deployment and ImageID claims linked to input, output, limits and context used. Deployment and ImageID are not interchangeable. [Identity](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/program/mod.rs#L516), [public implementation](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/program/mod.rs).

The caller still checks the asset, limits, destinations and value conservation. Isolation does not demonstrate that the module's economic rule is correct.

In the current private path, the proof authenticates `Transition`, but not a limit of cycles per evaluation in this contract. The simulator uses `Cycles::MAX` for private invocation. A `gas_used` declared by the module does not resolve this. [Simulator](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/privacy_preserving_transaction/circuit/mod.rs#L213), [private verifier](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/privacy_preserving_circuit/src/private_backend.rs#L56).

The private mode needs authenticated metering outside the module control: for example, verified interpreter that counts steps and memory limit, or another verifiable resource claim. Limiting only the local prover process is not a rule verifiable by the validators. A first version can enable only public evaluation, explaining this restriction.

Minimum tests: prohibited effects, missing credential despite signature at the root, altered input/output, incorrect deployment or image, exchange of results between assessments, resource limits, invalid economic plan and code upgrade. In private mode, adulterating alleged consumption should fail.

## 4. Authenticated Provisional State Reads

`TransitionView::staged_state` exists in the interface between executor and backend. Ordinary guests receive `ReceiveInput`; the loader uses a special path with the view. Exposing reads to ordinary programs requires expanding the contract. [View](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/execution_state.rs#L183), [public backend](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/public_backend.rs#L61).

```rust
// PROPOSAL: non-existent types and methods.
CallSpecV2 {
    to: protocol_actor,
    message: operation,
    reads: vec![ReadSpec::actor(reserve_a), ReadSpec::actor(reserve_b),
                ReadSpec::actor(share_definition)],
}
// Executor injects values from the same logical point before invocation:
AuthenticatedRead { actor, state: staged_state, stamp: runtime_read_stamp }

// When applying a decision after other calls:
ResponseV2::set_state(next_state)
    .require_unchanged(saved_read_stamps)
    .effect(required_transfer);
```

The set must represent a single logical point, after the previous effects and before the invocation. The program confers the expected actors; the client cannot replace reserves with convenient accounts. Each actor includes account and program. Read does not grant write authority.

Stamps link execution, actor and revision. If the contract needs to detect a write followed by returning to the same bytes, a hash of the content is not enough: write revision is required, including for writing of the same value. `require_unchanged` checks the dependency before applying the answer. Another option is to reread and recalculate; none of these options creates a permanent lock.

Required changes: statements in `RootCall` /calls V2; reads in inputs and `TransitionV2`; revision in `AccountEntry` / `stage`; collection in view; admission and preconditions in the executor; simulation and private verification; registration of public dependencies in `BoundaryStep`, `ProvenExecution` and `PublicPart`.

For a private invocation to read public state, proof must commit to the dependency, and public settlement must rebuild the value at the same point of execution. A snapshot supplied by the prover is not authority. Checking only an old state or the final state allows decisions on incorrect data.

Private reads can initially reuse `PrivateWitness`, but the current contract consumes the predecessor and generates its successor. This is not reading without nullifier or commitment renewal. A read-only witness requires an additional freshness mechanism: membership in a historical root does not demonstrate that the state is still available. [Witness](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/core/src/circuit_io.rs#L229), [Private actions](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/privacy_preserving_circuit/src/output.rs#L49).

The first version should reject direct reading of private state by public guest. Explicit disclosure continues a separate protocol. Preserve blinded aliases without publishing its canonical resolution. Require quantity limits and bytes before excessive allocations.

Minimum tests: reading after writing, consistency of the set, incorrect actors, undeclared reads, tampering by the prover, invalidation after callback, change and return to the same bytes, stamping of another execution, privacy, aliases, consumed predecessor, absence of implicit authorization and limits.

## Evidence, compatibility and activation

The four proposals require equivalent rules in public executor and private circuit. The common points are `core/src/program/mod.rs`, `core/src/execution_state.rs`, `core/src/circuit_io.rs`, the simulator/prover, `privacy_preserving_circuit/src/{private_backend,main,output}.rs` and `validated_state_diff/{mod,public_backend}.rs`.

Today the circuit checks `Transition` Journals; aggregate proof links public context and proven execution. New bytes require corresponding circuit and version selection, not only fields added by the prover. [Verification](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/privacy_preserving_transaction/circuit/mod.rs#L49).

Use explicit ABI V2, preserving bytes V1. Add fields to current Borsh structures breaks the contract. Define envelopes, signature domains and versioned journals. Layout and current hashes have fixed tests. [Public transaction](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/public_transaction/message.rs).

Identify the ABI of each deployment with authenticated metadata. An option is a new header format and loader messages that declare the ABI by changing `ProgramHeader`, `get_program_via`, `ProgramImageWitness` and the commitment to immutable mirror. Immutable V1 headers remain intact; adoption requires compatible deployment. Ever-published V1 messages remain consumable. Temporary frames never become durable messages. [Loader](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lez/programs/program_loader/core/src/lib.rs).

Before activating, compare `WholeExecution` with `PrivatePart` + `PublicPart` in the same streams; scope, return, read and claim tampering testing. Includes V1/V2 serialization, old messages, mixed cases with aliases, exceeded resources and late failures. New cryptographic contracts need real proof; development mode is not enough.

Application rollback does not promise rollback of fees or nonces. Current settlement can preserve nonce charge and advance after action failure. [Failures Charged](https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/lee/state_machine/src/validated_state_diff/mod.rs#L115).

Open decisions: ABI and versioned format; reentrancy and completion of frames; verifiable measurement of private policy; initial private reading support with consumables. Immediate delivery with attenuation is the most delimited initial proposal. None is required to execute current local examples.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
