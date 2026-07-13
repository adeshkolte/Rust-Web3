//! Labs 09–14: authorization, replay and trust relationships.

use std::collections::HashSet;

pub type Key = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthError {
    Unauthorized,
    WrongDomain,
    Replay,
    WrongOwner,
    UntrustedTarget,
    DuplicateIdentity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdminState {
    pub configured_admin: Key,
    pub treasury: u64,
}

impl AdminState {
    /// Lab 09 vulnerable: equality between caller and a caller-supplied
    /// `claimed_admin` proves nothing about configured authority.
    pub fn withdraw_supplied_admin(
        &mut self,
        caller: Key,
        claimed_admin: Key,
        amount: u64,
    ) -> Result<(), AuthError> {
        if caller != claimed_admin {
            return Err(AuthError::Unauthorized);
        }
        self.treasury = self.treasury.saturating_sub(amount);
        Ok(())
    }

    pub fn withdraw_configured_admin(&mut self, caller: Key, amount: u64) -> Result<(), AuthError> {
        if caller != self.configured_admin {
            return Err(AuthError::Unauthorized);
        }
        self.treasury = self.treasury.saturating_sub(amount);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permit {
    pub signer: Key,
    pub domain: &'static str,
    pub recipient: Key,
    pub amount: u64,
    pub nonce: u64,
}

/// Lab 10 vulnerable model: a verifier that checks signer/action data but not
/// the deployment domain accepts an authorization copied to another domain.
#[must_use]
pub fn verify_without_domain(permit: &Permit, expected_signer: Key) -> bool {
    permit.signer == expected_signer && permit.amount > 0
}

pub fn verify_with_domain(
    permit: &Permit,
    expected_signer: Key,
    expected_domain: &str,
) -> Result<(), AuthError> {
    if permit.signer != expected_signer {
        return Err(AuthError::Unauthorized);
    }
    if permit.domain != expected_domain {
        return Err(AuthError::WrongDomain);
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct PermitBook {
    used: HashSet<(Key, u64)>,
}

impl PermitBook {
    /// Lab 11 vulnerable: validates but does not consume the nonce.
    #[must_use]
    pub fn accept_without_consuming(&self, permit: &Permit) -> bool {
        permit.amount > 0
    }

    pub fn accept_once(&mut self, permit: &Permit) -> Result<(), AuthError> {
        if !self.used.insert((permit.signer, permit.nonce)) {
            return Err(AuthError::Replay);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DataAccount {
    pub key: Key,
    pub owner_program: Key,
    pub authority: Key,
    pub value: u64,
}

/// Lab 12 vulnerable: authority matches, but bytes can come from an
/// attacker-owned program/account with attacker-defined meaning.
pub fn read_without_owner(account: DataAccount, authority: Key) -> Result<u64, AuthError> {
    if account.authority != authority {
        return Err(AuthError::Unauthorized);
    }
    Ok(account.value)
}

pub fn read_with_owner(
    account: DataAccount,
    authority: Key,
    expected_program: Key,
) -> Result<u64, AuthError> {
    if account.owner_program != expected_program {
        return Err(AuthError::WrongOwner);
    }
    read_without_owner(account, authority)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    TrustedToken,
    AttackerProgram,
}

/// Lab 13 vulnerable: trusts the selected target's success report.
#[must_use]
pub fn credit_from_arbitrary_target(target: Target, requested: u64) -> u64 {
    match target {
        Target::TrustedToken | Target::AttackerProgram => requested,
    }
}

pub fn credit_from_trusted_target(target: Target, actual_received: u64) -> Result<u64, AuthError> {
    if target != Target::TrustedToken {
        return Err(AuthError::UntrustedTarget);
    }
    Ok(actual_received)
}

/// Lab 14 vulnerable: two approvals can be the same identity.
#[must_use]
pub fn two_of_two_without_uniqueness(configured: [Key; 2], supplied: [Key; 2]) -> bool {
    configured.contains(&supplied[0]) && configured.contains(&supplied[1])
}

pub fn two_of_two_unique(configured: [Key; 2], supplied: [Key; 2]) -> Result<(), AuthError> {
    if supplied[0] == supplied[1] {
        return Err(AuthError::DuplicateIdentity);
    }
    if configured.contains(&supplied[0]) && configured.contains(&supplied[1]) {
        Ok(())
    } else {
        Err(AuthError::Unauthorized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lab_09_supplied_admin_allows_attacker() {
        let mut vulnerable = AdminState {
            configured_admin: 1,
            treasury: 100,
        };
        assert_eq!(vulnerable.withdraw_supplied_admin(9, 9, 40), Ok(()));
        assert_eq!(vulnerable.treasury, 60);

        let mut fixed = AdminState {
            configured_admin: 1,
            treasury: 100,
        };
        assert_eq!(
            fixed.withdraw_configured_admin(9, 40),
            Err(AuthError::Unauthorized)
        );
        assert_eq!(fixed.treasury, 100);
    }

    #[test]
    fn lab_10_missing_domain_allows_cross_deployment_replay() {
        let permit = Permit {
            signer: 1,
            domain: "chain-a:vault",
            recipient: 7,
            amount: 50,
            nonce: 3,
        };
        assert!(verify_without_domain(&permit, 1));
        assert_eq!(
            verify_with_domain(&permit, 1, "chain-b:vault"),
            Err(AuthError::WrongDomain)
        );
    }

    #[test]
    fn lab_11_nonce_must_be_consumed() {
        let permit = Permit {
            signer: 1,
            domain: "d",
            recipient: 7,
            amount: 50,
            nonce: 3,
        };
        let mut book = PermitBook::default();
        assert!(book.accept_without_consuming(&permit));
        assert!(book.accept_without_consuming(&permit));
        assert_eq!(book.accept_once(&permit), Ok(()));
        assert_eq!(book.accept_once(&permit), Err(AuthError::Replay));
    }

    #[test]
    fn lab_12_owner_provenance_is_separate_from_authority_field() {
        let forged = DataAccount {
            key: 8,
            owner_program: 99,
            authority: 1,
            value: 1_000_000,
        };
        assert_eq!(read_without_owner(forged, 1), Ok(1_000_000));
        assert_eq!(read_with_owner(forged, 1, 42), Err(AuthError::WrongOwner));
    }

    #[test]
    fn lab_13_arbitrary_target_can_forge_success() {
        assert_eq!(
            credit_from_arbitrary_target(Target::AttackerProgram, 500),
            500
        );
        assert_eq!(
            credit_from_trusted_target(Target::AttackerProgram, 0),
            Err(AuthError::UntrustedTarget)
        );
        assert_eq!(
            credit_from_trusted_target(Target::TrustedToken, 480),
            Ok(480)
        );
    }

    #[test]
    fn lab_14_duplicate_approver_bypasses_two_of_two() {
        assert!(two_of_two_without_uniqueness([1, 2], [1, 1]));
        assert_eq!(
            two_of_two_unique([1, 2], [1, 1]),
            Err(AuthError::DuplicateIdentity)
        );
        assert_eq!(two_of_two_unique([1, 2], [1, 2]), Ok(()));
    }
}
