//! Why a rule refused a player's choice. The program turns these into the
//! game's texts.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleError {
    /// A negative amount, or one above the maximum offered.
    InvalidAmount {
        max: i32,
    },
    NotEnoughMoney,
    NotEnoughInMarket,
    NotEnoughFood,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RuleError::InvalidAmount { max } => write!(f, "amount out of range 0..={max}"),
            RuleError::NotEnoughMoney => f.write_str("not enough money"),
            RuleError::NotEnoughInMarket => f.write_str("not enough in the market"),
            RuleError::NotEnoughFood => f.write_str("not enough food"),
        }
    }
}

impl std::error::Error for RuleError {}
