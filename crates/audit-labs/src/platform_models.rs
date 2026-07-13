//! Labs 21–28: simplified platform trust models.
//!
//! These models do not import chain SDKs. They isolate the security property
//! so learners can reason before using full validators/test environments.

use std::collections::HashMap;

pub type Key = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformError {
    WrongOwner,
    WrongProgram,
    WrongMint,
    Unauthorized,
    RemoteFailure,
    UnknownReply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolanaAccountModel {
    pub key: Key,
    pub owner_program: Key,
    pub data_value: u64,
}

/// Lab 21 vulnerable: typed-looking bytes are trusted without their owner.
#[must_use]
pub fn solana_read_without_owner(account: SolanaAccountModel) -> u64 {
    account.data_value
}

pub fn solana_read_with_owner(
    account: SolanaAccountModel,
    expected_program: Key,
) -> Result<u64, PlatformError> {
    if account.owner_program != expected_program {
        return Err(PlatformError::WrongOwner);
    }
    Ok(account.data_value)
}

/// Lab 22 vulnerable custom seed encoding: decimal text concatenation makes
/// `(1, 23)` and `(12, 3)` identical. Real platform derivation uses seed
/// slices, but custom pre-hashing/encoding can recreate this bug.
#[must_use]
pub fn ambiguous_seed(user: u64, vault: u64) -> String {
    format!("{user}{vault}")
}

#[must_use]
pub fn domain_separated_seed(user: u64, vault: u64) -> String {
    format!("user:{user}:vault:{vault}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgramModel {
    Token,
    Attacker,
}

/// Lab 23 vulnerable: forwards a vault signer to a selected program.
#[must_use]
pub fn cpi_with_arbitrary_program(program: ProgramModel, signer_power: u64) -> u64 {
    match program {
        ProgramModel::Token | ProgramModel::Attacker => signer_power,
    }
}

pub fn cpi_with_validated_program(
    program: ProgramModel,
    signer_power: u64,
) -> Result<u64, PlatformError> {
    if program != ProgramModel::Token {
        return Err(PlatformError::WrongProgram);
    }
    Ok(signer_power)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenAccountModel {
    pub authority: Key,
    pub mint: Key,
    pub amount: u64,
}

/// Lab 24 vulnerable: checks authority but not the asset mint.
pub fn token_balance_without_mint(
    token: TokenAccountModel,
    authority: Key,
) -> Result<u64, PlatformError> {
    if token.authority != authority {
        return Err(PlatformError::Unauthorized);
    }
    Ok(token.amount)
}

pub fn token_balance_with_mint(
    token: TokenAccountModel,
    authority: Key,
    mint: Key,
) -> Result<u64, PlatformError> {
    if token.mint != mint {
        return Err(PlatformError::WrongMint);
    }
    token_balance_without_mint(token, authority)
}

/// Lab 25: in a NEAR-style call chain, signer is the original user and
/// predecessor is the immediate contract. Using signer authorizes a deputy's
/// attacker-chosen action.
#[must_use]
pub fn near_authorize_signer(signer: Key, admin: Key) -> bool {
    signer == admin
}

#[must_use]
pub fn near_authorize_predecessor(predecessor: Key, admin: Key) -> bool {
    predecessor == admin
}

/// Lab 26 vulnerable: finalization ignores callback caller and remote result.
#[must_use]
pub fn near_finalize_unchecked(_caller: Key, _remote_succeeded: bool) -> bool {
    true
}

pub fn near_finalize_checked(
    caller: Key,
    current_contract: Key,
    remote_succeeded: bool,
) -> Result<(), PlatformError> {
    if caller != current_contract {
        return Err(PlatformError::Unauthorized);
    }
    if !remote_succeeded {
        return Err(PlatformError::RemoteFailure);
    }
    Ok(())
}

/// Lab 27 vulnerable: an address value equals admin, but no authorization has
/// been required from that address.
#[must_use]
pub fn soroban_admin_value_only(supplied_admin: Key, stored_admin: Key) -> bool {
    supplied_admin == stored_admin
}

pub fn soroban_admin_with_auth(
    supplied_admin: Key,
    stored_admin: Key,
    authorized_addresses: &[Key],
) -> Result<(), PlatformError> {
    if supplied_admin != stored_admin || !authorized_addresses.contains(&stored_admin) {
        return Err(PlatformError::Unauthorized);
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct ReplyBook {
    pub pending: HashMap<u64, Key>,
}

impl ReplyBook {
    /// Lab 28 vulnerable: constant reply ID overwrites the first operation.
    pub fn begin_constant_id(&mut self, recipient: Key) -> u64 {
        const REPLY_ID: u64 = 1;
        let _ = self.pending.insert(REPLY_ID, recipient);
        REPLY_ID
    }

    pub fn begin_unique(&mut self, reply_id: u64, recipient: Key) -> Result<(), PlatformError> {
        if self.pending.contains_key(&reply_id) {
            return Err(PlatformError::UnknownReply);
        }
        let _ = self.pending.insert(reply_id, recipient);
        Ok(())
    }

    pub fn resolve(&mut self, reply_id: u64) -> Result<Key, PlatformError> {
        self.pending
            .remove(&reply_id)
            .ok_or(PlatformError::UnknownReply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lab_21_solana_account_owner_is_provenance() {
        let forged = SolanaAccountModel {
            key: 7,
            owner_program: 99,
            data_value: 1_000,
        };
        assert_eq!(solana_read_without_owner(forged), 1_000);
        assert_eq!(
            solana_read_with_owner(forged, 42),
            Err(PlatformError::WrongOwner)
        );
    }

    #[test]
    fn lab_22_custom_seed_encoding_needs_boundaries() {
        assert_eq!(ambiguous_seed(1, 23), ambiguous_seed(12, 3));
        assert_ne!(domain_separated_seed(1, 23), domain_separated_seed(12, 3));
    }

    #[test]
    fn lab_23_cpi_target_must_be_validated_before_forwarding_power() {
        assert_eq!(cpi_with_arbitrary_program(ProgramModel::Attacker, 900), 900);
        assert_eq!(
            cpi_with_validated_program(ProgramModel::Attacker, 900),
            Err(PlatformError::WrongProgram)
        );
    }

    #[test]
    fn lab_24_token_authority_does_not_prove_mint() {
        let fake_asset = TokenAccountModel {
            authority: 1,
            mint: 99,
            amount: 1_000_000,
        };
        assert_eq!(token_balance_without_mint(fake_asset, 1), Ok(1_000_000));
        assert_eq!(
            token_balance_with_mint(fake_asset, 1, 42),
            Err(PlatformError::WrongMint)
        );
    }

    #[test]
    fn lab_25_near_signer_and_predecessor_are_different_trust() {
        let admin_user = 1;
        let attacker_controlled_deputy = 9;
        assert!(near_authorize_signer(admin_user, admin_user));
        assert!(!near_authorize_predecessor(
            attacker_controlled_deputy,
            admin_user
        ));
    }

    #[test]
    fn lab_26_near_callback_checks_origin_and_result() {
        assert!(near_finalize_unchecked(9, false));
        assert_eq!(
            near_finalize_checked(9, 42, true),
            Err(PlatformError::Unauthorized)
        );
        assert_eq!(
            near_finalize_checked(42, 42, false),
            Err(PlatformError::RemoteFailure)
        );
        assert_eq!(near_finalize_checked(42, 42, true), Ok(()));
    }

    #[test]
    fn lab_27_soroban_address_value_is_not_authorization() {
        assert!(soroban_admin_value_only(1, 1));
        assert_eq!(
            soroban_admin_with_auth(1, 1, &[9]),
            Err(PlatformError::Unauthorized)
        );
        assert_eq!(soroban_admin_with_auth(1, 1, &[1]), Ok(()));
    }

    #[test]
    fn lab_28_reply_id_must_bind_one_pending_operation() {
        let mut vulnerable = ReplyBook::default();
        let first = vulnerable.begin_constant_id(10);
        let second = vulnerable.begin_constant_id(20);
        assert_eq!(first, second);
        assert_eq!(vulnerable.resolve(first), Ok(20));

        let mut fixed = ReplyBook::default();
        assert_eq!(fixed.begin_unique(1, 10), Ok(()));
        assert_eq!(fixed.begin_unique(1, 20), Err(PlatformError::UnknownReply));
        assert_eq!(fixed.resolve(1), Ok(10));
    }
}
