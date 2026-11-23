//! Native host adapter for the six historical AMM scenario suites.
use lee_core::{
    account::{AccountData, AccountId, Actor, ActorState},
    execution_state::{
        ExecutionEnvironment, ExecutionError, PublicExecutionContext, TransactionEntry,
        TransitionView, WholeExecution,
    },
    program::{ReceiveInput, TransactionEvent, Transition},
    RootCall, SenderPresentation,
};
use std::{
    collections::BTreeMap,
    panic::{catch_unwind, AssertUnwindSafe},
};
// Test cases supply signer IDs. The fixture does not verify signatures.
pub type FixtureSigner = u8;
pub fn key(n: u8) -> FixtureSigner {
    n
}
pub fn account(k: &FixtureSigner) -> AccountId {
    AccountId::new([*k; 32])
}
#[derive(Debug)]
pub enum FixtureError {
    Guest(String),
    Engine(ExecutionError),
}
impl From<ExecutionError> for FixtureError {
    fn from(e: ExecutionError) -> Self {
        Self::Engine(e)
    }
}
pub fn assert_refused<T: std::fmt::Debug>(result: &Result<T, FixtureError>, reason: &str) {
    assert!(
        matches!(result,Err(FixtureError::Guest(s)) if s.contains(reason)),
        "expected guest refusal {reason}, got {result:?}"
    );
}
#[derive(Clone)]
pub struct NativeFixture {
    data: BTreeMap<AccountId, AccountData>,
    targets: BTreeMap<AccountId, u8>,
}
pub struct HostAccount {
    pub data: AccountData,
}
impl NativeFixture {
    pub fn get_account_by_id(&self, id: AccountId) -> HostAccount {
        HostAccount {
            data: self.data.get(&id).cloned().unwrap_or_default(),
        }
    }
    pub fn force_insert_account(&mut self, id: AccountId, v: HostAccount) {
        self.data.insert(id, v.data);
    }
}
pub fn deploy(entries: &[u8]) -> (NativeFixture, Vec<AccountId>) {
    let p: Vec<_> = entries.iter().map(|i| (account(&(30 + i)), *i)).collect();
    (deploy_at(&p), p.iter().map(|(a, _)| *a).collect())
}
pub fn deploy_at(entries: &[(AccountId, u8)]) -> NativeFixture {
    NativeFixture {
        data: BTreeMap::new(),
        targets: entries.iter().copied().collect(),
    }
}
impl ExecutionEnvironment for NativeFixture {
    type Error = FixtureError;
    fn handle_message(
        &mut self,
        i: &ReceiveInput,
        _: &TransitionView<'_>,
    ) -> Result<Transition, FixtureError> {
        let f = match self.targets[&i.receiver.program_account_id] {
            1 => amm_program::handle_message,
            2 => token_program::handle_message,
            3 => super::oracle_handler::handle_message,
            4 => super::probe::handle_message,
            _ => panic!("unknown program"),
        };
        // Map the handlers' refusal messages to the error type the original tests inspect.
        catch_unwind(AssertUnwindSafe(|| f(i)))
            .map(|r| r.into_transition(i.clone()))
            .map_err(|p| {
                FixtureError::Guest(
                    p.downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| p.downcast_ref::<&str>().copied())
                        .unwrap_or("untyped guest panic")
                        .to_owned(),
                )
            })
    }
    fn public_actor_state(&mut self, actor: Actor) -> Result<ActorState, FixtureError> {
        Ok(self
            .get_account_by_id(actor.account_id)
            .data
            .actor_state(actor.program_account_id)
            .clone())
    }
    fn admits(&mut self, _: AccountId) -> Result<bool, FixtureError> {
        Ok(true)
    }
    fn present(&mut self, _: Actor) -> Result<SenderPresentation, FixtureError> {
        Ok(SenderPresentation::Canonical)
    }
}
// Commit only after the executor finishes the transaction. It returns entries for
// the actor states it loaded. An account can also contain unrelated actor states.
pub fn submit(
    st: &mut NativeFixture,
    root: Actor,
    actors: &[Actor],
    signers: &[&FixtureSigner],
    msg: &impl borsh::BorshSerialize,
) -> Result<Vec<TransactionEvent>, FixtureError> {
    let run = WholeExecution::new(
        PublicExecutionContext::new(actors.iter().copied(), signers.iter().map(|k| account(k))),
        TransactionEntry::Sync(RootCall {
            to: root,
            message: borsh::to_vec(msg).unwrap(),
        }),
        vec![],
        None,
        &[],
    )?
    .execute(st)?
    .public;
    for (id, data) in run.accounts {
        let host = st.data.entry(id).or_default();
        for (p, s) in data.actor_states {
            host.set_actor_state(p, s);
        }
    }
    Ok(run
        .events
        .into_iter()
        .map(|(actor, event)| TransactionEvent {
            account_id: actor.program_account_id,
            event,
        })
        .collect())
}
