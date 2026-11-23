# Six alternatives implemented only in the programs

> **Version scope.** The six program implementations and guest test counts below use LEZ `616256b9`. The rc3 research distinguishes native executor checks from guest integration tests. [Token experiments on rc3](https://github.com/3esmit/lez-programs/wiki/LEZ-Token-Experiments) · [Evidence by revision](https://github.com/3esmit/lez-programs/wiki/LEZ-Research-Evidence)

The six alternatives were originally implemented in separate snapshots and are now available in the reorganized branches of the fork `3esmit/lez-programs`. Five use unchanged Token and share `examples/token-composition` in different folders. Conditional commands stay in `examples/token-conditional-commands`, which branches from the shared base and keeps all of its examples running.

The original base remains `4c0b8c7dbe7a3b4ad2e33ab08f16299ed0e0fe01`, from `refactor/lez-v0.4.x`; LEZ remains fixed to `616256b9c9efd2c28d4f7683b7b5d2348df7314e`. No alternative modifies the LEZ repository or runtime. Among these six alternatives, only conditional commands change Token.

Status:Reorganized branches validated and published on 16/11/2026. See [current branches, folders, commits and totals](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Branches). The six `feat/token-*` snapshots, validated on 14/11/2026, are also published without changes; their original evidence is in [original record](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes).

The [Token example catalog](https://github.com/3esmit/lez-programs/wiki/Token-Composition) also includes callback, original continuations, composition, redemption, and batch/permissions.

See the [concrete examples and code](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples) for diagrams with test amounts and failure cases.

See the [AMM comparison table](https://github.com/3esmit/lez-programs/wiki/AMM-Alternatives-Comparison) for the five alternatives and their scope. The [concrete AMM examples](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Concrete-Examples#amm-implementations-in-the-fork) link all six fork PRs and their code.

## Contract of the two examples

In payment, the user starts with 1,000 tokens. The operation receives 100, pays 60 to the payee, burns 10 and returns 30 to the user. The default external result is: user 930, beneficiary 60, vault 0 and supply 990.

In the redemption, the reserves start with 1,000 units of A and 2,000 of B. The supply of shares is 1,000. The user redeems 100 shares and receives 100 A and 200 B. The standard calculation of each output is `floor(cotas * reserva / supply)`, with verified arithmetic and minimums defined by the user. A donation of 500 A changes the first output to 150 A. An external burn of 100 shares changes the outputs to 111 A and 222 B. The cases are tested separately.

This redemption does not include issuing shares, proportional deposits or swaps. It isolates the problem of obtaining authenticated state, calculating and settling effects on different actors. Examples use public accounts and real guests in development mode. They do not constitute validation of production proofs, positive private flows or performance.

## Code for comparison

Each approach uses its own folder and unique names of crate, guest and test target. Within each folder, `src/payment.rs` and `src/redemption.rs` preserve both entry points for comparison. The links below open the reorganized code.

| Alternative | Current Branch | Folder | Payment | Redemption | Shared implementation |
| --- | --- | --- | --- | --- | --- |
| Validated plan for consumers | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | `candidate_plans` | [payment.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/candidate_plans/src/payment.rs) | [redemption.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/candidate_plans/src/redemption.rs) | Validation and continuation in the consumer |
| Conditional commands | [examples/token-conditional-commands](https://github.com/3esmit/lez-programs/tree/examples/token-conditional-commands) | `conditional_commands` | [payment.rs](https://github.com/3esmit/lez-programs/blob/examples/token-conditional-commands/programs/token/examples/conditional_commands/src/payment.rs) | [redemption.rs](https://github.com/3esmit/lez-programs/blob/examples/token-conditional-commands/programs/token/examples/conditional_commands/src/redemption.rs) | [Token commands](https://github.com/3esmit/lez-programs/blob/examples/token-conditional-commands/programs/token/src/conditional.rs) |
| Limited policy | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | `bounded_policy` | [payment.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/bounded_policy/src/payment.rs) | [redemption.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/bounded_policy/src/redemption.rs) | [Interpreter](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/bounded_policy/src/policy.rs) |
| Reusable Coordinator | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | `script_coordinator` | [payment.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/script_coordinator/src/payment.rs) | [redemption.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/script_coordinator/src/redemption.rs) | [Continues](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/script_coordinator/src/coordinator.rs) |
| Internal Ledger | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | `internal_ledger` | [payment.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/internal_ledger/src/payment.rs) | [redemption.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/internal_ledger/src/redemption.rs) | [Ledger](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/internal_ledger/src/ledger.rs), [Coordination](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/internal_ledger/src/coordinator.rs) |
| Receipts per operation | [examples/token-composition](https://github.com/3esmit/lez-programs/tree/examples/token-composition) | `operation_receipts` | [payment.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/operation_receipts/src/payment.rs) | [redemption.rs](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/operation_receipts/src/redemption.rs) | [Receipts](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/operation_receipts/src/receipts.rs), [Coordination](https://github.com/3esmit/lez-programs/blob/examples/token-composition/programs/token/examples/operation_receipts/src/coordinator.rs) |

## 1. Plan proposed by the client, validated in the consumer

The client includes expected values and outputs proposed in the operation. The program consults Token and authenticates each response by the full account/program pair. Then compares the received state with the plan and checks the formula. Only then issues transfers and burns. Final reads check the mandatory effects before completion.

```mermaid
sequenceDiagram
    participant C as Client
    participant P as Consumer
    participant T as Token Actors
    C->>P: Request + proposed plan
    P->>T: Authenticated queries
    T->>P: Current state
    P->>P: Compare plan and check calculation
    P->>T: Transfers and burns
    P->>T: Check Results
    P->>P: Finish
```

In payment, the plan includes expected balances and refund. In redemption, it includes reserves, supply and exits. If an external donation or burn occurs after quotation, the old plan fails. A new quotation can run.

Advantage: keeps the current Token and separates proposal from validation. Cost: still requires reads, `Pending` and final checks.This prototype validates the proposal and also checks the formula in the consumer; it does not demonstrate elimination of the calculation or performance gain.

## 2. Plan with conditional commands in Token

The consumer checks the proposed calculation and sends typed commands to Token. `TransferChecked` compares the definition and expected balance in the actor who debits. `BurnChecked` checks the authorized holding and conditions the supply reduction in the corresponding definition. A later failure also reverses the previous debit within the transaction.

Each transfer uses a temporary state `CheckedTransfer`. The recipient applies the credit and sends an authenticated confirmation. The sender requires this confirmation before closing the operation. Delayed credit does not satisfy the contract. `AssertHolding` and `AssertSupply` check the final results.

```mermaid
sequenceDiagram
    participant P as Consumer
    participant S as Sender Token
    participant D as Recipient token
    P->>S: TransferChecked(expected balance, value, destination)
    S->>S: Authorize, compare and debit
    S->>D: Credit
    D->>D: Apply Credit
    D->>S: Confirm Credit
    S->>S: Require confirmation and termination
    P->>P: Complete after all effects and guards
```

Advantage: the consumer does not need callbacks `ReadState` or store the balances received. Payment or redemption rules are out of Token. Cost: requires new version of Token, new types and updated IDL. The context does not disappear: there is temporary state in Token and `Settling` in the consumer. Changes in expected balances, including recipients, may require new quotation even when the economic goal would still be possible.

Conditions are local to each actor. They do not create a global snapshot. The example uses a known sequence of calls to configured Token, without arbitrary callbacks between checks and effects. The total amount of calls, cycles and bytes of proof still needs to be measured.

## 3. Limited calculation module in the consumer

The owner sets up a policy at program startup. This policy is a list of arithmetic operations, with up to 64 instructions, stack up to 16 values and up to 3 outputs. It has no loops, access to the state or sending messages. The consumer provides authenticated entries and executes typed effects.

Payment provides budget and requested amounts; the core checks the payment and burning limits and requires value conservation. The redemption provides shares, reserves and supply; the core requires positive outputs, within reserves and at least the user’s minimums. The default policy calculates proportional redemption.

Advantage: allows you to vary the calculation without changing Token or runtime. The limited list of operations makes explicit what the module can do. Cost: adds an interpreter and maintains queries and continuations. The policy approved by the owner defines the economic rule; the core limits do not make any policy proportional or economically fair. The user cannot replace the policy in each request. This module is interpreted within the consumer, it is not external code with free access to Token.

## 4. Reusable Coordinator

The two examples assemble typed scripts with reading, arithmetic, checking, transferring and burning steps. A common machine holds position, registers and expected response. Upon receiving an authenticated response, the script advances. After an effect, a message sent by the actor himself resumes the execution. A final guard requires immediate completion of the entire script.

Advantage: centralizes the continuation mechanics. The code of each example is concentrated in the sequence of operations and their invariants. Cost: keeps the context pending, now on the machine. The interpreter and its serialization become part of the implementation that needs to be reviewed. Limits are 96 steps and 24 register indexes. Users do not provide free scripts; programs build the permitted scripts.

The coordinator of this prototype is a library embedded in both programs. It is neither a third actor deployed nor receives delegated credentials from other protocols. This choice allows you to reuse code without creating a new border of authority.

## 5. Internal Ledger

The program keeps internal credits per owner and asset, separated from the protocol reserve. Payment only creates credits after verifying that the 100 tokens have entered the vault. It distributes claims of 60 and 30 and burns 10 real tokens. With `withdraw_outputs = true`, pays externally and reproduces the default result. With `false`, it keeps 90 tokens in the vault and internal credits of 60 and 30.

In the redemption, the usable reserve is the Token balance minus credits not yet withdrawn. The program calculates the proportion on this reserve, burns shares and allocates credits. Thus, a second redemption does not again distribute the amount due to the first user. Unassigned donations benefit the reserves, according to the explicit policy of the example.

`Withdraw` requires native authorization in the owner's actor, who forwards the request to the ledger. The ledger authenticates the sender and consumes only the credit of that owner. The protocol reserve is not a withdrawable credit by the user or the administrator. The example limits the ledger to 64 non-zero credits.

Advantage: credits can circulate internally without a Token transfer for each move. Cost: changes custody and representation of the balance. A credit in the ledger is not immediately available external balance. Withdrawals need their own liquidity and execution; their failure does not undo a previously confirmed operation. The example does not implement a generic net settlement solver or a public API of arbitrary transfers between credits.

## 6. Receipts funded per operation

`Fund` records immutable terms and transfers tokens or shares to a unique PDA for the operation. The PDA is controlled by the program. The registered intention does not retain the user’s native authorization; the funded custody allows you to execute later without their credentials.

```mermaid
stateDiagram-v2
    [*] --> Ready
    Ready --> Funded: Fund / first transaction
    Funded --> Ready: Execute / complete settlement
    Funded --> Funded: Execute fails / deposit remains
    Funded --> Ready: Authorized Cancel / return to owner
    Funded --> Ready: Expire / return to owner after deadline
```

Any participant can execute the registered terms. Execution reads the current state; in redemption, a donation or external burn between funding and execution changes the calculation. ID is consumed only once. Cancellation requires the exact owner and always returns to the registered address.

The execution deadline is exclusive: `agora < expires_before`. From the deadline, any participant can call `Expire` to return to the owner. The funding window limits the remaining life to 60,000 ms. The tests check the exact boundary of the deadline and the rejection of a deadline beyond that limit.

Advantage: separates consent and funding from later execution, with explicit recovery. Cost:are different transactions. A late rejection preserves the previous receipt and deposit. It does not offer the same atomicity of the flow that begins and ends in a single transaction.

The prototype accepts an active receipt per processor. The metadata stay in the processor; each operation has its own Token vault. It does not implement a competing queue or cleaning of historical vaults. Tokens sent without request to an already consumed vault have no recovery in this API. These limitations are part of the comparison, they are not guarantees provided by runtime.

## Authority, atomicity and privacy

Events also depend on the transaction boundary. Standard payment in a transaction emits `Transferred` to 100, 60 and 30 and `Burned` to 10. In the ledger with retained outputs, internal credits do not issue Token events; external transfers appear when withdrawals occur. In receipts, the funding event belongs to the first transaction, and settlement events to the subsequent transaction. The redemption burns 100 shares and transfers the two calculated outputs; in the receipt model there is also the previous transfer of shares to the transaction vault. Examples do not add an dedicated event schema to claims or receipts.

Authenticating a read does not authorize a debit. Examples require the holding owner’s authorization to collect or burn their funds; PDAs authorize spending from the program's vaults. The receipt first funds the vault just to not depend on the user's credentials in the subsequent transaction.

No alternative restricts overall credentials inherited by runtime. Do not pass a broad credential to an arbitrary module expecting calculation limits to restrict it. Here the effects are built by the known code.

State `Pending`, `Running` or `Settling` describes the phase of the protocol. State staged is the provisional change maintained by the executor during the transaction. A pending phase may be staged. Failures in the mandatory steps reverse the effects of the application of that transaction; this does not mean reversing deposits from previous transactions nor constitutes a statement about fees.

Consultations may reveal balances to the consumer. Conditional commands avoid reading replies, but the expected values are still part of the plan. This does not demonstrate privacy. Private deferred credits do not satisfy the immediate settlement guards of these examples.

## Recommended choice

For fixed values, the direct distribution of the previous prototype remains the simplest starting point. For state-dependent redemption, compare first conditional commands with the reading and recalculation flow.

Conditional commands are the main candidate when changing Token is acceptable and the client can get a new quote after rejection. When the protocol needs to recalculate during execution, keep the reads authenticated; the coordinator can reduce code repetition. Limited policy meets the need for configurable calculations. Ledger and receipts are custody choices and life cycle, not just different ways to write the same flow.

This recommendation is structural. There is still no benchmark that establishes lower cost, latency or proof size between alternatives.

## Run and check

At the root of the `examples/token-composition` worktree, run, for example, the two validated plan scenarios:

```bash
CARGO_TARGET_DIR=target/candidate-plans RISC0_DEV_MODE=1 cargo +1.94.0 test -p integration_tests --test candidate_plans_payment --test candidate_plans_redemption
```

For conditional commands, use the `examples/token-conditional-commands` worktree:

```bash
CARGO_TARGET_DIR=target/conditional-commands RISC0_DEV_MODE=1 cargo +1.94.0 test -p integration_tests --test conditional_commands_payment --test conditional_commands_redemption
```

For the other approaches, the targets are:

| Folder | Payment target | Redemption target |
| --- | --- | --- |
| `bounded_policy` | `bounded_policy_payment` | `bounded_policy_redemption` |
| `script_coordinator` | `script_coordinator_payment` | `script_coordinator_redemption` |
| `internal_ledger` | `internal_ledger_payment` | `internal_ledger_redemption` |
| `operation_receipts` | `operation_receipts_payment` | `operation_receipts_redemption` |

Each crate follows the name `token-<abordagem-com-hífens>-example`; for example, `token-candidate-plans-example`. Guests use the same names as the payout and redemption targets of the respective approach. Do not share the build directory between branches with different versions of Token.

Original `feat/token-*` snapshots keep previous names: `token-comparison-example`, `compare_payment` and `compare_redemption`. Only in these snapshots, the original command remains:

```bash
CARGO_TARGET_DIR=target/comparison-local RISC0_DEV_MODE=1 cargo +1.94.0 test -p integration_tests --test compare_payment --test compare_redemption
```

The tests mount transactions with the Borsh structures of the example itself; there is no client IDL generated for these examples. Token's IDL artifact includes the new commands in the conditional branch.

[current validation](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#reorganized-branches) records formatting, TOML, Workspace and guest Clippy, unit tests, integration and IDL of the four reorganized branches. [original record](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Validation#original-prototypes) preserves the results of the six snapshots. Branch counts include repeated base tests. Rejection tests cause deliberate guest panics; the suite result determines approval or failure.

Sources: [research that led to the alternatives](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Research) and the linked source files in the comparison table. Proposals that require native runtime changes remain in [runtime-proposals.md](https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals) and in the research; they have not been implemented in these branches.

[LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
