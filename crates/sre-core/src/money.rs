//! The original's money class (`docs/game/money.md`).
//!
//! Money and bank balances are `long`s that the original never lets
//! overflow: credits are added in chunks while the value is below
//! 2,000,000,000 (`28ec:00b3`), and debits taken in chunks while it is above
//! -2,000,000,000 (`28ec:0199`). Whatever does not fit is lost.

/// The cap the original's messages quote ("SRE can only handle numbers up
/// to 2,000,000,000").
pub const LIMIT: i32 = 2_000_000_000;

/// The largest chunk the money class moves at once.
const FIRST_CHUNK: i32 = 0x1000_0000;

/// `value + amount` as the money class adds it (`28ec:00b3`). A negative
/// amount is a debit.
pub fn credit(value: i32, amount: i32) -> i32 {
    if amount < 0 {
        return debit(value, amount.saturating_neg());
    }
    let mut value = value;
    let mut left = amount;
    let mut chunk = FIRST_CHUNK;
    while chunk > 0 {
        while value < LIMIT && chunk <= left {
            let Some(next) = value.checked_add(chunk) else {
                break;
            };
            value = next;
            left -= chunk;
        }
        chunk /= 2;
    }
    value
}

/// `value - amount` as the money class subtracts it (`28ec:0199`). A
/// negative amount is a credit.
pub fn debit(value: i32, amount: i32) -> i32 {
    if amount < 0 {
        return credit(value, amount.saturating_neg());
    }
    let mut value = value;
    let mut left = amount;
    let mut chunk = FIRST_CHUNK;
    while chunk > 0 {
        while value > -LIMIT && chunk <= left {
            let Some(next) = value.checked_sub(chunk) else {
                break;
            };
            value = next;
            left -= chunk;
        }
        chunk /= 2;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_and_subtracts_exactly_below_the_limit() {
        assert_eq!(credit(10_000, 2_450), 12_450);
        assert_eq!(debit(10_000, 2_450), 7_550);
        assert_eq!(credit(-500, 1_500), 1_000);
        assert_eq!(debit(500, -1_500), 2_000);
        assert_eq!(credit(0, 1_999_999_999), 1_999_999_999);
    }

    #[test]
    fn stops_just_past_the_limit() {
        // From 1.9e9, 2^28 would overflow; 2^27 brings the value past
        // 2e9, and nothing more is added.
        assert_eq!(
            credit(1_900_000_000, 500_000_000),
            1_900_000_000 + (1 << 27)
        );
        assert_eq!(credit(LIMIT, 1), LIMIT);
        assert_eq!(credit(i32::MAX, i32::MAX), i32::MAX);
    }

    #[test]
    fn debits_stop_just_past_minus_the_limit() {
        assert_eq!(
            debit(-1_900_000_000, 500_000_000),
            -1_900_000_000 - (1 << 27)
        );
        assert_eq!(debit(-LIMIT, 1), -LIMIT);
        assert_eq!(debit(i32::MIN + 1, i32::MAX), i32::MIN + 1);
    }
}
