//! Run public pool creation and redemption through the rc3 executor.
use amm_core::{
    compute_config_pda, compute_liquidity_token_pda, compute_lp_lock_holding_pda, compute_pool_pda,
    compute_protocol_fee_pda, compute_vault_pda, AmmConfig, Message as AmmMessage,
    MINIMUM_LIQUIDITY,
};
use lee_core::{
    account::{AccountId as Id, Actor, ActorState},
    execution_state::{
        ExecutionEnvironment, ExecutionError, PublicExecutionContext, TransactionEntry,
        TransitionView, WholeExecution,
    },
    program::{ReceiveInput, Response, Transition},
    RootCall, SenderPresentation,
};
use std::collections::BTreeMap;
use token_core::{Message as TokenMessage, TokenState};
const fn id(b: u8) -> Id {
    Id::new([b; 32])
}
const AMM: Id = id(10);
const TOKEN: Id = id(11);
const ORACLE: Id = id(12);
#[derive(Default)]
struct NativePrograms {
    data: BTreeMap<Actor, ActorState>,
    calls: usize,
}
impl ExecutionEnvironment for NativePrograms {
    type Error = ExecutionError;
    fn handle_message(
        &mut self,
        input: &ReceiveInput,
        _: &TransitionView<'_>,
    ) -> Result<Transition, ExecutionError> {
        self.calls += 1;
        let response = match input.receiver.program_account_id {
            TOKEN => token_program::handle_message(input),
            AMM => amm_program::handle_message(input),
            ORACLE => Response::keep_state(),
            _ => panic!("unexpected program"),
        };
        Ok(response.into_transition(input.clone()))
    }
    fn public_actor_state(&mut self, actor: Actor) -> Result<ActorState, ExecutionError> {
        Ok(self
            .data
            .get(&actor)
            .cloned()
            .unwrap_or_else(ActorState::empty))
    }
    fn admits(&mut self, _: Id) -> Result<bool, ExecutionError> {
        Ok(true)
    }
    fn present(&mut self, _: Actor) -> Result<SenderPresentation, ExecutionError> {
        Ok(SenderPresentation::Canonical)
    }
}
impl NativePrograms {
    fn tx(&mut self, actors: &[Actor], root: Actor, auth: &[Id], msg: impl borsh::BorshSerialize) {
        self.calls = 0;
        let run = WholeExecution::new(
            PublicExecutionContext::new(actors.iter().copied(), auth.iter().copied()),
            TransactionEntry::Sync(RootCall {
                to: root,
                message: borsh::to_vec(&msg).unwrap(),
            }),
            vec![],
            None,
            &[],
        )
        .unwrap()
        .execute(self)
        .unwrap()
        .public;
        assert!(run.async_messages.is_empty());
        for (id, data) in run.accounts {
            for (p, s) in data.actor_states {
                self.data.insert(Actor::new(id, p), s);
            }
        }
        println!("{} native actor calls", self.calls);
    }
    fn balance(&self, id: Id) -> u128 {
        match TokenState::decode(self.data.get(&Actor::new(id, TOKEN)).unwrap()).unwrap() {
            TokenState::Holding(holding) => holding.balance,
            _ => panic!(),
        }
    }
}
#[test]
fn public_create_then_redeem() {
    let mut programs = NativePrograms::default();
    let owner = id(1);
    let a = id(2);
    let b = id(3);
    let user_a = id(4);
    let user_b = id(5);
    let user_lp = id(6);
    let config = compute_config_pda(AMM, owner, [0; 32]);
    let pool = compute_pool_pda(AMM, config, a, b);
    let vault_a = compute_vault_pda(AMM, pool, a);
    let vault_b = compute_vault_pda(AMM, pool, b);
    let mut actors = vec![
        Actor::new(config, AMM),
        Actor::new(pool, AMM),
        Actor::new(owner, AMM),
        Actor::new(pool, ORACLE),
    ];
    actors.extend(
        [
            a,
            b,
            user_a,
            user_b,
            user_lp,
            vault_a,
            vault_b,
            compute_liquidity_token_pda(AMM, pool),
            compute_lp_lock_holding_pda(AMM, pool),
            compute_protocol_fee_pda(AMM, config, a),
            compute_protocol_fee_pda(AMM, config, b),
        ]
        .into_iter()
        .map(|i| Actor::new(i, TOKEN)),
    );
    for (definition, holding) in [(a, user_a), (b, user_b)] {
        programs.tx(
            &actors,
            Actor::new(definition, TOKEN),
            &[definition, holding],
            TokenMessage::NewDefinition {
                name: "test".into(),
                total_supply: 1_000_000_000,
                mint_authority: None,
                holding,
            },
        );
    }
    programs.tx(
        &actors,
        Actor::new(owner, AMM),
        &[owner],
        AmmMessage::Initialize {
            nonce: [0; 32],
            config: AmmConfig {
                token_program_id: TOKEN,
                twap_oracle_program_id: ORACLE,
                authority: owner,
                swap_fee_bps: 30,
                protocol_fee_bps: 2000,
            },
        },
    );
    programs.tx(
        &actors,
        Actor::new(config, AMM),
        &[user_a, user_b, user_lp],
        AmmMessage::NewDefinition {
            config,
            definition_token_a_id: a,
            definition_token_b_id: b,
            user_holding_a: user_a,
            user_holding_b: user_b,
            user_holding_lp: user_lp,
            token_a_amount: 1_000_000,
            token_b_amount: 2_000_000,
            deadline: u64::MAX,
        },
    );
    assert_eq!(
        (programs.balance(vault_a), programs.balance(vault_b)),
        (1_000_000, 2_000_000)
    );
    let initial = programs.balance(user_lp);
    assert!(initial > MINIMUM_LIQUIDITY);
    programs.tx(
        &actors,
        Actor::new(pool, AMM),
        &[user_lp],
        AmmMessage::RemoveLiquidity {
            user_holding_a: user_a,
            user_holding_b: user_b,
            user_holding_lp: user_lp,
            remove_liquidity_amount: initial,
            min_amount_to_remove_token_a: 1,
            min_amount_to_remove_token_b: 1,
            deadline: u64::MAX,
        },
    );
    assert_eq!(programs.balance(user_lp), 0);
    assert!(programs.balance(vault_a) < 1_000_000 && programs.balance(vault_b) < 2_000_000);
    assert_eq!(
        (
            programs.balance(vault_a) + programs.balance(user_a),
            programs.balance(vault_b) + programs.balance(user_b)
        ),
        (1_000_000_000, 1_000_000_000)
    );
}
