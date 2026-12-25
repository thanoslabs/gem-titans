use crate::{board::Kind, resolution::Wave};

pub const CAPACITY: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relic {
    SolarCore,
    ChronosShard,
    PerpetualPrism,
    ShatteredCrown,
    Spectrum,
}

impl Relic {
    pub const ALL: [Self; 5] = [
        Self::SolarCore,
        Self::ChronosShard,
        Self::PerpetualPrism,
        Self::ShatteredCrown,
        Self::Spectrum,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::SolarCore => "Solar Core",
            Self::ChronosShard => "Chronos Shard",
            Self::PerpetualPrism => "Perpetual Prism",
            Self::ShatteredCrown => "Shattered Crown",
            Self::Spectrum => "Spectrum",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::SolarCore => "+15 per ruby cleared",
            Self::ChronosShard => "+1s move time",
            Self::PerpetualPrism => "+50% per prior wave",
            Self::ShatteredCrown => "+50 per large group",
            Self::Spectrum => "+20 per matched color",
        }
    }

    pub fn apply(self, score: u64, wave: &Wave, depth: usize) -> u64 {
        match self {
            Self::SolarCore => score.saturating_add(
                wave.cleared
                    .iter()
                    .filter(|gem| gem.kind == Kind::Ruby)
                    .count() as u64
                    * 15,
            ),
            Self::ChronosShard => score,
            Self::PerpetualPrism => score.saturating_add(score.saturating_mul(depth as u64) / 2),
            Self::ShatteredCrown => score.saturating_add(
                wave.formations
                    .iter()
                    .filter(|group| group.cells.len() >= 4)
                    .count() as u64
                    * 50,
            ),
            Self::Spectrum => {
                let kinds = Kind::ALL
                    .iter()
                    .filter(|&&kind| wave.cleared.iter().any(|gem| gem.kind == kind))
                    .count();
                score.saturating_add(kinds as u64 * 20)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Relics(Vec<Relic>);

impl Relics {
    pub fn equipped(&self) -> &[Relic] {
        &self.0
    }

    pub fn toggle(&mut self, relic: Relic) -> bool {
        if let Some(index) = self.0.iter().position(|&r| r == relic) {
            self.0.remove(index);
            true
        } else if self.0.len() < CAPACITY {
            self.0.push(relic);
            true
        } else {
            false
        }
    }

    pub fn rotate(&mut self) {
        if !self.0.is_empty() {
            self.0.rotate_left(1);
        }
    }

    pub fn drag_ms(&self, base: u64) -> u64 {
        base.saturating_add(if self.0.contains(&Relic::ChronosShard) {
            1000
        } else {
            0
        })
    }

    /// Each equipped relic activates at most once per wave, in inventory order.
    /// No recursive effect events. The resolver also caps the number of waves.
    pub fn score(&self, base: u64, wave: &Wave, depth: usize) -> u64 {
        self.0
            .iter()
            .fold(base, |score, &relic| relic.apply(score, wave, depth))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        board::{Board, Gem},
        resolution::resolve,
    };

    #[test]
    fn order_and_capacity_are_deterministic() {
        let gems = (0..9)
            .map(|id| Gem {
                id,
                kind: Kind::Ruby,
            })
            .collect();
        let mut board = Board::from_gems(3, 3, gems).unwrap();
        let result = resolve(&mut board, 1, |cleared| cleared.to_vec());
        let wave = &result.waves[0];
        let mut relics = Relics::default();
        assert!(relics.toggle(Relic::SolarCore));
        assert!(relics.toggle(Relic::PerpetualPrism));
        let first = relics.score(100, wave, 1);
        relics.rotate();
        assert!(first > relics.score(100, wave, 1));
        assert!(relics.toggle(Relic::ChronosShard));
        assert_eq!(relics.drag_ms(3500), 4500);
        assert!(relics.toggle(Relic::ChronosShard));
        assert_eq!(relics.drag_ms(3500), 3500);
    }
}
