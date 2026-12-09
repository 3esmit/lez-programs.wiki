# How can SPEL help a client compose actor calls?

A wallet can prepare a request with the right actors and message bytes. The receiving actors check their current state when the transaction runs. SPEL can help the client encode the message, list the participants, and interpret a refusal.

## What each layer can enforce

| Layer | Research result | Who enforces the rule? |
| --- | --- | --- |
| Application | The AMM coordinator saves the next step and checks each reply. It uses the existing Token Program. | The AMM checks the sender, phase, price, and user limits. [Coordinator implementation](https://github.com/3esmit/lez-programs/pull/16) |
| Token Program | The fork adds conditional commands and an atomic callback in separate prototypes. The fork tested them on `616256b9`. | Token checks local conditions or requires a credit acknowledgment. The AMM checks its own settlement rules. [Checked commands](https://github.com/3esmit/lez-programs/pull/15) · [Atomic callback](https://github.com/3esmit/lez-programs/pull/13) |
| SPEL and wallet | The design proposes one encoder and one participant planner for the CLI and generated clients. | The proposed planner would detect unresolved roles and mismatched deployments before submission. Declaring an actor grants no spend authority. [SPEL design](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x) |
| LEZ runtime | The research proposes rules that apply across programs, including programs from different authors. | The executor would enforce each rule. Any private path that uses it would need equivalent proof checks. [Runtime improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements) |

## What the rc3 wallet and SPEL already do

The wallet can measure a public send and refuse a predicted revert before submission. A normal send can skip measurement when both gas and fee limits are explicit. Wallet dry-run mode still measures and returns before submission. The public report includes cycles, signed transaction size, fees, and any revert reason. The private report includes public-part cycles, fee headroom, and pre-root claims. Its cycle count covers only the public part. [Wallet measurement](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2186-L2207) · [Report fields](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/fees.rs#L42-L75)

SPEL’s `--dry-run=json` prints the actor plan and message bytes. In a normal send, the CLI reports either a wallet refusal or the state changes it observes after inclusion. Its exit code `2` covers a simulated refusal and an included transaction with no observed actor change. The latter yields a transaction hash. A state difference alone cannot establish the application result. [CLI output](https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/src/send.rs#L582-L634) · [Outputs and exit codes](https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/docs/reference/cli.md#L153-L198)

## Sign and submit on LEZ 0.4.1

**Choose the zone before signing.** `WalletCore::zone()` resolves the wallet's optional `zone_id` pin or queries the sequencer's `getZoneId` RPC, then caches the result for that wallet instance. The RPC returns the head state's signing zone. Use it for the zone argument to `WitnessSet::sign` when constructing a public or privacy-preserving transaction by hand. A new genesis on the same channel can have a different zone. The deployment example shows the updated public call. [Wallet configuration](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/config.rs) · [Wallet signing](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/lib.rs) · [RPC](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/sequencer/service/rpc/src/lib.rs) · [Deployment example](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/examples/program_deployment/README.md)

**Include the fee actor.** In the 0.4.1 counter, the public tally and fee payer shared an account. Selecting only the tally's program left the wallet unable to price the reserve. Adding the same account under the native balance program gave the wallet the fee state it needed. The trader used a public payer for the mixed swap as well. [Counter client](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Mixed-Counter-Code) · [Transaction flow](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow)

**Recover a private update.** The circuit shuffles the commitments separately from the encrypted notes. During discovery or sync the wallet tries the message's candidate commitments, decrypts with each candidate and accepts an account state only when its recomputed commitment matches that candidate. A client that pairs a note with the commitment at the same index can miss its update. [Circuit output](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lee/privacy_preserving_circuit/src/output.rs) · [Wallet discovery and sync](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/wallet/src/storage/key_chain.rs)

In the mixed-transaction study, SPEL 0.8.1 could select private actors, load guest binaries and invoke the wallet proof path. The swap client supplied fresh address openings for the private holdings and used the existing AMM instruction. The public root could address each private holding under its blinded alias. [SPEL send at the tested pin](https://github.com/logos-co/spel/blob/2258072f167dbde78ce0d5566bcc5b06ed8b4675/spel-cli/src/send.rs) · [Mixed swap client](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Pull-Requests)

**Embed a sequencer.** Prepare its home once with `sequencer_ffi_setup(home, args_json, out_channel_public_key)`. Start it with `sequencer_ffi_start_sequencer(runtime, home, overrides_json)`. This replaces 0.4.0's config-path start. The config can omit `home`. JSON overrides select the CLI start options without reading `SEQUENCER_*` environment variables. The embedded service exposes RPC and the operations endpoints `/ping`, `/health` and `/metrics`. `sequencer_ffi_is_healthy` checks sequencer task health, excluding optional gossip. The operations server holds a weak reference to the sequencer and reports `stopping` after the handle is gone. This lets the embedded host shut down with a pending health connection. [Shutdown fix](https://github.com/logos-blockchain/logos-execution-zone/commit/98866be51) · [0.4.0 C interface](https://github.com/logos-blockchain/logos-execution-zone/blob/a255b42c0fc80d1cb219454a3a1f5ec3b5d92115/lez/core_ffi/core_ffi.h) · [0.4.1 C interface](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/core_ffi/core_ffi.h) · [Config defaults](https://github.com/logos-blockchain/logos-execution-zone/blob/347821138182b9daf09b5a8472ef003d959f51b2/lez/sequencer/core/src/config.rs)

## Example · Preview the participants for a reserve sync

This example uses the published AMM IDL and the oracle from the fork test. Set the shell variables to public account IDs and deployed program header addresses. Use the actor CLI at `c90ca0bc`. The command previews the request.

```bash
spel --idl artifacts/amm-idl.json --fee-payer "$PAYER" send \
  --root "$POOL@$AMM" --actor "$CONFIG@$AMM" \
  --actor "$VAULT_A@$TOKEN" --actor "$VAULT_B@$TOKEN" \
  --actor "$POOL@$ORACLE" --no-auto-actors --dry-run=json -- sync-reserves
```

The root message has tag 7 and encodes as one byte, `07`. The same pool account appears under two programs. AMM reads both vault holdings, records the reserves, and sends the price to the configured oracle. The request needs no holding signer. A real send needs a funded fee payer. A different oracle may need additional participants. [AMM IDL](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/artifacts/amm-idl.json#L209-L214) · [Reserve update](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/sync.rs#L7-L26) · [Oracle call](https://github.com/3esmit/lez-programs/blob/3e93f62520f9cc606ed67b82b38b87519e3bd30c/programs/amm/src/settlement.rs#L16-L51) · [CLI flags](https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/docs/reference/cli.md#L82-L106)

## Example · Simulate the same public request twice

In the checked Token prototype, a client prepares `SyncReservesChecked` with the expected vault balances. A user then transfers another 500 units of asset A into vault A. Token rejects the old request with `stale holding condition`. The failed sync preserves the earlier donation. A fresh request produces the same result as ordinary `SyncReserves`. [Guest test](https://github.com/3esmit/lez-programs/blob/c5f32b449e311c252fed361c0424f837d24afe5b/programs/integration_tests/tests/amm.rs#L1438-L1477)

Use this fixture to test the proposed SPEL simulation mode.

1. Prepare the request once. Record the message bytes and actor list.
2. Simulate it before the donation. Simulate those same bytes again after the donation.
3. Check the second report for the refusal. Check that neither simulation submits a transaction.

The remaining SPEL proposal would expose the wallet’s simulation report for the prepared request without submitting it. The user must approve a new quote if the application prepares a replacement. A simulation cannot reserve the state for a later submission. [Wallet report](https://github.com/logos-blockchain/logos-execution-zone/blob/bafd07be0701398f9bc435f73ab05e9a7936c301/lez/wallet/src/lib.rs#L2269-L2318) · [SPEL design and acceptance tests](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x)

The reviewed SPEL branch identifies its packages as `0.7.0`. Commit `c90ca0bc` targets LEZ `v0.4.0-rc3` at `bafd07be`. The fork fixtures used SPEL `dbb6aec` and LEZ `616256b9`. Repeat them on rc3 to establish equivalent behavior or compare costs. [SPEL dependency pins](https://github.com/logos-co/spel/blob/c90ca0bc16c07c89d16425dd28a5f6a2d8428801/spel-cli/Cargo.toml#L11-L19) · [rc3 release](https://github.com/logos-blockchain/logos-execution-zone/releases/tag/v0.4.0-rc3) · [SPEL and AMM revisions](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x#scope-and-revisions)

## What the earlier actor protocol roadmap adds

The original roadmap identified twelve changes. The proposals below group them by implementation layer. A declaration in an interface file helps the client construct a request. The guest and executor must still enforce the actual rules. [Original priorities and specifications](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Protocol-Roadmap#recommended-runtime-sdk-and-idl-changes)

| Layer | Proposed changes |
| --- | --- |
| Guest libraries | Standardize authenticated continuations and reentry guards. Give delivery modes explicit names. Generate state-machine code when several programs need the same rules. |
| Interface definition | Version the message envelope. Declare sender and authority requirements, expected effects, and the capabilities that each actor interface offers. |
| Executor and tools | Specify the asynchronous mailbox lifecycle. Use existing wallet measurements. Add an observed delivery trace and separate proof-cost measurements. Evaluate batched reads that preserve each state owner’s checks. |

The later SPEL study places the codec and public planner first. It reserves executor and proof changes for guarantees that libraries cannot provide. The earlier roadmap also calls for hybrid tests that compare whole execution, private proofs, and public replay. [SPEL scope and priorities](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x) · [Runtime acceptance tests](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements)

## What should SPEL provide first?

1. Share one Borsh encoder between the CLI and generated clients. Check existing request, state, and event bytes before changing the interface.
2. Give each role a full actor identity. Show the caller which accounts sign and which actors participate under those accounts.
3. Keep plan previews, simulations, submissions, and observed results distinguishable. If the wallet only reports inclusion, the application result can remain unknown.
4. Generate typed Rust clients from the same plan. Add C bindings after both clients and the CLI produce the same bytes.
5. Try the sender and phase checks in two real guests before extracting common helpers. Applications retain their own permission and settlement rules.

The rc3 proposals for required delivery with limited authority, temporary continuation frames and proof-backed state reads require executor rules. The stable executor already supports an immediate synchronous call with only the grants the caller attaches and authority from applicable seeds. [Stable callback rules](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements#example--require-a-callback-while-limiting-its-authority) [Runtime improvements](https://github.com/3esmit/lez-programs/wiki/LEZ-Runtime-Improvements)

For a cost comparison, use identical inputs and runtime revisions. Measure deliveries, transaction size, cycles, fees, and stale retries. Production proof cost requires a separate measurement. The program fixtures establish behavior in development mode. No benchmark in this research ranks the alternatives by cost. [SPEL acceptance criteria](https://github.com/3esmit/lez-programs/wiki/SPEL-Actor-Composition-for-LEZ-0-4-x#delivery-and-acceptance)

[Research index](https://github.com/3esmit/lez-programs/wiki/LEZ-Actor-Model-Research)
