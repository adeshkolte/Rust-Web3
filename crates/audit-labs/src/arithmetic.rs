//! Labs 01–08: arithmetic and economic invariants.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathError {
    Overflow,
    InsufficientBalance,
    InvalidBasisPoints,
    ZeroDenominator,
    AmountTooLarge,
    Slippage,
}

/// Lab 01 vulnerable: optimized builds wrap while debug builds panic.
#[must_use]
pub fn debit_wrapping(balance: u64, amount: u64) -> u64 {
    balance.wrapping_sub(amount)
}

pub fn debit_checked(balance: u64, amount: u64) -> Result<u64, MathError> {
    balance
        .checked_sub(amount)
        .ok_or(MathError::InsufficientBalance)
}

/// Lab 02 vulnerable: division first can erase small fees.
#[must_use]
pub fn fee_divide_first(amount: u64, bps: u64) -> u64 {
    amount / 10_000 * bps
}

pub fn fee_checked(amount: u64, bps: u64) -> Result<u64, MathError> {
    if bps > 10_000 {
        return Err(MathError::InvalidBasisPoints);
    }
    let product = u128::from(amount)
        .checked_mul(u128::from(bps))
        .ok_or(MathError::Overflow)?;
    u64::try_from(product / 10_000).map_err(|_| MathError::Overflow)
}

/// Lab 03 vulnerable: `as` silently truncates.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn narrow_unchecked(amount: u128) -> u64 {
    amount as u64
}

pub fn narrow_checked(amount: u128) -> Result<u64, MathError> {
    u64::try_from(amount).map_err(|_| MathError::AmountTooLarge)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Vault {
    pub managed_assets: u128,
    pub actual_assets: u128,
    pub shares: u128,
}

impl Vault {
    /// Lab 04 vulnerable: price uses a donation-inflated raw balance and can
    /// mint zero shares for a victim.
    pub fn deposit_using_actual_balance(&mut self, amount: u128) -> Result<u128, MathError> {
        let minted = if self.shares == 0 {
            amount
        } else {
            amount.checked_mul(self.shares).ok_or(MathError::Overflow)? / self.actual_assets
        };
        self.actual_assets = self
            .actual_assets
            .checked_add(amount)
            .ok_or(MathError::Overflow)?;
        self.managed_assets = self
            .managed_assets
            .checked_add(amount)
            .ok_or(MathError::Overflow)?;
        self.shares = self.shares.checked_add(minted).ok_or(MathError::Overflow)?;
        Ok(minted)
    }

    pub fn donate(&mut self, amount: u128) -> Result<(), MathError> {
        self.actual_assets = self
            .actual_assets
            .checked_add(amount)
            .ok_or(MathError::Overflow)?;
        Ok(())
    }

    /// Fixed model: virtual shares/assets and a caller minimum make the
    /// rounding bound explicit. Production vaults need a design-specific
    /// choice; this is one teaching defense, not a universal drop-in formula.
    pub fn deposit_with_virtual_offset(
        &mut self,
        amount: u128,
        min_shares: u128,
    ) -> Result<u128, MathError> {
        const VIRTUAL: u128 = 1_000;
        let numerator = amount
            .checked_mul(self.managed_assets.saturating_add(VIRTUAL))
            .ok_or(MathError::Overflow)?;
        let denominator = self.managed_assets.saturating_add(VIRTUAL);
        if denominator == 0 {
            return Err(MathError::ZeroDenominator);
        }
        // This simplifies to `amount` in the model. Keeping numerator and
        // denominator visible makes the pricing assumption auditable.
        let minted = numerator / denominator;
        if minted < min_shares {
            return Err(MathError::Slippage);
        }
        self.managed_assets = self
            .managed_assets
            .checked_add(amount)
            .ok_or(MathError::Overflow)?;
        self.actual_assets = self
            .actual_assets
            .checked_add(amount)
            .ok_or(MathError::Overflow)?;
        self.shares = self.shares.checked_add(minted).ok_or(MathError::Overflow)?;
        Ok(minted)
    }
}

/// Lab 05 vulnerable: assumes an oracle with 8 decimals already has token
/// scale 6, making the result 100x too large for this example.
#[must_use]
pub fn value_without_scale(amount_6: u128, price_8: u128) -> u128 {
    amount_6.saturating_mul(price_8) / 1_000_000
}

pub fn value_scaled_to_6(amount_6: u128, price_8: u128) -> Result<u128, MathError> {
    amount_6
        .checked_mul(price_8)
        .ok_or(MathError::Overflow)
        .map(|product| product / 100_000_000)
}

/// Lab 06: floor and ceil are both valid operations; the protocol must choose
/// who receives the remainder.
pub fn mul_div_floor(a: u128, b: u128, d: u128) -> Result<u128, MathError> {
    if d == 0 {
        return Err(MathError::ZeroDenominator);
    }
    a.checked_mul(b)
        .ok_or(MathError::Overflow)
        .map(|product| product / d)
}

pub fn mul_div_ceil(a: u128, b: u128, d: u128) -> Result<u128, MathError> {
    if d == 0 {
        return Err(MathError::ZeroDenominator);
    }
    let product = a.checked_mul(b).ok_or(MathError::Overflow)?;
    let quotient = product / d;
    let remainder = product % d;
    quotient
        .checked_add(u128::from(remainder != 0))
        .ok_or(MathError::Overflow)
}

/// Lab 07 vulnerable: rounds every micro-payment down independently.
#[must_use]
pub fn repeated_floor_fee(payments: &[u64], bps: u64) -> u64 {
    payments
        .iter()
        .map(|amount| amount.saturating_mul(bps) / 10_000)
        .sum()
}

#[must_use]
pub fn aggregate_floor_fee(payments: &[u64], bps: u64) -> u64 {
    payments.iter().copied().sum::<u64>().saturating_mul(bps) / 10_000
}

/// Lab 08 vulnerable for an inclusive deadline specification.
#[must_use]
pub fn active_exclusive(now: u64, deadline: u64) -> bool {
    now < deadline
}

#[must_use]
pub fn active_inclusive(now: u64, deadline: u64) -> bool {
    now <= deadline
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lab_01_wrapping_debit_creates_value() {
        assert_eq!(debit_wrapping(3, 4), u64::MAX);
        assert_eq!(debit_checked(3, 4), Err(MathError::InsufficientBalance));
    }

    #[test]
    fn lab_02_division_first_erases_fee() {
        assert_eq!(fee_divide_first(9_999, 100), 0);
        assert_eq!(fee_checked(9_999, 100), Ok(99));
        assert_eq!(fee_checked(100, 10_001), Err(MathError::InvalidBasisPoints));
    }

    #[test]
    fn lab_03_narrowing_truncates() {
        let too_large = u128::from(u64::MAX) + 9;
        assert_eq!(narrow_unchecked(too_large), 8);
        assert_eq!(narrow_checked(too_large), Err(MathError::AmountTooLarge));
    }

    #[test]
    fn lab_04_donation_can_round_victim_to_zero() {
        let mut vulnerable = Vault::default();
        assert_eq!(vulnerable.deposit_using_actual_balance(1), Ok(1));
        assert_eq!(vulnerable.donate(1_000_000), Ok(()));
        assert_eq!(vulnerable.deposit_using_actual_balance(100), Ok(0));

        let mut fixed = Vault::default();
        assert_eq!(fixed.deposit_with_virtual_offset(1, 1), Ok(1));
        assert_eq!(fixed.donate(1_000_000), Ok(()));
        assert_eq!(fixed.deposit_with_virtual_offset(100, 100), Ok(100));
    }

    #[test]
    fn lab_05_decimal_mismatch_is_one_hundred_x() {
        let one_token_6 = 1_000_000_u128;
        let two_dollars_8 = 200_000_000_u128;
        assert_eq!(value_without_scale(one_token_6, two_dollars_8), 200_000_000);
        assert_eq!(value_scaled_to_6(one_token_6, two_dollars_8), Ok(2_000_000));
    }

    #[test]
    fn lab_06_rounding_direction_changes_recipient() {
        assert_eq!(mul_div_floor(5, 1, 2), Ok(2));
        assert_eq!(mul_div_ceil(5, 1, 2), Ok(3));
        assert_eq!(mul_div_ceil(1, 1, 0), Err(MathError::ZeroDenominator));
    }

    #[test]
    fn lab_07_split_payments_avoid_floor_fee() {
        let payments = vec![1_u64; 100];
        assert_eq!(repeated_floor_fee(&payments, 100), 0);
        assert_eq!(aggregate_floor_fee(&payments, 100), 1);
    }

    #[test]
    fn lab_08_deadline_boundary_must_match_spec() {
        assert!(!active_exclusive(10, 10));
        assert!(active_inclusive(10, 10));
    }
}
