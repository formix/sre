//! Planets by type (`docs/formats/empire.md`, `Planets`).

use std::ops::{Index, IndexMut};

/// The ten planet types, in the original's order (letters `PETFROGUSA`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlanetType {
    Petroleum,
    Education,
    Tourism,
    Food,
    Research,
    Ore,
    Government,
    Urban,
    Supply,
    AntiPollution,
}

impl PlanetType {
    pub const COUNT: usize = 10;

    pub const ALL: [PlanetType; PlanetType::COUNT] = [
        PlanetType::Petroleum,
        PlanetType::Education,
        PlanetType::Tourism,
        PlanetType::Food,
        PlanetType::Research,
        PlanetType::Ore,
        PlanetType::Government,
        PlanetType::Urban,
        PlanetType::Supply,
        PlanetType::AntiPollution,
    ];

    /// The type's letter in the original's menus (`DS:9d69`).
    pub fn letter(self) -> char {
        b"PETFROGUSA"[self as usize] as char
    }

    pub fn from_letter(letter: char) -> Option<PlanetType> {
        let upper = letter.to_ascii_uppercase();
        PlanetType::ALL.into_iter().find(|t| t.letter() == upper)
    }
}

/// One planet type of an empire (12 bytes at Empire `+0x02C + 12 × type`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlanetGroup {
    pub count: i32,
    /// Per planet; constant after a reset.
    pub base_production: i32,
    /// Per planet; production multiplies the count by it. Drifts toward the
    /// base every turn (`production::drift`).
    pub current_production: i32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Planets {
    groups: [PlanetGroup; PlanetType::COUNT],
}

impl Planets {
    pub fn count(&self, planet_type: PlanetType) -> i32 {
        self[planet_type].count
    }

    /// Planets of all types (`1c59:004b`).
    pub fn total(&self) -> i32 {
        self.groups.iter().map(|g| g.count).sum()
    }

    pub fn iter(&self) -> impl Iterator<Item = (PlanetType, &PlanetGroup)> {
        PlanetType::ALL.into_iter().zip(self.groups.iter())
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (PlanetType, &mut PlanetGroup)> {
        PlanetType::ALL.into_iter().zip(self.groups.iter_mut())
    }
}

impl Index<PlanetType> for Planets {
    type Output = PlanetGroup;

    fn index(&self, planet_type: PlanetType) -> &PlanetGroup {
        &self.groups[planet_type as usize]
    }
}

impl IndexMut<PlanetType> for Planets {
    fn index_mut(&mut self, planet_type: PlanetType) -> &mut PlanetGroup {
        &mut self.groups[planet_type as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_follow_the_original_order() {
        let letters: String = PlanetType::ALL.iter().map(|t| t.letter()).collect();
        assert_eq!(letters, "PETFROGUSA");
        assert_eq!(PlanetType::from_letter('g'), Some(PlanetType::Government));
        assert_eq!(PlanetType::from_letter('X'), None);
    }
}
