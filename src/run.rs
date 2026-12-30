use crate::{
    resolution::Rng,
    trial::{Modifier, Outcome, Stage, Trial},
};

pub const LAYERS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encounter {
    Trial,
    Elite,
    Sanctum,
    Forge,
    Shrine,
    Guardian,
}

impl Encounter {
    pub fn name(self) -> &'static str {
        match self {
            Self::Trial => "Trial",
            Self::Elite => "Elite",
            Self::Sanctum => "Sanctum",
            Self::Forge => "Gem Forge",
            Self::Shrine => "Void Shrine",
            Self::Guardian => "Guardian",
        }
    }

    pub fn combat(self) -> bool {
        matches!(self, Self::Trial | Self::Elite | Self::Guardian)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: usize,
    pub layer: usize,
    pub lane: usize,
    pub encounter: Encounter,
    pub stage: Stage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constellation {
    layers: Vec<Vec<Node>>,
}

impl Constellation {
    pub fn generate(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut layers = Vec::new();
        let mut id = 0;
        for (layer, encounters) in [
            vec![Encounter::Trial, Encounter::Trial],
            vec![Encounter::Trial, Encounter::Sanctum, Encounter::Forge],
            vec![Encounter::Trial, Encounter::Trial, Encounter::Elite],
            vec![Encounter::Trial, Encounter::Sanctum, Encounter::Shrine],
            vec![Encounter::Guardian],
        ]
        .into_iter()
        .enumerate()
        {
            let mut encounters = encounters;
            rng.shuffle(&mut encounters);
            let mut nodes = Vec::new();
            for (lane, encounter) in encounters.into_iter().enumerate() {
                let modifier = if layer == 0 && lane == 0 {
                    Modifier::Standard
                } else {
                    [
                        Modifier::Standard,
                        Modifier::TemporalRift,
                        Modifier::CrystalDrought,
                        Modifier::ChromaticSurge,
                    ][rng.index(4)]
                };
                let mut stage = Stage::with_modifier(layer as u32 + 1, modifier);
                if encounter == Encounter::Elite {
                    stage.target += 750;
                } else if encounter == Encounter::Guardian {
                    stage.target += 1250;
                }
                nodes.push(Node {
                    id,
                    layer,
                    lane,
                    encounter,
                    stage,
                });
                id += 1;
            }
            layers.push(nodes);
        }
        Self { layers }
    }

    pub fn layers(&self) -> &[Vec<Node>] {
        &self.layers
    }

    pub fn node(&self, id: usize) -> Option<Node> {
        self.layers.iter().flatten().find(|n| n.id == id).copied()
    }

    /// Each node links to two lanes on the next layer (or the lone Guardian).
    pub fn outgoing(&self, current: Option<usize>) -> Vec<Node> {
        let Some(id) = current else {
            return self.layers[0].clone();
        };
        let Some(node) = self.node(id) else {
            return Vec::new();
        };
        let Some(next) = self.layers.get(node.layer + 1) else {
            return Vec::new();
        };
        next.iter()
            .filter(|n| n.lane == node.lane % next.len() || n.lane == (node.lane + 1) % next.len())
            .copied()
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Map,
    Trial,
    Visit,
    Complete,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub seed: u64,
    pub map: Constellation,
    phase: Phase,
    path: Vec<usize>,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            map: Constellation::generate(seed),
            phase: Phase::Map,
            path: Vec::new(),
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn path(&self) -> &[usize] {
        &self.path
    }

    pub fn current(&self) -> Option<Node> {
        self.path.last().and_then(|&id| self.map.node(id))
    }

    pub fn available(&self) -> Vec<Node> {
        if self.phase != Phase::Map {
            return Vec::new();
        }
        self.map.outgoing(self.path.last().copied())
    }

    pub fn board_seed(&self, id: usize) -> u64 {
        self.seed
            .wrapping_add((id as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15))
    }

    /// A choice is committed only after a fresh board can be dealt.
    pub fn choose(&mut self, id: usize, trial: &mut Trial) -> bool {
        let Some(node) = self.available().into_iter().find(|n| n.id == id) else {
            return false;
        };
        if node.encounter.combat() {
            let Some(next) = trial.redeal_stage(self.board_seed(id), node.stage) else {
                return false;
            };
            *trial = next;
            self.phase = Phase::Trial;
        } else {
            self.phase = Phase::Visit;
        }
        self.path.push(id);
        true
    }

    pub fn settle(&mut self, outcome: Outcome) {
        if self.phase != Phase::Trial {
            return;
        }
        match outcome {
            Outcome::Playing => {}
            Outcome::Won => {
                self.phase = if self
                    .current()
                    .is_some_and(|n| n.encounter == Encounter::Guardian)
                {
                    Phase::Complete
                } else {
                    Phase::Map
                };
            }
            Outcome::Lost | Outcome::InvalidBoard => self.phase = Phase::Failed,
        }
    }

    pub fn leave_visit(&mut self) -> bool {
        if self.phase != Phase::Visit {
            return false;
        }
        self.phase = Phase::Map;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_are_seeded_and_all_nodes_reachable() {
        for seed in 1..=100 {
            let map = Constellation::generate(seed);
            assert_eq!(map, Constellation::generate(seed));
            let mut reachable = map.outgoing(None);
            for layer in 0..LAYERS {
                let expected = &map.layers()[layer];
                assert_eq!(reachable.len(), expected.len());
                assert!(expected.iter().all(|node| reachable.contains(node)));
                let mut next = Vec::new();
                for node in reachable {
                    for outgoing in map.outgoing(Some(node.id)) {
                        assert_eq!(outgoing.layer, layer + 1);
                        if !next.contains(&outgoing) {
                            next.push(outgoing);
                        }
                    }
                }
                reachable = next;
            }
            assert!(reachable.is_empty());
        }
        assert_ne!(Constellation::generate(42), Constellation::generate(43));
    }

    #[test]
    fn rejects_skips_and_repeat_visits() {
        let mut run = Run::new(42);
        let mut trial = Trial::new(8, 8, 42).unwrap();
        let first = run.available()[0];
        assert!(!run.choose(999, &mut trial));
        assert!(run.choose(first.id, &mut trial));
        assert!(!run.choose(first.id, &mut trial));
        let collection = trial.collection();
        run.settle(Outcome::Won);
        assert_eq!(run.phase(), Phase::Map);
        let next = run.available()[0];
        assert_ne!(first.id, next.id);
        assert!(run.choose(next.id, &mut trial));
        assert_eq!(collection, trial.collection());
        assert_eq!(run.path().len(), 2);
    }
}
