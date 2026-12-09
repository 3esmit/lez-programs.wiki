# Authority and privacy in the LEZ actor model

A private ballot can call a public tally. The tally must know which voting program sent the vote. The voter may want to hide their account. LEZ can satisfy both conditions by presenting a blinded sender address. The public call still reveals the vote. This example illustrates LEZ `v0.4.0-rc3` at `bafd07be`. [Sender presentation][presentation] · [Public proof output][disclosure]

## Four questions precede a public state change

| Question | Runtime evidence | Application decision |
| --- | --- | --- |
| Who sent the message? | `input.from` identifies the sender actor when the delivery has one. A private sender can present a blinded account address. | For an authenticated reply, check the full expected account and program against the sender that LEZ presents. |
| Can this invocation act for the receiving account? | `input.is_authorized` reflects applicable transaction credentials or grants for that account. | Check the required authority and the permitted operation. An account signature alone cannot establish separate consent for each nested payload. |
| Can this public actor participate? | The transaction declares a specific account and program pair. | Include each public actor whose immediate participation the operation requires. Declaration gives no right to spend. |
| Can LEZ admit this public account? | An existing account or valid admission evidence can establish eligibility. A matching program-derived address (PDA) seed can also admit the account on that delivery. | Provide the required evidence for a new account. An actor declaration alone cannot admit it. |

A directly authored root has no sender actor. A collected mailbox message also starts an execution, but it retains the original sender. A command that accepts only a directly authored, owner-authorized request must check both `input.from.is_none()` and `input.is_authorized`. For ordinary application messages, also enforce the command’s own rules. The runtime also creates a separate native fee entry with no sender and explicit payer authority. [Public participants][auth] · [Root construction][root] · [Admission check][admit] · [Native fee entry][fee-entry]

A program can grant authority over a PDA by attaching its seed to a synchronous call. The grant depends on the issuing program and the seed. It can reach synchronous descendants of that delivery. A separate sibling does not inherit it from that child. When LEZ promotes an asynchronous message, it clears inherited grants and attached seeds. Independent transaction credentials still apply. Use an instance-specific seed when a grant should cover only one account. [Grant calculation][grants] · [Delivery scheduling][schedule]

**Stable 0.4.0 and 0.4.1.** The rc3 account-wide credential described above became an explicit set of actor grants. `input.is_authorized()` checks whether `input.grants` contains the receiving account **and program**. A signer authorizes selected actors at the synchronous root. A synchronous caller can attach grants it holds, and matching PDA seeds can authorize the destination. Claims, asynchronous roots and promoted messages start without signer grants. In 0.4.1 the signature also binds the transaction to its zone. The caller still chooses which grants a child receives. [Stable handler contract](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L433-L451) · [Entry grants](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1097-L1159) · [Child delivery](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1477-L1528) · [Zone check](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/validated_state_diff/mod.rs)

## Follow a private ballot into a public tally

1. The ballot sends the tally a vote for proposal 7. It presents a blinded address for the voter’s private account.
2. The private execution records the crossing. The public replay runs the tally program. An observer sees the tally actor, the presented sender, the message bytes, and the disclosed grants and seeds.
3. Suppose the tally sends a reply to the private ballot in this transaction. The public replay checks the outgoing delivery against the boundary in the proof. A mismatch in that delivery yields `CrossMessageMismatch`. LEZ also requires replay to consume the entire boundary.
4. A public handler cannot use an inherited grant over a private account. The executor omits private grants from the public boundary. On reentry, private execution restores withheld grants only if the callback inherits authority from the original entry. [Boundary replay][boundary] · [Grant disclosure][filter] · [Grant restoration][restore]

**Stable 0.4.0 and 0.4.1, step 4.** A public root can hold a private signer's grant under its presented actor address and explicitly pass it in a call. A private caller presents the grants it attaches when it crosses into public execution. Public replay checks the actual delivery, including its grants, against the proven boundary. In the 0.4.1 swap the public pool passed the trader's grant to the private input holding to request the debit. [Root grants](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1122-L1159) · [Grant presentation](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L1316-L1359) · [Boundary check](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/execution_state.rs#L921-L944) · [Swap deliveries](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow)

The public tally can therefore learn the choice without learning the voter’s underlying account from the blinded address alone. Reusing an address links its appearances. A private counterparty that receives the keys and blinding factor for sealed delivery can identify the account. The public context lists declared actors and authorized public accounts. The proof output includes the validity window and, when applicable, fee information. [Address derivation][address] · [Public participants][auth] · [Public proof output][disclosure]

Release candidate 3 adds a `FeeOnly` witness for a regular private payer. This witness permits the native fee entry without giving ordinary application calls that account’s spending authority. When the proof supplies a fee fallback, its nullifier distinguishes the payer’s action within this transaction. [Witness key roles][keys] · [Fee authorization][fee-key] · [Fallback disclosure][fallback]

**LEZ 0.4.1 note recovery.** In 0.4.0 the private account note used the shared secret and the spent nullifier to derive its keystream. In 0.4.1 it uses the shared secret and the **post-state commitment**. Different resulting states therefore use different streams even if the same input note and random seed are used again. The fee-only fallback uses its own commitment and a separate encryption domain. The nullifier still identifies the spend. For an in-proof fee with a fallible public part, sequencer admission already required a fallback in stable 0.4.0. [0.4.0 note encryption](https://github.com/logos-blockchain/logos-execution-zone/blob/a255b42c0fc80d1cb219454a3a1f5ec3b5d92115/lee/state_machine/core/src/encryption/mod.rs) · [0.4.1 encryption and regression test](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/encryption/mod.rs) · [Fallback output](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/privacy_preserving_circuit/src/output.rs) · [0.4.0 fee admission](https://github.com/logos-blockchain/logos-execution-zone/blob/a255b42c0fc80d1cb219454a3a1f5ec3b5d92115/lez/sequencer/core/src/fees.rs)

## Decide what a later message may do

Consider an optional notice about the ballot result. If LEZ defers the notice, the recipient can collect it in a later private transaction. The earlier transaction can succeed without collection. [Clear publications][mailbox] · [Sealed publications][sealed]

| Sender | What reaches the chain on publication? | Condition |
| --- | --- | --- |
| Public actor | The sender, destination address, and message bytes are visible. | The address needs a recovery binding on chain or in the same privacy-preserving transaction. A plain public transaction cannot introduce the binding. |
| Private actor | The sender publishes a commitment and an encrypted note. An observer sees the ciphertext length. The proof inputs can specify a padding floor. | The sender seals the notice to the recipient. This path needs no public recovery binding. |

**Stable 0.4.0 and 0.4.1.** A private sender can also choose `Clear`. The sender, destination and body are then visible, and the destination needs a recovery binding already recorded or supplied in the transaction. `Sealed` remains available for a recipient with the necessary keys. The 0.4.1 account-note change above applies to updated account state and its fee fallback. The separate message publication and claim protocol carries over from 0.4.0. [Publication modes](https://github.com/logos-blockchain/logos-execution-zone/blob/a255b42c0fc80d1cb219454a3a1f5ec3b5d92115/lee/state_machine/core/src/circuit_io.rs#L323-L326) · [Settlement checks](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/src/validated_state_diff/mod.rs) · [What an observer sees](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Weak-Points)

At collection, LEZ checks membership and prevents a second collection of that publication with a nullifier. A regular private account can collect using its nullifying key. It can omit its spending key. Two distinct publications can still carry the same application request. The rc3 wallet selects the receiver without spending authority by default unless the account already has authorization in the request. [Collection evidence][collect] · [Nullifier checks][nullifier] · [Wallet receiver selection][wallet]

A durable notice needs a versioned message format. Its handler runs under the program deployed at collection time. Check the original sender, operation identifier, deadline, and current state. Define whether an obsolete notice can be consumed without effects. A later refusal cannot reverse the earlier transaction. [Asynchronous message contract][async]

Private handler events do not enter the public event stream. A protocol that needs a receipt must define how the receiving actor reports completion. [Private event policy][events]

The public AMM and Token fixtures establish behavior for their public accounts. Testing a hybrid protocol also requires proof and replay to agree on its crossings. Check a changed destination or payload, a withheld private grant, and a notice collected without spending authority. [rc3 replay tests][replay-tests] · [Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)

[presentation]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1406-L1428
[disclosure]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L485-L515
[auth]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L45-L69
[root]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1084-L1105
[admit]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1190-L1210
[fee-entry]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1120-L1144
[grants]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1431-L1469
[schedule]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1349-L1402
[boundary]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L910-L976
[filter]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1264-L1273

[restore]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L713-L744
[address]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/recovery.rs#L17-L77
[keys]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L302-L310
[fee-key]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L427-L440
[fallback]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L147-L177
[mailbox]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L559-L569
[sealed]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/sealing.rs#L15-L65
[collect]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/circuit_io.rs#L218-L249

[nullifier]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/src/validated_state_diff/mod.rs#L368-L388
[wallet]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2456-L2481
[async]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L324-L339
[events]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L748-L756
[replay-tests]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L2750-L2790
