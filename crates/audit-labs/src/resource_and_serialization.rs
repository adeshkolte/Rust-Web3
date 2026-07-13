//! Labs 29–32: panics, resource bounds, encoding and expiry.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryError {
    EmptyInput,
    TooManyItems,
    InvalidEncoding,
    Replay,
}

/// Lab 29 vulnerable: direct indexing panics on attacker-controlled empty
/// input. The test catches the panic so the whole suite remains runnable.
#[must_use]
pub fn first_byte_panicking(input: &[u8]) -> u8 {
    input[0]
}

pub fn first_byte_checked(input: &[u8]) -> Result<u8, BoundaryError> {
    input.first().copied().ok_or(BoundaryError::EmptyInput)
}

/// Lab 30 vulnerable model: work grows directly with an attacker-controlled
/// batch and has no protocol maximum.
#[must_use]
pub fn process_unbounded(items: &[u64]) -> u64 {
    items.iter().copied().fold(0_u64, u64::saturating_add)
}

pub fn process_bounded(items: &[u64], max_items: usize) -> Result<u64, BoundaryError> {
    if items.len() > max_items {
        return Err(BoundaryError::TooManyItems);
    }
    Ok(process_unbounded(items))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    Deposit(u16),
    Withdraw(u16),
}

/// Lab 31 vulnerable: first two bytes are interpreted as an amount and any
/// trailing bytes/type meaning are ignored.
pub fn decode_amount_only(bytes: &[u8]) -> Result<u16, BoundaryError> {
    let prefix: [u8; 2] = bytes
        .get(..2)
        .ok_or(BoundaryError::InvalidEncoding)?
        .try_into()
        .map_err(|_| BoundaryError::InvalidEncoding)?;
    Ok(u16::from_le_bytes(prefix))
}

/// Fixed teaching codec: exactly three bytes, with an explicit discriminant.
pub fn decode_canonical(bytes: &[u8]) -> Result<Message, BoundaryError> {
    let full: [u8; 3] = bytes
        .try_into()
        .map_err(|_| BoundaryError::InvalidEncoding)?;
    let amount = u16::from_le_bytes([full[1], full[2]]);
    match full[0] {
        1 => Ok(Message::Deposit(amount)),
        2 => Ok(Message::Withdraw(amount)),
        _ => Err(BoundaryError::InvalidEncoding),
    }
}

#[derive(Debug, Default)]
pub struct ExpiringNonceBook {
    /// nonce -> ledger where the replay marker expires
    pub markers: HashMap<u64, u64>,
}

impl ExpiringNonceBook {
    /// Lab 32 vulnerable: marker TTL can be shorter than authorization
    /// validity, allowing replay after marker expiry.
    pub fn accept_with_short_marker(
        &mut self,
        nonce: u64,
        now: u64,
        marker_ttl: u64,
    ) -> Result<(), BoundaryError> {
        self.markers.retain(|_, expires| *expires >= now);
        if self.markers.contains_key(&nonce) {
            return Err(BoundaryError::Replay);
        }
        let _ = self.markers.insert(nonce, now.saturating_add(marker_ttl));
        Ok(())
    }

    /// Fixed model: marker remains through the signed authorization deadline.
    pub fn accept_through_deadline(
        &mut self,
        nonce: u64,
        now: u64,
        authorization_deadline: u64,
    ) -> Result<(), BoundaryError> {
        self.markers.retain(|_, expires| *expires >= now);
        if self.markers.contains_key(&nonce) {
            return Err(BoundaryError::Replay);
        }
        let _ = self.markers.insert(nonce, authorization_deadline);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lab_29_untrusted_indexing_panics() {
        let panic = std::panic::catch_unwind(|| first_byte_panicking(&[]));
        assert!(panic.is_err());
        assert_eq!(first_byte_checked(&[]), Err(BoundaryError::EmptyInput));
    }

    #[test]
    fn lab_30_batch_has_a_protocol_bound() {
        let attacker_items = vec![1_u64; 1_001];
        assert_eq!(process_unbounded(&attacker_items), 1_001);
        assert_eq!(
            process_bounded(&attacker_items, 1_000),
            Err(BoundaryError::TooManyItems)
        );
        assert_eq!(process_bounded(&attacker_items[..1_000], 1_000), Ok(1_000));
    }

    #[test]
    fn lab_31_canonical_encoding_rejects_trailing_and_unknown_types() {
        assert_eq!(decode_amount_only(&[5, 0, 99, 88]), Ok(5));
        assert_eq!(decode_canonical(&[1, 5, 0]), Ok(Message::Deposit(5)));
        assert_eq!(
            decode_canonical(&[1, 5, 0, 99]),
            Err(BoundaryError::InvalidEncoding)
        );
        assert_eq!(
            decode_canonical(&[9, 5, 0]),
            Err(BoundaryError::InvalidEncoding)
        );
    }

    #[test]
    fn lab_32_replay_marker_must_outlive_authorization() {
        let mut vulnerable = ExpiringNonceBook::default();
        assert_eq!(vulnerable.accept_with_short_marker(7, 10, 2), Ok(()));
        assert_eq!(vulnerable.accept_with_short_marker(7, 13, 2), Ok(()));

        let mut fixed = ExpiringNonceBook::default();
        assert_eq!(fixed.accept_through_deadline(7, 10, 20), Ok(()));
        assert_eq!(
            fixed.accept_through_deadline(7, 13, 20),
            Err(BoundaryError::Replay)
        );
    }
}
