# Final review — 2026-11-14

> **Version scope.** This review covers the original program revisions on LEZ `616256b9`. For later rc3 checks, use the evidence table. [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

Six independent worktrees were reviewed against the common baseline
`4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`. Both reviewers inspected tracked
changes and scoped untracked files. Final source deltas were reviewed again
before handoff. Exact commits and validation are in
[new-alternatives-validation.json](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes).

## Standards

No actionable findings, including the final deltas.

Reviewed authenticated reply identities, spend authorization, PDA grants,
continuation completion, checked-transfer acknowledgements, bounded policy
execution, ledger liabilities versus reserves, receipt consumption, cancellation,
expiry and rollback assertions. LEZ dependency revisions remain unchanged.

The conditional validation helpers preserve their assertions; public dispatch
returns `Response::keep_state()`. Integration helpers reject a temporary
`CheckedTransfer` as a completed holding. Generated IDL matches the appended
messages and state. Receipt cleanup preserves behavior. New expiry tests cover
rejection beyond 60,000 ms, rollback, and acceptance at the exact bound.

Read-only source and test review; the reviewer did not execute builds. Parent
validation separately completed the recorded gates.

## Spec

No actionable findings, including the final deltas.

Both examples exist in every alternative. Default payment preserves
`100 = 60 + 10 + 30`; default redemption preserves proportional outputs and
user minimums, with authenticated state or explicit conditional checks.
Reviewed authorization, settlement guards, stale-plan rejection, rollback,
retained ledger claims and receipt consumption/recovery.

The coordinator is an embedded library. Receipt custody is funded in an earlier
transaction, with one active receipt per processor. Ledger reserves exclude
outstanding user claims. These differences and the recovery limits are explicit
in the comparison. Documentation makes no benchmark or production-privacy claim.

Read-only source and test review; no test execution performed by this reviewer.

Standards: 0 findings, no outstanding actionable issue. Spec: 0 findings, no outstanding actionable issue.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
