# SPEL actor composition for LEZ v0.4.0-rc3

Part of [LEZ Actor Model Research](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research). See the [rc3 baseline](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-rc3) for the execution and wallet rules behind these examples.

**Developer guide and design proposal · 20 November 2026**

To prepare an AMM request, SPEL must identify the exact message bytes and every actor the operation needs. A valid message can still reach the wrong program or carry an expired quote.

Start with one Borsh codec and one public transaction planner. Add a compatibility check for existing clients. Then use the same prepared request for simulation, submission, and generated clients. Keep pricing, spend authority, and settlement rules in the application.

Use the AMM coordinator as the guest reference. Nine routes share its reply and settlement checks. All 12 original messages keep their wire format. The coordinator uses the existing Token Program and LEZ runtime. [PR #16][coordinator-pr] · [Coordinator code][coordinator] · [PR #11 baseline][baseline]

For a working command, start with the [administrator change](#preview-an-amm-message-today). For the proposed interface, see the [annotation catalog](#proposed-spel-annotations) and [checked-removal walkthrough](#follow-a-checked-removal-from-the-wallet-to-the-actors).

## Scope and revisions

| Component | Revision under review | Use |
| --- | --- | --- |
| SPEL | `logos-co/spel`, branch `refactor/lez-v0.4.x`, commit `c90ca0bc` | This branch targets LEZ 0.4.x. The SPEL packages identify as `0.7.0`. |
| LEZ | `v0.4.0-rc3`, commit `bafd07be` | The SPEL CLI and core library pin this [release candidate][rc3-release]. |
| AMM | Fork PR #11 mirrors upstream PR #488 at `3e93f625`. PRs #12–#16 each compare an alternative with that baseline. | The fork tests use SPEL `dbb6aec` for IDL generation and LEZ `616256b9` for execution. |

The fork examples below retain their original guest results. On rc3, the aligned AMM at `c8c7b34b` passed 16 guest integration tests with the real TWAP oracle and clock. These used development mode. A native rc3 harness ran 116 scenarios across the six fork variants. All passed. The count includes shared cases. The harness supplied authorization and used the fixture’s recording oracle. Equivalent guest runs for each fork still remain open. The SPEL planning annotations and dedicated simulation commands are proposals. Cost comparisons remain open. [rc3 AMM suite][rc3-amm-tests] [SPEL branch][spel-branch] · [CLI pin][spel-cli-manifest] · [Core pin][spel-core-manifest] · [AMM SPEL pin][amm-lock] · [AMM runtime pin][amm-runtime-lock]

## What SPEL supports today

| Component | Current behavior | Why it matters to an AMM client |
| --- | --- | --- |
| Guest | Native handlers use `lee_core`, `ReceiveInput`, `Response`, and Borsh messages. SPEL retired its previous guest framework, macros, and scaffold. | Each application must check who sent each reply and when settlement can finish. |
| Interface definition (IDL) | IDL v2 describes a root message enum, referenced types, optional state, and events. It supports nested enums, transparent `Box` values, and fixed arrays with literal lengths. | A byte field can contain a second message. The IDL alone does not identify its type or its recipient. |
| Command line (CLI) | Public `send` accepts a root actor, additional actors, and signers. It can infer actors from top-level account fields under the root program. | The AMM also uses Token and oracle actors. Their addresses can come from nested fields, pool state, or program-specific address rules. |
| Diagnostics | `--dry-run` shows the plan. On a normal send, SPEL can report a refusal during wallet simulation or compare actor states before and after inclusion. | A change in state alone cannot prove which transaction caused it. |
| Client generation | The workspace excludes `spel-client-gen`. Its generator expects instruction-based IDL and account lists. | An actor client needs the message bytes, a participant plan, and access to the wallet. |

For these behaviors, see the [guest overview][spel-readme], [IDL schema][idl-schema], [IDL generator][idl-gen], [actor planner][send-plan], [send results][send-outcomes], and [generator status][client-status].

## Preview an AMM message today

Suppose the current administrator wants to hand control to a new account. Three addresses appear in the request. Only the current administrator authorizes the change. The config actor stores it. The new administrator’s address is a value in the message. This small operation shows why a wallet needs more information than a list of addresses. [AMM message definition][amm-messages]

Use SPEL at `c90ca0bc` from the program repository root. Set `ADMIN`, `CONFIG`, `NEXT_ADMIN`, and `PAYER` to public account IDs. Set `AMM` to the deployed AMM **program header account**. For an offline example with synthetic IDs, use a temporary empty wallet directory for this command. A configured wallet checks that it holds the requested signer’s key even during preview. Use its own accounts when you want to resolve wallet names. [CLI reference][cli-doc] · [Wallet name resolution][wallet-names]

```bash
spel generate-idl programs/amm/core --message Message --state AmmState --events event > /tmp/amm-idl.json

LEE_WALLET_HOME_DIR="$(mktemp -d)" spel --idl /tmp/amm-idl.json --fee-payer "$PAYER" send \
  --root "$ADMIN@$AMM" --actor "$CONFIG@$AMM" \
  --no-auto-actors --signer "$ADMIN" --dry-run=json -- \
  update-config --config "$CONFIG" --new-authority "$NEXT_ADMIN"
```

Look at three fields in the JSON. `message.tag` is 1. The message takes 65 bytes. The tag precedes the two 32-byte account IDs in field order. The `actors` list contains the administrator and config under AMM. For distinct accounts, only the administrator’s row shows `authorizes: true`. `--no-auto-actors` keeps the new administrator out of the list. LEZ has no message to deliver to that account during the update. The preview reads no on-chain state and submits nothing. [Planner and encoding][send-plan] · [Preview fields][preview-json]

To inspect public state on a configured network, run `spel --idl /tmp/amm-idl.json --program "$AMM" inspect "$CONFIG"`. This reads the config account’s AMM state slot. A real send requires the current administrator’s key and a funded fee payer. The administrator’s AMM actor checks authorization and forwards the request. The config actor checks the sender against its stored administrator before changing the address. The wallet submits one transaction. LEZ delivers the child messages. [Account inspection][cli-doc] · [AMM admin handlers][admin-handler]

## Proposed SPEL annotations

Keep the plain Rust message enum as the source of tags and field order. Today's IDL generator can read it without SPEL annotations. The following **proposed** host tooling adds information the type alone cannot supply. It does not exist in the pinned CLI. A program author can supply the same information in a companion `.actor.json` file when the Rust types belong to another crate. [IDL generation][idl-gen] · [Native AMM guest][native-guest]

This excerpt uses two real variants from the checked Token alternative. Keep each variant in its original position in the complete enum. The original wire tags here are 11 and 12. [PR #15 message definitions][checked-message-variants]

```rust
#[derive(BorshSerialize, BorshDeserialize, SpelInterface)]
pub enum Message {
    // Earlier variants omitted.
    #[spel(entry = "actor", reply = "lee_core::program::StateReply")]
    ReadState,

    #[spel(entry = "root", recipe = "amm.checked_removal")]
    #[spel(role(name = "lp_source",
                argument = "request.user_holding_lp",
                deployment = "token"))]
    RemoveLiquidityChecked { request: Box<CheckedRemoval> },
    // Later variants omitted.
}
```

An AMM can also define what bytes it accepts inside a Token callback. In PR #13 the AMM owns the layout of `SwapDeposit`. Token carries those bytes in its `data` field. The proposed marker would let a client encode the payload independently. [Callback payload][callback-codec] · [Token request builder][callback-builder]

```rust
#[derive(BorshSerialize, BorshDeserialize, SpelInterface)]
#[spel(payload)]
pub struct SwapDeposit {
    pub user_output_holding: AccountId,
    pub min_amount_out: u128,
    pub deadline: u64,
}
```

| Proposed spelling | Where to use it | What the host tool would do |
| --- | --- | --- |
| `#[derive(SpelInterface)]` | Enum or struct with interface hints | Register the `spel` attributes. Export planning metadata alongside IDL v2. Leave Borsh encoding and guest dispatch to the program. |
| `entry = "root"` or `"actor"` | Message variant | Offer a root-capable message to a wallet. For an actor-only message, require a calling actor in the example or builder. A root-capable message may also accept actor callers if the guest permits them. |
| `reply = "…"` | Variant with a typed reply | Select a decoder. The receiving guest must still check the sender and phase before accepting the bytes. |
| `recipe = "…"` | Variant with state-dependent participants | Select a versioned resolver from the application’s approved deployment profile. Report each actor, the source of its address, and unresolved inputs. |
| `role(name = …, argument = …, deployment = …)` | Repeatable on a variant | Bind one nested account field to one deployment. For example, `lp_source` becomes a Token actor even though AMM receives the root. |
| `#[spel(payload)]` | Type embedded in another program’s message | Export its standalone encoding. Here the AMM payload takes 56 bytes. Token encodes the outer tag and its other fields. |

Both authoring forms should produce the same interface file. Check the IDL fingerprint, resolve each field path and reply type, and reject conflicting definitions. If a recipe names a deployment, check it against the program configuration for this pool. An unresolved required role must stop strict preparation. The annotations grant no authority and add no bytes to an existing message.

### Which old annotations can a developer remove?

| Earlier instruction-based SPEL | What to use with rc3 actors | Where the rule now lives |
| --- | --- | --- |
| `#[lez_program]` and function-level `#[instruction]` | One guest entry point and a Borsh message enum | The actual AMM guest calls `lee_core::actor_entrypoint!(raw amm_program::handle_message)`. The handler selects the action for the incoming message or reply. |
| `#[account(signer)]` on a function parameter | Specify intended signers in the wallet. Check receiver authorization or the expected sender in the guest as the operation requires. | A wallet signature can authorize several declared actors of one account. A reply from a known actor alone gives no authority to spend. |
| `#[account(init)]`, `#[account(mut)]`, `#[account(owner = …)]` | Read the receiver’s prior state, check the allowed transition, and return a replacement state. Bind dependencies to the expected deployment. | The actor controls one state slot. Preserve initialization and ownership rules in guest code. Ask another actor to change its own slot. |
| `#[account(pda = …)]` | Derive the program address with the same seed recipe on the host and in the guest. | The host can list the address. A synchronous message from the controlling program carries the applicable PDA seed grant. |
| `#[account_type]` and `generate_idl!` | Select the state type with `--state`. Point `spel generate-idl` at the core crate. | Use the IDL to decode stored bytes. Select an events module with `--events` when the program supplies one. |

Keep the existing Borsh definitions. The generator already handles ordinary fields, message tags, and the current event convention. The old framework generated some executable checks. During migration, locate each check in the new handler and test its failure path. [Legacy macros][legacy-macros] · [Legacy state annotation][legacy-state] · [Framework retirement][retired-macros] · [Actor IDL conventions][actor-idl-doc]

## Follow a checked removal from the wallet to the actors

A user wants to burn 10,000 LP shares and receive two assets. In the PR #15 fixture, 1,000,000 A and 2,000,000 B back 1,414,213 shares. The quoted outputs are 7,071 A and 14,142 B after rounding down. The request also carries expected Token balances. The user donates 500 A from their A holding to vault A. This changes both quoted balances. Token refuses the stale vault condition first. The old request fails even though a new quote gives the **same payouts**. The wallet should show which condition changed before asking the user to approve again. [Checked request and quote][checked-types] · [Donation, rejection, and successful retry][checked-removal-test]

| Participant | How the proposed recipe finds it | Reason |
| --- | --- | --- |
| Pool and config under AMM | Use the explicit root `pool@amm` and read `config_id` from the pool’s state | The pool coordinates the removal. The config supplies the Token and oracle deployments. |
| Two vaults and LP definition under Token | Pool fields `vault_a_id`, `vault_b_id`, and `liquidity_pool_id`. Bind each to `config.token_program_id` | The vaults pay the two assets. The definition owns the share supply. The AMM supplies its vault grants when required. |
| User’s LP holding and two receiving holdings under Token | Read `request.user_holding_lp`, `request.user_holding_a`, and `request.user_holding_b` | The LP holding authorizes the burn. The two receiving holdings receive credits. Listing either recipient grants no spend authority. |
| Oracle used in the historical fork fixture | Pair the pool account with the configured recording oracle | The fork checks the final price update and can exercise rollback if the oracle refuses it. |
| Oracle used in the rc3-aligned AMM | Derive the current-tick account from the pool using the AMM deployment. Pair it with the configured TWAP program. Include the clock actor for the price update. | The real oracle obtains time from the clock. Routes that manage a time window can also require observation or price accounts. Use the recipe for the deployed application. |
| Fee payer | Explicit wallet selection or the wallet’s eligible funded signer | The payer co-signs. It can be outside the application's actor list. |

The oracle rows describe two different deployments. Select the row that matches yours. The fork’s checked-removal route is a prototype. The rc3-aligned AMM tests exercise the ordinary route with the real oracle. [Pool and config fields][checked-state] · [Fork participants][checked-removal-test] · [TWAP address and grant][rc3-oracle-call] · [rc3 guest fixtures][rc3-amm-tests] · [Wallet fees][cli-doc]

```mermaid
sequenceDiagram
    actor U as User
    participant S as SPEL client
    participant W as Wallet
    participant L as LEZ executor
    participant A as Pool at AMM
    participant C as Config at AMM
    participant T as Token actors
    participant O as Oracle
    U->>S: Request a removal of 10000 shares
    S->>S: Encode quote and resolve actor pairs
    S-->>U: Show payouts, conditions, signers and fee payer
    U->>W: Approve the prepared transaction
    W->>L: Submit signed public transaction
    L->>A: Deliver checked removal
    A->>A: Save Pending and expected config actor
    A->>C: ReadState
    C-->>A: StateReply
    A->>A: Check sender, phase, reserves and quote
    alt Required calls succeed
        A->>A: Stage Settling and queue effects
        A->>T: BurnChecked and checked transfers, then verify each output
        Note over T: Each required credit acknowledges its source within Token
        A->>O: Update price
        A->>A: Accept self-sent Complete
        L->>L: Commit application changes
    else A required check or effect fails
        L->>L: Discard application changes and apply fee rules
    end
```

The diagram groups repeated deliveries. Each arrow between actors is a message that LEZ dispatches. The wallet submits once. The quote removes several Token reads. The pool still needs `Pending` for the config reply. Token completes each credit acknowledgment within its own subtree. The final `Complete` comes from the pool itself. [AMM reply checks][checked-read-code] · [Checked settlement][checked-settlement] · [Completion and oracle call][checked-finish] · [rc3 executor][lez-execution]

### What the current CLI actually produced

These offline previews used SPEL `c90ca0bc`, the checked AMM IDL from PR #15, and distinct synthetic public IDs. Each complete preview specified a separate fee payer. The checked-removal IDL generated from the PR matched its committed 32,906-byte file byte for byte. [PR #15 IDL][checked-idl] · [JSON preview implementation][preview-json]

| Public message | Tag | Message bytes | Declared actors | Application signers |
| --- | ---: | ---: | ---: | --- |
| `UpdateConfig` | 1 | 65 | 2 | Current administrator |
| `SyncReserves` with the fork oracle | 7 | 1 | 5 | None |
| `RemoveLiquidityChecked` with the fork oracle | 12 | 313 | 9 | User’s LP holding |

For a checked removal, pass the nested object as one argument, `--request "$(cat remove.json)"`. Include all eight additional actor pairs from the table above with repeated `--actor` flags. Use `--signer "$USER_LP"`. The preview’s hex matched an independent Borsh encoding.

A second `SyncReserves` preview declared only the root and omitted the payer. SPEL returned success, encoded the same byte `07`, and listed one actor. This is the specific gap the proposed recipe would close. A wallet can construct the right bytes while leaving out actors the guest needs at execution. [Current actor planner][send-plan] · [Required clock omission test on the rc3 AMM][clock-rollback]

### Proposed developer workflow

1. Generate the ordinary IDL. Add planning hints for the operations that need them. Keep the legacy client fixture as a wire-compatibility test.
2. Register deployment header addresses and a trusted recipe for the target network. Supply a checked-removal request and the pool/config snapshots the recipe needs. A snapshot used for planning can become stale.
3. Prepare a plan. Show the exact message bytes, distinct actor pairs, required signers, fee payer, and unresolved roles. The wallet holds the keys. A saved plan needs public data only for this public operation.
4. Simulate the prepared request. Show which condition refused it if available. After approval, have the wallet bind and sign the reviewed message, actors and fee settings. A changed quote or participant list needs a new review.

The following commands illustrate a **proposed CLI**. `amm.actor.json` describes roles. `network.json` binds deployments and resolvers. `remove.json` supplies the typed request, including limits and expected balances. `state.json` contains the public snapshots used to plan it. Supply raw IDs in the shell variables.

```bash
spel interface build --idl amm-idl.json --crate programs/amm/core --out amm.actor.json
spel plan --interface amm.actor.json --profile network.json --snapshot state.json \
  --root "$POOL@$AMM" --signer "$USER_LP" --fee-payer "$PAYER" \
  --message RemoveLiquidityChecked --request remove.json --out removal.plan.json
spel simulate --plan removal.plan.json
spel submit --plan removal.plan.json
```

The current CLI provides the IDL generator and manual preview above. The proposed commands would share one codec and planner with generated clients. Simulation uses the named deployment and can check the state at simulation time. At submission the guest checks the live conditions again. [Current command list][cli-doc] · [Wallet measurement][wallet-measure] · [Token condition checks][checked-guard]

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

The fork removal uses the pool and config under AMM. Under Token it uses two vaults, three user holdings, and the LP definition. It also uses the pool account under the recording oracle. The recipe reads the vault addresses from pool state. It identifies two output holdings and the source that authorizes the LP burn. A checked removal also specifies expected balances and output amounts. At execution, AMM and Token each enforce the conditions they own. [AMM reads][amm-reads] · [Checked removal fields][checked-types]

The proposed JSON fragment describes one role. The full recipe must supply the other roles. The caller supplies the signer list separately.

```json
{
  "version": 1,
  "idl_sha256": "<fingerprint of the generated AMM IDL>",
  "messages": {
    "RemoveLiquidityChecked": {
      "entry": "root",
      "recipe": "amm.checked_removal",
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

- An application-defined limit on spend authority for a single call. rc3 already scopes the private payer’s `FeeOnly` witness to the fee entry. [Executor fee test][rc3-fee]
- Guaranteed immediate delivery without inherited grants.
- Continuation storage that exists only for the current transaction.
- Proof-backed reads of staged public state.

**Stable release update.** The list above uses rc3. Stable 0.4.0 and 0.4.1 already let a sender require synchronous delivery with an empty grant set and no PDA seeds. A 0.4.1 client should show the signing zone and the exact actor grants the root receives, including the program when one account holds several actor states. [Stable handler types](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/state_machine/core/src/program/mod.rs#L346-L451) · [Wallet signing and mixed sends](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Tools-and-Wallets#sign-and-submit-on-lez-041)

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
[lez-tx]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state.rs#L1165-L1216
[lez-messages]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/program/mod.rs#L269-L370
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
[rc3-release]: https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3
[rc3-fee]: https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lee/state_machine/core/src/execution_state/tests.rs#L1653-L1742
[preview-json]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/send.rs#L440-L452
[admin-handler]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/config.rs#L10-L100
[native-guest]: https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/methods/guest/src/bin/amm.rs
[checked-message-variants]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/core/src/message.rs#L88-L112
[checked-idl]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/artifacts/amm-idl.json
[legacy-macros]: https://github.com/logos-co/spel/blob/c6f73ce21e4805f8430f03afdbdedf0b7e479a5e/docs/reference/macros.md
[legacy-state]: https://github.com/logos-co/spel/blob/c6f73ce21e4805f8430f03afdbdedf0b7e479a5e/docs/reference/extensions.md#L196-L216
[retired-macros]: https://github.com/logos-co/spel/commit/a9c699fc636eedccd875013bbf17b71bd61e6fb0
[actor-idl-doc]: https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/docs/reference/idl.md#L109-L130
[checked-removal-test]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/integration_tests/tests/amm.rs#L983-L1030
[checked-state]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/core/src/state.rs#L36-L64
[rc3-oracle-call]: https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/amm/src/settlement.rs#L17-L29
[rc3-amm-tests]: https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/amm.rs
[clock-rollback]: https://github.com/logos-blockchain/lez-programs/blob/c8c7b34b4cf9a711bbdad71481dee7be774ada1b/programs/integration_tests/tests/amm.rs#L840-L860
[checked-read-code]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/src/reads.rs#L43-L115
[checked-settlement]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/src/remove.rs#L73-L165
[checked-finish]: https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/amm/src/settlement.rs#L16-L52
