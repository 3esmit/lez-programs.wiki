# SPEL support for LEZ 0.4.x actor composition

**Design proposal · 20 November 2026**

To prepare an AMM request, SPEL must identify the exact message bytes and every actor the operation needs. A valid message can still reach the wrong program or carry an expired quote.

Start with one Borsh codec and one public transaction planner. Add a compatibility check for existing clients. Then use the same prepared request for simulation, submission, and generated clients. Keep pricing, spend authority, and settlement rules in the application.

Use the AMM coordinator as the guest reference. Nine routes share its reply and settlement checks. All 12 original messages keep their wire format. The coordinator uses the existing Token Program and LEZ runtime. [PR #16][coordinator-pr] · [Coordinator code][coordinator] · [PR #11 baseline][baseline]

## Scope and revisions

| Component | Revision under review | Use |
| --- | --- | --- |
| SPEL | `logos-co/spel`, branch `refactor/lez-v0.4.x`, commit `c90ca0bc` | This branch targets LEZ 0.4.x. The SPEL packages identify as `0.7.0`. |
| LEZ | `v0.4.0-rc3`, commit `bafd07be` | The SPEL CLI and core library pin this runtime. Test this pair first. |
| AMM | Fork PR #11 mirrors upstream PR #488 at `3e93f625`. PRs #12–#16 each compare an alternative with that baseline. | The fork tests use SPEL `dbb6aec` for IDL generation and LEZ `616256b9` for execution. |

The AMM results below come from guest integration tests in development mode. The proposed SPEL interfaces still need implementation. Run the fixtures on rc3 before claiming equivalent behavior. Test each later 0.4.x runtime in CI before declaring support. The cost comparison also remains open. [SPEL branch][spel-branch] · [CLI pin][spel-cli-manifest] · [Core pin][spel-core-manifest] · [AMM SPEL pin][amm-lock] · [AMM runtime pin][amm-runtime-lock]

## What SPEL supports today

| Component | Current behavior | Why it matters to an AMM client |
| --- | --- | --- |
| Guest | Native handlers use `lee_core`, `ReceiveInput`, `Response`, and Borsh messages. SPEL retired its previous guest framework, macros, and scaffold. | Each application must check who sent each reply and when settlement can finish. |
| Interface definition (IDL) | IDL v2 describes a root message enum, referenced types, optional state, and events. It supports nested enums, transparent `Box` values, and fixed arrays with literal lengths. | A byte field can contain a second message. The IDL alone does not identify its type or its recipient. |
| Command line (CLI) | Public `send` accepts a root actor, additional actors, and signers. It can infer actors from top-level account fields under the root program. | The AMM also uses Token and oracle actors. Their addresses can come from nested fields, pool state, or program-specific address rules. |
| Diagnostics | `--dry-run` shows the plan. On a normal send, SPEL can report a refusal during wallet simulation or compare actor states before and after inclusion. | A change in state alone cannot prove which transaction caused it. |
| Client generation | The workspace excludes `spel-client-gen`. Its generator expects instruction-based IDL and account lists. | An actor client needs the message bytes, a participant plan, and access to the wallet. |

For these behaviors, see the [guest overview][spel-readme], [IDL schema][idl-schema], [IDL generator][idl-gen], [actor planner][send-plan], [send results][send-outcomes], and [generator status][client-status].

## 1. Encode messages and check compatibility

Borsh defines how programs represent values as bytes. The application binary interface (ABI) tells clients which bytes a program accepts or returns. Keep IDL v2 as the default interchange format. For existing inputs, preserve its output.

1. Move the CLI parser and encoder into a shared host library. Use it from the CLI and generated clients.
2. Check field names, array lengths, and enum payloads before encoding. Accept nested JSON arrays of defined types.
3. Represent `u128` and `i128` as decimal strings in JSON and across the foreign-function interface (FFI). Preserve their full range.
4. Export named standalone types in supplemental schema data. A standalone encoder must emit only that type’s bytes. The outer encoder adds its own tag and fields.
5. If the schema needs `lee_core::Actor`, support that exact type. Encode the account ID first and the program account ID second. Check the bytes against native Borsh. Another type named `Actor` can have a different layout. [IDL type collection][idl-types] · [CLI parser][cli-parser] · [CLI serializer][cli-serializer] · [LEZ actor layout][actor-identity]

Add an `idl diff` command. Report wire compatibility and generated API changes separately. Compare root tags, reachable nested tags, field order, field types, stored state, and event selectors. Check both directions. An appended variant can preserve old request bytes while an old decoder still rejects the new variant.

Reject ambiguous types, unsupported Borsh behavior, and unresolved layouts that depend on build features. Matching bytes establish wire compatibility only. Each application must still test its price and permission rules. [IDL schema][idl-schema] · [Source parser][source-parser] · [AMM events][amm-events]

### PR #14 · Encode a four-operation policy in 32 slots

The pool creation test supplies four operations to `NewDefinitionWithPolicy`. The policy reads input 0, reads input 1, calculates the square root of their product, and emits the result. The remaining 28 slots contain `Nop`. A shorter calculation that only emits input 0 fails with `policy differs from canonical pool calculation`. The failed request preserves the application state. The four-operation policy produces the same pool as ordinary creation. [PR #14][policy-pr] · [Policy type][policy-type] · [Pool creation test][policy-test]

**SPEL acceptance test.** Encode the complete `[CalculationOp; 32]` from JSON. Compare its bytes with native Borsh. The current CLI parser supports only specific primitive arrays. SPEL should encode the policy. The AMM owns the interpreter limits, inputs, and check against the canonical result. [CLI array parser][cli-parser] · [Policy test][policy-test]

## 2. Plan the participants and their authority

Add an optional, versioned actor interface file next to the IDL. Describe three uses separately. A root message can start a transaction. An actor-only entry needs a caller actor. An embedded payload travels inside another message.

For example, AMM `ReadState` has a public wire tag. It replies to the actor that called it. A root request has no sender to receive the reply. [AMM messages][amm-messages] · [ReadState tests][reply-tests]

The interface should include an IDL fingerprint. The deployment profile should bind approved interfaces to the network or zone and the deployed program header account. Where the loader supplies an image or release identity, check it too. Distinguish the header address, executable `ImageID`, and IDL `program_id` wire type. These checks catch configuration mistakes. The receiving program must still check the actual sender and its authority. [SPEL configuration][spel-config] · [CLI encodings][cli-doc] · [Actor identity][actor-identity]

| Decision | Planner rule |
| --- | --- |
| Where does an actor address come from? | Accept an explicit argument path, a configured account or program, or a caller-supplied snapshot. Decode the snapshot with the corresponding IDL. Record its source and block or height when available. Mark it unpinned if it lacks an authoritative block reference. |
| How does the planner derive an address? | Use an optional, typed host resolver for program-derived addresses (PDAs). Use the seed recipe from that program. |
| What must the plan show? | Show the root, message bytes, each `(account, program)` pair, its source, signers, fee payer, and unresolved roles. Keep one entry per distinct pair. Reject unknown or unresolved required roles in strict mode. |
| Who can authorize a spend? | Keep declarations, wallet admission evidence, account signatures, and guest PDA grants separate. Show every declared actor under a signing account. Its signature applies across those programs. Pass supported public-key or PDA evidence through the wallet identity types. A guest message supplies its own PDA grants. |
| Which addresses can enter a public plan? | Check placement before decoding. The hex parser strips `Private/`. The public resolver should reject that prefix and private wallet labels. Resolve labels only for fields with explicit address roles. An opaque account ID can be application data. |

Keep manual `--actor`, `--signer`, and `--no-auto-actors` behavior. [Existing planner][send-plan] · [PDA helpers][spel-pda] · [Signer rules][spel-readme] · [Wallet identities][wallet-identities] · [Transaction rules][lez-tx] · [Hex parser][address-parser] · [Wallet labels][wallet-names]

### PR #11 · Add liquidity after a holder burns LP tokens

A liquidity provider (LP) burns half the outstanding LP tokens through Token. The user then calls `AddLiquidity` and supplies amounts equal to both recorded reserves. The AMM reads the current supply from the LP definition under Token. The addition doubles the reserves and mints exactly the supply that remained after the burn. [PR #11][baseline] · [Guest test][baseline-burn] · [Supply read][baseline-supply]

**SPEL acceptance test.** Include the LP definition in the plan even though the request names user holdings. Show the authorizations from the two input holdings. Reading the LP definition requires a participant entry. It does not require the definition to sign.

### Example interface for a checked removal

A removal uses the pool and config under AMM. Under Token it uses two vaults, three user holdings, and the LP definition. It also uses the oracle actor under the configured oracle deployment. The application recipe derives the vaults. It identifies two output holdings and the source that authorizes the LP burn. A checked removal also specifies expected balances and output amounts. At execution, AMM and Token each enforce the conditions they own. [AMM reads][amm-reads] · [Checked removal fields][checked-types]

The proposed JSON fragment describes one role. The full recipe must supply the other roles. The caller supplies the signer list separately.

```json
{
  "version": 1,
  "idl_sha256": "<fingerprint of the generated AMM IDL>",
  "messages": {
    "RemoveLiquidityChecked": {
      "entry": "root",
      "roles": [
        {
          "name": "lp_source",
          "account": { "argument": "request.user_holding_lp" },
          "program": { "deployment": "token" }
        }
      ]
    }
  }
}
```

## 3. Simulate a prepared request and report its outcome

Keep `--dry-run` as a plan preview. Add an explicit **public simulation** mode for the same prepared request. Use a dedicated wallet handle and rc3’s `WalletCore::set_dry_run`. The wallet may need local signing keys. Simulation must never submit. [SPEL preview][send-outcomes] · [Wallet mode][wallet-mode]

Report cycles, signed transaction size in bytes, fee data, and any revert reason. Identify the simulated inputs and the chain head when available. A normal wallet send can skip measurement if the caller supplies both gas limit and maximum fee. Explicit simulation must measure even then. A later submission can encounter different state. [Wallet measurement rule][wallet-measure] · [Public report][wallet-report]

Give structured output separate fields for preparation, simulation, submission, inclusion, and application result. A simulation refusal occurs before submission. A hash identifies a submitted transaction. Inclusion alone cannot establish that the application succeeded. Report an unknown result when the transport supplies only inclusion and state observations. Preserve existing command output and exit codes unless the caller selects the new format. [SPEL results][send-outcomes] · [Wallet polling][wallet-poll]

Use structured runtime errors when available. Preserve the program’s error text as detail. If the transport supplies events, decode them by emitting program and selector. Keep unknown selectors identifiable. [IDL event schema][idl-schema]

### PR #12 · Remove 10,000 LP tokens with a stale quote

The client prepares `RemoveLiquidityQuoted` for 10,000 LP tokens. Another transaction burns 10,000 LP tokens before the removal. The burn leaves the reserves unchanged. Each remaining LP token now represents more of each asset.

| Quote for the same removal | LP supply | Output A | Output B |
| --- | ---: | ---: | ---: |
| Before the independent burn | 1,414,213 | 7,071 | 14,142 |
| After the independent burn | 1,404,213 | 7,121 | 14,242 |

The table uses the fixture’s reserves of 1,000,000 A and 2,000,000 B. Each payout rounds down to a whole unit. The guest rejects the first request with `stale liquidity removal quote`. The rejection preserves the post-burn state. A fresh request pays both quoted amounts and debits 10,000 LP tokens. [PR #12][quote-pr] · [Starting reserves][quote-reserves] · [Initial supply][quote-supply] · [Quote formula][quote-formula] · [Guest test][quote-stale]

**SPEL acceptance test.** Simulate the same prepared bytes before and after the burn. Show the refusal for the stale request. Refreshing the quote creates a new request for the caller to approve. The AMM owns the formula, permitted bounds, and stale-state checks.

### PR #15 · Check a vault balance after a donation

The client prepares `SyncReservesChecked`. A user then transfers 500 A into vault A. Token checks the actual holding against the old expectation and returns `stale holding condition`. The failed sync preserves the donation. With fresh expectations, the checked sync produces the same state as ordinary `SyncReserves`. The fixture supplies no holding signer for the sync. [PR #15][checked-pr] · [Guest test][checked-sync] · [Token checks][checked-guard]

**SPEL acceptance test.** Show the expected balance as a typed condition. Each actor checks its own state at execution. Conditions on several actors do not establish a global snapshot. The Token Program owns its commands and credit acknowledgments. The AMM owns settlement. A simulation reports what happened at the simulated state.

## 4. Reuse native guest patterns

Build an end-to-end example with a caller, two reserve actors, and a coordinator. A reply starts a new invocation. Before each read, the coordinator saves its next step and the expected sender. The responding application selects which state fields to return. Permission to read a holding and permission to debit it require separate checks. [LEZ handler][lez-handler] · [AMM coordinator][coordinator]

### PR #16 · Adopt a donation after authenticated reads

A user transfers 123 A directly into the vault. The AMM still records 1,000,000 A. On `SyncReserves`, the coordinator reads the Token holdings. It checks the expected account and program before decoding each reply. The AMM then records 1,000,123 A. Ordinary clients keep the original request. [PR #16][coordinator-pr] · [Donation and sync test][coordinator-sync] · [Reply checks][coordinator]

The following sequence shows the proposed teaching example for a required synchronous effect. The coordinator repeats the read for each required reserve. In `Settling`, the coordinator accepts `Complete` only from itself.

```mermaid
sequenceDiagram
    participant C as Caller
    participant A as Coordinator actor
    participant R as Reserve actor
    C->>A: Request with a limit
    loop Each required reserve
        A->>A: Stage Pending with expected sender
        A->>R: Read the required fields
        R-->>A: Return selected values
        A->>A: Check sender and phase
    end
    A->>A: Check limit and stage Settling
    A->>R: Apply authorized synchronous effect
    A->>A: Accept self-sent Complete in Settling
    Note over A,R: LEZ can commit the effects after successful execution
```

After two programs use the pattern, evaluate a small guest-only library. Keep host IDL dependencies outside the guest. These signatures illustrate the proposed interface.

```rust
fn decode_from<T: BorshDeserialize>(
    input: &ReceiveInput,
    expected_sender: Actor,
) -> Result<T, ReplyError>;

fn reply_to_caller<T: BorshSerialize>(
    input: &ReceiveInput,
    payload: &T,
) -> Result<Response, ReplyError>;
```

Check the full sender actor that the runtime presents. Reject a missing sender or trailing bytes. The application selects the reply type, serializes its continuation, and rejects invalid phases. For delayed messages, it must also correlate each reply with its request, check for replay, and enforce expiry. Payload bytes alone cannot authenticate a delayed message. [Core features][spel-core-manifest] · [Handler input and response][lez-handler]

### PR #13 · Swap 10,000 A through a Token callback

The user first donates 500 A to vault A. The swap then uses 10,000 A and sets a minimum output of one B. The request starts on the user’s A holding under Token. Its destination is vault A. Its callback is the pool account under AMM. [PR #13][callback-pr] · [Request builder][callback-builder]

1. Encode `SwapDeposit` as a standalone 56-byte payload. It contains the B output holding, minimum output 1, and deadline `u64::MAX`.
2. Put those bytes in the `data` field of Token’s `TransferAndCallAtomic`. The outer Token message supplies its own tag.
3. The source Token holding stages the debit. Its first synchronous self-call dispatches an asynchronous credit to vault A.
4. On immediate delivery, vault A credits its holding and calls the AMM. The AMM checks the sending vault account and its Token program. It checks the destination and token definition in the receipt.
5. When the AMM callback subtree succeeds, the **destination Token holding** acknowledges the source.
6. A later synchronous self-call at the source checks that acknowledgment. The source accepts it only from the expected destination during the pending transfer. [Payload types][callback-codec] · [Token dispatch and acknowledgment][callback-guard] · [AMM receipt checks][receipt-checks]

The callback swap produces the same application snapshot as the ordinary swap. Vault A retains its 500 A surplus over the recorded reserve. A separate test makes the oracle refuse a late update. The failure restores the pre-request application snapshot. [Swap comparison][callback-swap] · [Late failure test][callback-rollback]

**SPEL acceptance test.** Check the legacy untagged `SwapDeposit` and both tagged `FundedDeposit` variants. Keep the Token root and AMM callback program explicit. A credit that LEZ defers cannot satisfy the required acknowledgment. LEZ runs synchronous effects before asynchronous effects from the same response. A single `send_async(...).send_sync(Complete)` cannot establish the required order. A promoted asynchronous delivery drops inherited PDA grants and keeps applicable transaction credentials. The transaction signature still applies across actors of the signing account. [Payload definitions][callback-codec] · [Executor ordering][lez-execution] · [Token completion][callback-guard] · [Checked transfers][checked-guard]

## 5. Generate clients from the same plan

Port `spel-client-gen` to IDL v2 and the optional actor interface. Start with Rust. Generate exact message and nested payload types, state and event decoders, and typed request builders. Each builder returns the same prepared request as the CLI. A separate transport submits it. Use LEZ’s existing generic wallet FFI for submission. [Generator status][client-status] · [Existing generator][legacy-gen] · [Wallet FFI][wallet-ffi]

Generate C and Logos wrappers after the Rust fixtures match native Borsh byte for byte. Give C callers explicit buffer lengths and ownership rules. Preserve large integers and all transport result states. All clients must distinguish declared actors from signers. Compile Rust and C consumers in CI. Compare their message bytes and participant plans with the CLI. [Current SPEL CI][spel-ci] · [IDL fixtures][idl-fixtures]

## Delivery and acceptance

| Order | Owner | Deliverable |
| --- | --- | --- |
| 1 | SPEL core and CLI | Ship the shared codec, ABI checks, public planner, and compatibility fixtures together. |
| 2 | SPEL CLI and integration tests | Use the rc3 wallet report for simulation. Run the native composition example against the pinned executor. |
| 3 | SPEL generator and guest examples | Generate typed Rust clients. Extract common guest helpers once a second application needs them. |
| 4 | SPEL bindings and diagnostics | Add C and Logos wrappers and event views. Richer traces and definitive results after inclusion depend on the data LEZ exposes. |

| Area | Required checks |
| --- | --- |
| Wire format | Preserve AMM tags 0–11, old state variants, Token messages, and event selectors. Detect reordered nested variants, changed field layouts, unsupported Borsh layouts, and mismatched deployments. Test both callback formats, both tagged variants, `u128::MAX`, and the 32-slot policy. |
| Authority | Keep both actors when one account uses two programs. Resolve nested roles without guessing a program or signer. Show the account signature’s scope across both actors. Reject missing roles, invalid public/private placement, and incorrect deployment bindings. Compare derived addresses with the guest’s actual PDA recipes. |
| Simulation | Check zero submissions, including when the caller supplies gas and fee limits. Simulate one prepared quote against matching and stale state. Distinguish a refusal, an included no-op, and an unknown result. Preserve existing stdout and exit codes. |
| Guest flow | Use real caller and receiver guests. Check exact reply bytes, wrong account, wrong program, missing sender, wrong phase, and malformed input. Exercise deferred credit and a required late failure. Check rollback of application state and effects separately from fees and nonces. |
| Client parity | Compile Rust and C consumers. Compare their bytes and plans with the CLI for the same inputs. Port a two-asset redemption and a deposit callback before adding operations. |
| Cost | Run the baseline and each alternative with the same inputs and runtime. Record successful deliveries, cycles, transaction bytes, and estimated fees. Include a stale-state retry. Measure proof cost separately if private execution enters scope. |

For local integration tests, record the observed delivery tree. Include the sender, destination, request or reply, and whether LEZ executed an asynchronous effect immediately or selected it for publication. A publication candidate can still roll back. Label expected roles and effects as a plan. A production trace or definitive application result needs execution evidence from LEZ. Omit payload bytes and private state from default trace exports. [Executor][lez-execution] · [Transaction rules][lez-tx]

LEZ design work is necessary if an application needs any of the following guarantees directly.

- Spend authority limited to one call.
- Guaranteed immediate delivery without inherited grants.
- Continuation storage that exists only for the current transaction.
- Proof-backed reads of staged public state.

Public planning and simulation can ship independently. Private or hybrid execution requires separate wallet and prover work. [LEZ messaging][lez-messages] · [Runtime proposals][runtime-proposals]

[spel-branch]: https://github.com/logos-co/spel/tree/refactor/lez-v0.4.x
[spel-readme]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/README.md#L5-L13
[spel-cli-manifest]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/Cargo.toml#L1-L22
[spel-core-manifest]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-framework-core/Cargo.toml#L1-L27
[spel-config]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/config.rs#L9-L29
[spel-pda]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-framework-core/src/pda.rs#L67-L91
[spel-ci]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/.github/workflows/ci.yml#L11-L32
[idl-schema]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-framework-core/src/idl.rs#L13-L124
[idl-gen]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-framework-core/src/idl_gen.rs#L80-L165
[idl-types]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-framework-core/src/idl_gen.rs#L235-L422
[idl-fixtures]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-framework-core/tests/idl_gen.rs
[source-parser]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-framework-core/src/source.rs#L150-L209
[send-plan]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/send.rs#L176-L384
[send-outcomes]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/send.rs#L498-L634
[cli-doc]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/docs/reference/cli.md
[cli-parser]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/parse.rs#L342-L472
[cli-serializer]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/serialize.rs#L92-L166
[address-parser]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/hex.rs#L20-L31
[wallet-names]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/send.rs#L120-L143
[client-status]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/docs/reference/client-gen.md
[legacy-gen]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-client-gen/src/codegen.rs#L30-L111
[actor-identity]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/account.rs#L188-L211
[lez-handler]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L371-L469
[lez-execution]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1305-L1403
[lez-tx]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/transactions.md
[lez-messages]: https://github.com/logos-blockchain/logos-execution-zone/blob/616256b9c9efd2c28d4f7683b7b5d2348df7314e/docs/lez-guide/src/build/messages.md
[wallet-mode]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L677-L681
[wallet-measure]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2186-L2207
[wallet-report]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2269-L2318
[wallet-poll]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L1260-L1281
[wallet-identities]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/account_manager.rs#L30-L64
[wallet-ffi]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/core_ffi/src/wallet/generic_transaction.rs#L290-L373
[baseline]: https://github.com/3esmit/lez-programs/pull/11
[quote-pr]: https://github.com/3esmit/lez-programs/pull/12
[callback-pr]: https://github.com/3esmit/lez-programs/pull/13
[policy-pr]: https://github.com/3esmit/lez-programs/pull/14
[checked-pr]: https://github.com/3esmit/lez-programs/pull/15
[coordinator-pr]: https://github.com/3esmit/lez-programs/pull/16
[amm-lock]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/Cargo.lock#L3697-L3708
[amm-runtime-lock]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/Cargo.lock#L2157-L2166
[amm-messages]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/core/src/message.rs
[amm-reads]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/reads.rs
[amm-events]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/core/src/event.rs
[coordinator]: https://github.com/3esmit/lez-programs/blob/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744/programs/amm/src/coordinator.rs#L34-L97
[reply-tests]: https://github.com/3esmit/lez-programs/blob/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744/programs/integration_tests/tests/amm.rs#L314-L358
[callback-codec]: https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/amm/core/src/message.rs
[callback-guard]: https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/token/src/atomic_transfer.rs
[checked-types]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/core/src/message.rs#L151-L235
[checked-guard]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/token/src/conditional.rs
[baseline-burn]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/integration_tests/tests/amm.rs#L429-L473
[baseline-supply]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/reads.rs#L124-L134
[quote-reserves]: https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/integration_tests/tests/amm.rs#L17-L19
[quote-supply]: https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/amm/src/new_definition.rs#L88-L94
[quote-formula]: https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/integration_tests/tests/amm.rs#L375-L393
[quote-stale]: https://github.com/3esmit/lez-programs/blob/4bff44d61ca7682e402e3f65a71ba6379ca5bcce/programs/integration_tests/tests/amm.rs#L647-L689
[callback-builder]: https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/integration_tests/tests/amm.rs#L273-L323
[callback-swap]: https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/integration_tests/tests/amm.rs#L440-L473
[callback-rollback]: https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/integration_tests/tests/amm.rs#L648-L663
[policy-type]: https://github.com/3esmit/lez-programs/blob/df37f279b7a506a22274a78e33832d23dfa2e14b/programs/amm/core/src/policy.rs#L71-L100
[policy-test]: https://github.com/3esmit/lez-programs/blob/df37f279b7a506a22274a78e33832d23dfa2e14b/programs/integration_tests/tests/amm.rs#L431-L479
[checked-sync]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/integration_tests/tests/amm.rs#L1438-L1477
[coordinator-sync]: https://github.com/3esmit/lez-programs/blob/444d5788ca0f2b33bd9d5d74e9c0da8d17db5744/programs/integration_tests/tests/amm.rs#L647-L669
[runtime-proposals]: https://github.com/3esmit/lez-programs/wiki/Token-Composition-Runtime-Proposals
[receipt-checks]: https://github.com/3esmit/lez-programs/blob/ad002a9678d721c3656a7b4ad52b12c180a5d70c/programs/amm/src/deposit.rs#L29-L62
