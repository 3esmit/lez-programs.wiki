# Read the mixed_counter example

Two actors run the same guest program. The visitor’s private actor holds a personal visit count. A public actor holds the shared tally. The client chooses which actor runs on each side of the privacy boundary. The guest chooses what crosses it. The example is [pull request #17](https://github.com/3esmit/lez-programs/pull/17), from `research/private-mixed-example-20261208` into `refactor/lez-v0.4.x`.

## Guest program — what one visit means

Start at `visit`. Both actors read their own state as an eight-byte, little-endian unsigned integer, treating empty state as zero. Each uses checked addition. The root branch recognizes an initial call by `input.from.is_none()`. It requires a grant, decodes the destination, checks that it names a different account, and sends the unit value `()` to that actor under the same program. The serialized unit has an empty payload. The receiving branch accepts only a same-program sender with an empty message and increments its own current tally. The unit test starts the receiver at 41 and checks for 42.

`programs/mixed_counter/methods/guest/src/bin/mixed_counter.rs`

```rust
//! A signed root counts its visits and sends one unit message to a second tally.
//! The caller chooses private execution for the first actor and public execution for the second.
use lee_core::{
    account::{AccountId, Actor},
    program::{ReceiveInput, Response},
};

lee_core::actor_entrypoint!(raw visit);

fn visit(input: &ReceiveInput) -> Response {
    let previous = if input.pre_state.is_empty() {
        0
    } else {
        u64::from_le_bytes(input.pre_state.as_ref().try_into().expect("invalid tally"))
    };
    let next = previous.checked_add(1).expect("tally overflow");
    let updated = Response::set_state(next.to_le_bytes().to_vec());

    if input.from.is_none() {
        assert!(
            input.is_authorized(),
            "visit requires the root account grant"
        );
        let counter: AccountId =
            borsh::from_slice(&input.message).expect("expected counter address");
        assert_ne!(counter, input.receiver.account_id, "expected two actors");
        let to = Actor::new(counter, input.receiver.program_account_id);
        // The public side receives no visitor count or canonical private address in the payload.
        updated.send_sync(to, &())
    } else {
        assert!(
            input.from_own_program() && input.message.is_empty(),
            "invalid increment"
        );
        updated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_uses_the_receivers_current_tally() {
        let program = AccountId::new([1; 32]);
        let input = ReceiveInput {
            receiver: Actor::new(AccountId::new([2; 32]), program),
            from: Some(Actor::new(AccountId::new([3; 32]), program)),
            message: Vec::new(),
            grants: Default::default(),
            pre_state: 41_u64.to_le_bytes().to_vec().into(),
        };
        assert_eq!(
            visit(&input).post_state.expect("new tally").as_ref(),
            42_u64.to_le_bytes()
        );
    }
}
```

## Wallet client — who participates and pays

The four arguments identify the guest binary, deployed program, owned private visitor, and funded public tally. After synchronizing, the client reads the private tally and sets the public tally account as the fee payer. The actor list has three entries because the wallet needs a separate view of the payer’s native balance to price the fee. In `send_privacy_preserving_tx`, root index `0` selects the private visitor. Its root message contains the public tally address. After inclusion the client synchronizes again and checks that the private tally increased by one.

`programs/mixed_counter/client/src/main.rs`

```rust
//! Arguments: guest binary, deployed program header, owned private visitor, funded public tally.
use anyhow::{ensure, Context, Result};
use lee::{privacy_preserving_transaction::circuit::ProgramCatalog, program::Program, AccountId};
use wallet::{account::AccountIdWithPrivacy, AccountIdentity, FeeParams, WalletCore};

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [file, program, private, public] = args.as_slice() else {
        anyhow::bail!("expected: GUEST PROGRAM PRIVATE_VISITOR PUBLIC_TALLY");
    };
    let (program, private, public): (AccountId, AccountId, AccountId) =
        (program.parse()?, private.parse()?, public.parse()?);
    let catalog = ProgramCatalog::from([(program, Program::new(std::fs::read(file)?.into())?)]);
    let mut wallet = WalletCore::from_env()?;
    wallet.sync_to_latest_block().await?;
    let read_private = |wallet: &WalletCore<_>| -> Result<u64> {
        let account = wallet.get_account_private(private).unwrap_or_default();
        let state = account.data.actor_state(program);
        Ok(if state.is_empty() {
            0
        } else {
            u64::from_le_bytes(state.as_ref().try_into().context("invalid private tally")?)
        })
    };
    let before = read_private(&wallet)?;
    println!("Private tally before: {before}");
    wallet.set_fee_params(FeeParams {
        payer: Some(AccountIdWithPrivacy::Public(public)),
        ..FeeParams::default()
    });
    let actors = vec![
        AccountIdentity::PrivateOwned(private).select_program_actor_state(program),
        AccountIdentity::Public(public).select_program_actor_state(program),
        // Fee pricing reads the payer's native balance from its declared actor views.
        AccountIdentity::Public(public).balance(),
    ];
    let (hash, _) = wallet
        .send_privacy_preserving_tx(actors, 0, borsh::to_vec(&public)?, &catalog)
        .await?;
    println!("Submitted {hash}");
    let (_, block) = wallet.poll_transaction(hash).await?;
    wallet.sync_to_block(block).await?;
    let after = read_private(&wallet)?;
    println!("Block {block}. Private tally after: {after}");
    ensure!(
        before.checked_add(1) == Some(after),
        "private tally did not increase"
    );
    Ok(())
}
```

## Integration test — what happens without permission?

The test deploys either the packaged guest selected by `MIXED_COUNTER_GUEST` or the embedded guest image. It submits two authorized, blinded visits. After each, it settles the expected private state and checks the public tally. The final call supplies a private witness without granting the visitor’s authority. The call fails and the public tally stays at two. This distinguishes the ability to supply private state from permission to change it.

`programs/integration_tests/tests/mixed_counter.rs`

```rust
//! Set MIXED_COUNTER_GUEST to test the same packaged image used for deployment.
use integration_tests::{
    deploy, key,
    private::{PrivateAccount, PrivateCall},
};
use lee_core::account::Actor;

fn guest() -> &'static [u8] {
    match std::env::var_os("MIXED_COUNTER_GUEST") {
        Some(path) => Box::leak(
            std::fs::read(path)
                .expect("read packaged guest")
                .into_boxed_slice(),
        ),
        None => mixed_counter_methods::MIXED_COUNTER_ELF,
    }
}

#[test]
fn a_private_visit_updates_both_tallies() {
    let guest = guest();
    let (mut state, ids) = deploy(&[guest]);
    let program = ids[0];
    let public = key(4);
    let counter = Actor::new(public.account_id(), program);
    let mut visitor = PrivateAccount::new(2);
    let root = Actor::new(visitor.id(), program);

    for n in 1_u64..=2 {
        PrivateCall::to(root, &counter.account_id)
            .authorized(&visitor)
            .public(counter)
            .signer(&public)
            .blinded()
            .submit(&mut state, &[(program, guest)])
            .expect("both actors run");
        visitor.settle(&state, program, n.to_le_bytes().to_vec());
        assert_eq!(
            state
                .get_account_by_id(counter.account_id)
                .data
                .actor_state(program)
                .as_ref(),
            n.to_le_bytes()
        );
    }

    assert!(PrivateCall::to(root, &counter.account_id)
        .witnessed(&visitor)
        .public(counter)
        .blinded()
        .submit(&mut state, &[(program, guest)])
        .is_err());
    assert_eq!(
        state
            .get_account_by_id(counter.account_id)
            .data
            .actor_state(program)
            .as_ref(),
        2_u64.to_le_bytes()
    );
}
```

The recorded local tests used development receipts. The separate visit in LEZ block **10052** exercised normal proving and settled both tallies on public testnet. [Walk through the recorded visit](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transaction-Flow).

[Learning path](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Transactions) | [Previous · Weak points and limits](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Weak-Points) | [Next · Pull requests and code status](https://github.com/3esmit/lez-programs/wiki/LEZ-041-Private-Pull-Requests)
