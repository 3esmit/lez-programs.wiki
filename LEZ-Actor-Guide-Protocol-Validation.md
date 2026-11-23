# Protocol validation

[Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Validation and references](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide#validation-and-references) · [Scope and version](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Overview#scope-and-version)

A LEZ test suite should check protocol semantics as well as business logic. The matrix applies to coordinators, resource ledgers, statistics actors, and other actor protocols.

| Category | Case | Property to prove |
|---|---|---|
| Identity | Reply from the same account, wrong program | Rejected |
| Identity | Reply from the same program, wrong account | Rejected |
| Identity | Root author sends `StateReply` bytes | Does not become a legitimate actor sender |
| Auth | Correct sender without receiver authority when required | Rejected |
| Auth | Correct authority, wrong sender program | Rejected |
| PDA | Seed from another workflow | Does not authorize the current buffer |
| PDA | Seed from the same namespace but another role | Does not authorize |
| PDA | Grant used by a sibling outside the intended subtree | Does not leak |
| Reentrancy | External callback during `Settling` | The default guard rejects it. If the protocol permits a specific acknowledgment, test its exact sender and phase. |
| Reentrancy | Legitimate self `Complete` | Restores state |
| Reentrancy | Forged external `Complete` | Rejected |
| Ordering | A emits synchronous B and D. B emits synchronous C. | C's subtree completes before D. |
| Ordering | One response sends a synchronous final check and an asynchronous credit. | The synchronous check runs first. The ledger must dispatch the required credit in an earlier synchronous subtree. |
| Atomicity | Ledger resource decrease fails | Coordinator/statistics/other application resource effects revert |
| Atomicity | A required credit takes the deferred route. | The final same-transaction acknowledgment check fails. All application changes revert. |
| Atomicity | Statistics actor fails after staged resource movements | All application effects revert |
| Continuation | Out-of-order reply | Rejected |
| Continuation | Duplicate reply | Rejected after the stage advances |
| Continuation | Correct reply with invalid bytes | Rejected without state corruption |
| Authoritative total | Participant reduces allocation weight outside Coordinator | Does not create exploitable divergence in the cached total |
| Recorded allocation | Direct addition of buffer resources | Does not change allocation results until `ReconcileInventory`, if those are the semantics |
| Arithmetic | `u64::MAX`, zero, overhead/output-limit boundaries | Checked arithmetic |
| Deadline | `now <`, `==`, `>` deadline | Exact inclusive/exclusive rule |
| Public actor set | Omit a required synchronous actor | Transaction rejected |
| Public/private | Altered private→public boundary | Proof/replay rejected |
| Public/private | Altered public→private destination | `CrossMessageMismatch` |
| Public/private | Private authority attempts to leak into a public subtree | Does not become a public grant |
| Async | Delayed V1 delivered after a program upgrade | V1 still decodes or is rejected safely |
| Async | Expired message | Consumed/discarded according to policy |
| Async | Distinct publications repeat an application request | Idempotent behavior when required |
| Versioning | Accidental enum reorder | CI detects ABI diff |
| IDL | Generated schema differs from the committed artifact | CI fails |
| Deployment | Deployment address ≠ ImageID | Routing/auth remains correct |
| Cost | Worst-case batch operation | Cycles/bytes/calls below budget |
| Fuzz | Arbitrary Borsh bytes per state/sender class | No improper dispatch path |
| Property | Resource-product `x*y`, overhead, and proportional-allocation invariants | Invariants preserved across sequences |
| Differential | Old implementation vs. actor implementation | Equivalent allocation outputs where expected |
| Collected provenance | Use a stored message as the root, or claim messages before the root. | Each delivery carries its recorded sender. Claims run in order before the root subtree. The optional private fee transfer follows that subtree. |
| Async authority | Promote an async delivery after a PDA-authorized call | PDA grants are absent. Independent credentials retain their meaning. |
| Admission | Promote an asynchronous delivery to a declared public actor at a fresh account. Supply no valid admission path. | Execution raises `UnadmittedPublicActor`. The declared actor cannot use deferred publication as a fallback. |
| Fees and nonces | An included public action fails in a chargeable way. | The application effects revert. The fee remains chargeable and signer nonces advance. |
| Private fee fallback | A chargeable public part of a privacy-preserving transaction fails. | With a valid proven fallback, check the payer-only private effects and fee crossing. Without a fallback, expect an error. |
| Private identity | Use an agreed blinded sender presentation | Authentication preserves the protocol's pseudonym rules. |
| Privacy | Emit an event from a private handler | It does not appear as a public program event. |
| Publication | Public sender targets an address without a recovery binding | Publication cannot settle as a valid bound delivery. |
| Collection | Attempt to consume the same stored publication twice | The message nullifier prevents successful repeated consumption. |

An application suite should also explicitly cover these protocol behaviors:

- Reply authentication.
- Callbacks during settlement.
- Resource mutation authorization.
- Actor omission.
- Dependency failure/rollback.
- Namespaces.
- Deployment addresses distinct from ImageIDs.
- Protection of locked baseline allocation weights.
- Deadlines.

The coverage plan should include private/hybrid execution, mailbox/version upgrades, authoritative-total reconciliation, and property/fuzz tests of state-machine transitions.

## Related pages

- [Transaction execution and failure](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Execution-And-Atomicity)
- [Sender, authority, declaration, and admission](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Authorization)
- [Hybrid and deferred message examples](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Hybrid-And-Deferred-Examples)

---

[Previous: Capabilities and remaining gaps](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-Capabilities-And-Gaps) · [Guide index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide) · [Next: References](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Guide-References)
