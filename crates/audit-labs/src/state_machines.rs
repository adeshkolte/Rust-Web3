//! Labs 15–20: state transitions, async workflows and reentrancy models.

use std::collections::HashMap;

pub type OperationId = u64;
pub type Key = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowError {
    InvalidTransition,
    InsufficientBalance,
    AlreadyInitialized,
    WrongVersion,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WithdrawalState {
    Pending { amount: u64 },
    Paid,
    Refunded,
}

#[derive(Debug, Default)]
pub struct WithdrawalBook {
    pub states: HashMap<OperationId, WithdrawalState>,
    pub paid_total: u64,
}

impl WithdrawalBook {
    /// Lab 15 vulnerable: pays based on caller-supplied amount and overwrites a
    /// terminal state, so the same operation can finalize twice.
    pub fn finalize_without_transition_check(&mut self, id: OperationId, amount: u64) {
        self.paid_total = self.paid_total.saturating_add(amount);
        let _ = self.states.insert(id, WithdrawalState::Paid);
    }

    pub fn finalize_once(&mut self, id: OperationId) -> Result<(), FlowError> {
        let Some(state) = self.states.get_mut(&id) else {
            return Err(FlowError::InvalidTransition);
        };
        let WithdrawalState::Pending { amount } = *state else {
            return Err(FlowError::InvalidTransition);
        };
        self.paid_total = self.paid_total.saturating_add(amount);
        *state = WithdrawalState::Paid;
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct AsyncLedger {
    pub available: u64,
    pub pending: HashMap<OperationId, u64>,
}

impl AsyncLedger {
    /// Lab 16 vulnerable: debit commits when a remote transfer is merely
    /// scheduled; a later failure has no compensation.
    pub fn schedule_without_pending(&mut self, amount: u64) -> Result<(), FlowError> {
        self.available = self
            .available
            .checked_sub(amount)
            .ok_or(FlowError::InsufficientBalance)?;
        Ok(())
    }

    pub fn begin(&mut self, id: OperationId, amount: u64) -> Result<(), FlowError> {
        if self.pending.contains_key(&id) {
            return Err(FlowError::InvalidTransition);
        }
        self.available = self
            .available
            .checked_sub(amount)
            .ok_or(FlowError::InsufficientBalance)?;
        let _ = self.pending.insert(id, amount);
        Ok(())
    }

    pub fn resolve(&mut self, id: OperationId, remote_succeeded: bool) -> Result<(), FlowError> {
        let amount = self
            .pending
            .remove(&id)
            .ok_or(FlowError::InvalidTransition)?;
        if !remote_succeeded {
            self.available = self.available.saturating_add(amount);
        }
        Ok(())
    }
}

/// Lab 17 vulnerable model: every reentrant frame observes the old balance
/// because effects are applied after all external interactions.
#[must_use]
pub fn transferred_before_effect(balance: u64, request: u64, reentries: u64) -> u64 {
    if request > balance {
        return 0;
    }
    request.saturating_mul(reentries.saturating_add(1))
}

/// Fixed model: debit occurs before control transfer; later frames see the
/// reduced balance. This function returns the total possible transfer.
#[must_use]
pub fn transferred_after_effect(mut balance: u64, request: u64, reentries: u64) -> u64 {
    let mut transferred = 0_u64;
    for _ in 0..=reentries {
        let Some(next) = balance.checked_sub(request) else {
            break;
        };
        balance = next;
        transferred = transferred.saturating_add(request);
    }
    transferred
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub admin: Option<Key>,
}

impl Config {
    /// Lab 18 vulnerable: any later caller can overwrite admin.
    pub fn initialize_again(&mut self, admin: Key) {
        self.admin = Some(admin);
    }

    pub fn initialize_once(&mut self, admin: Key) -> Result<(), FlowError> {
        if self.admin.is_some() {
            return Err(FlowError::AlreadyInitialized);
        }
        self.admin = Some(admin);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionedState {
    pub version: u8,
    pub credits: u64,
}

impl VersionedState {
    /// Lab 19 vulnerable: running twice applies the credit twice.
    pub fn migrate_without_version_guard(&mut self) {
        self.credits = self.credits.saturating_add(10);
        self.version = 2;
    }

    pub fn migrate_v1_to_v2(&mut self) -> Result<(), FlowError> {
        if self.version != 1 {
            return Err(FlowError::WrongVersion);
        }
        self.credits = self.credits.saturating_add(10);
        self.version = 2;
        Ok(())
    }
}

/// Lab 20 vulnerable: emergency pause blocks the only user exit.
pub fn exit_blocked_by_pause(paused: bool) -> Result<(), FlowError> {
    if paused {
        return Err(FlowError::Paused);
    }
    Ok(())
}

/// A design-specific safer policy: new risk is blocked but exit remains open.
#[must_use]
pub fn operation_allowed(paused: bool, is_risk_reducing_exit: bool) -> bool {
    !paused || is_risk_reducing_exit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lab_15_terminal_state_cannot_finalize_twice() {
        let mut vulnerable = WithdrawalBook::default();
        let _ = vulnerable
            .states
            .insert(7, WithdrawalState::Pending { amount: 30 });
        vulnerable.finalize_without_transition_check(7, 30);
        vulnerable.finalize_without_transition_check(7, 30);
        assert_eq!(vulnerable.paid_total, 60);

        let mut fixed = WithdrawalBook::default();
        let _ = fixed
            .states
            .insert(7, WithdrawalState::Pending { amount: 30 });
        assert_eq!(fixed.finalize_once(7), Ok(()));
        assert_eq!(fixed.finalize_once(7), Err(FlowError::InvalidTransition));
        assert_eq!(fixed.paid_total, 30);
    }

    #[test]
    fn lab_16_remote_failure_needs_compensation() {
        let mut vulnerable = AsyncLedger {
            available: 100,
            pending: HashMap::new(),
        };
        assert_eq!(vulnerable.schedule_without_pending(40), Ok(()));
        assert_eq!(vulnerable.available, 60);

        let mut fixed = AsyncLedger {
            available: 100,
            pending: HashMap::new(),
        };
        assert_eq!(fixed.begin(1, 40), Ok(()));
        assert_eq!(fixed.resolve(1, false), Ok(()));
        assert_eq!(fixed.available, 100);
    }

    #[test]
    fn lab_17_effect_before_interaction_limits_reentry() {
        assert_eq!(transferred_before_effect(100, 60, 1), 120);
        assert_eq!(transferred_after_effect(100, 60, 1), 60);
    }

    #[test]
    fn lab_18_initializer_cannot_be_replayed() {
        let mut vulnerable = Config::default();
        vulnerable.initialize_again(1);
        vulnerable.initialize_again(9);
        assert_eq!(vulnerable.admin, Some(9));

        let mut fixed = Config::default();
        assert_eq!(fixed.initialize_once(1), Ok(()));
        assert_eq!(fixed.initialize_once(9), Err(FlowError::AlreadyInitialized));
        assert_eq!(fixed.admin, Some(1));
    }

    #[test]
    fn lab_19_migration_runs_exactly_once() {
        let mut vulnerable = VersionedState {
            version: 1,
            credits: 100,
        };
        vulnerable.migrate_without_version_guard();
        vulnerable.migrate_without_version_guard();
        assert_eq!(vulnerable.credits, 120);

        let mut fixed = VersionedState {
            version: 1,
            credits: 100,
        };
        assert_eq!(fixed.migrate_v1_to_v2(), Ok(()));
        assert_eq!(fixed.migrate_v1_to_v2(), Err(FlowError::WrongVersion));
        assert_eq!(fixed.credits, 110);
    }

    #[test]
    fn lab_20_pause_policy_preserves_risk_reducing_exit() {
        assert_eq!(exit_blocked_by_pause(true), Err(FlowError::Paused));
        assert!(operation_allowed(true, true));
        assert!(!operation_allowed(true, false));
    }
}
