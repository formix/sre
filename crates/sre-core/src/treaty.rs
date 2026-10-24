//! Relations between two empires (`docs/formats/empire.md`, `Treaty`;
//! `docs/game/diplomacy.md`).

/// Treaty kinds, with the original's names (`DS:1ca9`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TreatyKind {
    #[default]
    NoRelations,
    NeutralityPeace,
    /// Pays trade taxes (`production.md`).
    FreeTrade,
    /// 20 % soldiers, 20 % cruisers.
    MinorAlliance,
    /// 60 % soldiers.
    ArmedDefense,
    /// 60 % cruisers.
    CruiserProtection,
    /// 40 % soldiers, 40 % cruisers.
    TotalDefense,
    Custom,
}

/// The action waiting for the other side (labels of "View Relations").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PendingAction {
    #[default]
    None,
    Proposed,
    Rejected,
    Accepted,
    Broken,
}

/// One empire's entry for another (4 bytes at Empire `+0x0EC + 4 × other`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Treaty {
    /// Bits 0..7; −1 per day in the maintenance.
    pub days_left: u8,
    /// Bits 8..12.
    pub kind: TreatyKind,
    /// Bits 13..17.
    pub pending: PendingAction,
    /// Bits 18..24: heavy cruisers this ally sends when you are attacked, %.
    pub cruisers_percent: u8,
    /// Bits 25..31: soldiers this ally sends when you are attacked, %.
    pub soldiers_percent: u8,
}
