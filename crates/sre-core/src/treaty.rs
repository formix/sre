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

impl TreatyKind {
    pub const ALL: [TreatyKind; 8] = [
        TreatyKind::NoRelations,
        TreatyKind::NeutralityPeace,
        TreatyKind::FreeTrade,
        TreatyKind::MinorAlliance,
        TreatyKind::ArmedDefense,
        TreatyKind::CruiserProtection,
        TreatyKind::TotalDefense,
        TreatyKind::Custom,
    ];

    /// The original's number for the kind (bits 8..12).
    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<TreatyKind> {
        TreatyKind::ALL.get(usize::from(code)).copied()
    }
}

impl PendingAction {
    pub const ALL: [PendingAction; 5] = [
        PendingAction::None,
        PendingAction::Proposed,
        PendingAction::Rejected,
        PendingAction::Accepted,
        PendingAction::Broken,
    ];

    /// The original's number for the action (bits 13..17).
    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(code: u8) -> Option<PendingAction> {
        PendingAction::ALL.get(usize::from(code)).copied()
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for kind in TreatyKind::ALL {
            assert_eq!(TreatyKind::from_code(kind.code()), Some(kind));
        }
        for action in PendingAction::ALL {
            assert_eq!(PendingAction::from_code(action.code()), Some(action));
        }
        assert_eq!(TreatyKind::Custom.code(), 7);
        assert_eq!(TreatyKind::from_code(8), None);
        assert_eq!(PendingAction::from_code(5), None);
    }
}
