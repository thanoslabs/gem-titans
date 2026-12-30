use crate::{
    relic::Relic,
    resolution::Rng,
    trial::{CollectionEdit, Modifier, Outcome, Stage, Trial},
};

pub const LAYERS: usize = 5;
pub const RELIC_PRICE: u32 = 35;
pub const REMOVE_PRICE: u32 = 12;
pub const CONVERT_PRICE: u32 = 10;
pub const DUPLICATE_PRICE: u32 = 15;
pub const ACQUIRE_PRICE: u32 = 18;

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

    pub fn base_flux(self) -> u32 {
        match self {
            Self::Trial => 20,
            Self::Elite => 35,
            Self::Guardian => 50,
            Self::Sanctum | Self::Forge | Self::Shrine => 0,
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
    Reward,
    Complete,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Journey,
    Sandbox,
    Tutorial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reward {
    Relic(Relic),
    Flux(u32),
}

impl Reward {
    pub fn name(self) -> String {
        match self {
            Self::Relic(relic) => format!("{}\n{}", relic.name(), relic.description()),
            Self::Flux(amount) => format!("+{amount} Flux"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub seed: u64,
    pub map: Constellation,
    phase: Phase,
    path: Vec<usize>,
    mode: Mode,
    flux: u32,
    rewards: Vec<Reward>,
    last_earned: u32,
}

impl Run {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            map: Constellation::generate(seed),
            phase: Phase::Map,
            path: Vec::new(),
            mode: Mode::Journey,
            flux: 40,
            rewards: Vec::new(),
            last_earned: 0,
        }
    }

    pub fn sandbox(seed: u64) -> Self {
        let mut run = Self::new(seed);
        run.mode = Mode::Sandbox;
        run.phase = Phase::Trial;
        run
    }

    pub fn tutorial(seed: u64) -> Self {
        let mut run = Self::new(seed);
        run.mode = Mode::Tutorial;
        run.flux = 60;
        for node in &mut run.map.layers[0] {
            node.stage = Stage::with_modifier(1, Modifier::Standard);
            node.stage.target = 60;
            node.stage.turns = 8;
            node.stage.drag_ms = 10_000;
        }
        run
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn flux(&self) -> u32 {
        self.flux
    }

    pub fn last_earned(&self) -> u32 {
        self.last_earned
    }

    pub fn rewards(&self) -> &[Reward] {
        &self.rewards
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
        let mut choices = self.map.outgoing(self.path.last().copied());
        if self.mode == Mode::Tutorial && self.path.len() == 1 {
            choices.retain(|node| !node.encounter.combat());
        }
        choices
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

    pub fn settle(&mut self, trial: &Trial) {
        if self.phase != Phase::Trial || self.mode == Mode::Sandbox {
            return;
        }
        match trial.outcome {
            Outcome::Playing => {}
            Outcome::Won => {
                let Some(node) = self.current() else {
                    return;
                };
                self.last_earned = node.encounter.base_flux() + trial.turns_left * 5;
                self.flux = self.flux.saturating_add(self.last_earned);
                let mut choices: Vec<_> = Relic::ALL
                    .into_iter()
                    .filter(|r| !trial.relics().equipped().contains(r))
                    .collect();
                Rng::new(self.board_seed(node.id)).shuffle(&mut choices);
                self.rewards = choices.into_iter().take(2).map(Reward::Relic).collect();
                self.rewards.push(Reward::Flux(15));
                self.phase = Phase::Reward;
            }
            Outcome::Lost | Outcome::InvalidBoard => self.phase = Phase::Failed,
        }
    }

    pub fn choose_reward(&mut self, index: usize, trial: &mut Trial) -> bool {
        if self.phase != Phase::Reward || trial.outcome != Outcome::Won {
            return false;
        }
        let Some(&reward) = self.rewards.get(index) else {
            return false;
        };
        match reward {
            Reward::Relic(relic) => {
                if trial.relics().equipped().contains(&relic) || !trial.toggle_relic(relic) {
                    return false;
                }
            }
            Reward::Flux(amount) => self.flux = self.flux.saturating_add(amount),
        }
        self.rewards.clear();
        self.phase = if self
            .current()
            .is_some_and(|n| n.encounter == Encounter::Guardian)
        {
            Phase::Complete
        } else {
            Phase::Map
        };
        true
    }

    pub fn visiting(&self, encounter: Encounter) -> bool {
        self.phase == Phase::Visit && self.current().is_some_and(|n| n.encounter == encounter)
    }

    pub fn buy_relic(&mut self, relic: Relic, trial: &mut Trial) -> bool {
        if !self.visiting(Encounter::Sanctum)
            || self.flux < RELIC_PRICE
            || trial.relics().equipped().contains(&relic)
            || !trial.toggle_relic(relic)
        {
            return false;
        }
        self.flux -= RELIC_PRICE;
        true
    }

    pub fn craft(&mut self, edit: CollectionEdit, trial: &mut Trial) -> bool {
        let (encounter, price) = match edit {
            CollectionEdit::Remove(_) => (Encounter::Shrine, REMOVE_PRICE),
            CollectionEdit::Convert(_, _) => (Encounter::Forge, CONVERT_PRICE),
            CollectionEdit::Duplicate(_) => (Encounter::Forge, DUPLICATE_PRICE),
            CollectionEdit::Acquire(_) => (Encounter::Forge, ACQUIRE_PRICE),
        };
        if !self.visiting(encounter) || self.flux < price {
            return false;
        }
        let mut candidate = trial.clone();
        let next_nodes = self.map.outgoing(self.path.last().copied());
        let Some(next) = next_nodes.first() else {
            return false;
        };
        if !candidate.craft(edit, self.board_seed(next.id)) {
            return false;
        }
        // A paid edit must not invalidate any immediate combat route.
        if next_nodes
            .iter()
            .filter(|node| node.encounter.combat())
            .any(|node| {
                candidate
                    .redeal_stage(self.board_seed(node.id), node.stage)
                    .is_none()
            })
        {
            return false;
        }
        *trial = candidate;
        self.flux -= price;
        true
    }

    pub fn leave_visit(&mut self) -> bool {
        if self.phase != Phase::Visit {
            return false;
        }
        self.phase = if self.mode == Mode::Tutorial {
            Phase::Complete
        } else {
            Phase::Map
        };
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
    fn tutorial_teaches_trial_reward_and_build_visit() {
        for seed in 1..=20 {
            let mut run = Run::tutorial(seed);
            let mut trial = Trial::new(8, 8, seed).unwrap();
            let first = run.available()[0];
            assert!(run.choose(first.id, &mut trial));
            assert_eq!(trial.stage.target, 60);
            assert_eq!(trial.drag_ms(), 10_000);
            let (a, b) = crate::resolution::suggested_swap(trial.board()).unwrap();
            let mut drag = trial.begin_drag(a).unwrap();
            trial.move_drag(&mut drag, b, 0);
            trial.finish_drag(drag);
            assert_eq!(trial.outcome, Outcome::Won);
            run.settle(&trial);
            assert!(run.choose_reward(0, &mut trial));
            let choices = run.available();
            assert!(!choices.is_empty());
            assert!(choices.iter().all(|n| !n.encounter.combat()));
            assert!(run.choose(choices[0].id, &mut trial));
            assert!(run.leave_visit());
            assert_eq!(run.phase(), Phase::Complete);
        }
    }

    #[test]
    fn purchases_are_gated_and_transactional() {
        use crate::board::Kind;
        let mut run = Run::new(42);
        let mut trial = Trial::new(8, 8, 42).unwrap();
        let before = trial.clone();
        assert!(!run.buy_relic(Relic::SolarCore, &mut trial));
        assert!(!run.craft(CollectionEdit::Remove(Kind::Ruby), &mut trial));
        assert_eq!(trial, before);
        assert_eq!(run.flux(), 40);
        trial.outcome = Outcome::Won;
        let shop = run.map.layers()[1]
            .iter()
            .find(|n| n.encounter == Encounter::Sanctum)
            .unwrap()
            .id;
        run.path.push(shop);
        run.phase = Phase::Visit;
        assert!(run.buy_relic(Relic::SolarCore, &mut trial));
        assert!(!run.buy_relic(Relic::SolarCore, &mut trial));
        assert!(!run.buy_relic(Relic::Spectrum, &mut trial));
        assert_eq!(run.flux(), 5);
        let forge = run.map.layers()[1]
            .iter()
            .find(|n| n.encounter == Encounter::Forge)
            .unwrap()
            .id;
        run.path = vec![forge];
        run.flux = 40;
        let snapshot = trial.clone();
        assert!(!run.craft(CollectionEdit::Convert(Kind::Ruby, Kind::Ruby), &mut trial));
        assert_eq!(trial, snapshot);
        assert_eq!(run.flux(), 40);
        assert!(run.craft(CollectionEdit::Convert(Kind::Ruby, Kind::Amber), &mut trial));
        assert_eq!(run.flux(), 40 - CONVERT_PRICE);
        assert_eq!(trial.composition(), [19, 20, 20, 20, 20, 21]);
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
        trial.outcome = Outcome::Won;
        run.settle(&trial);
        let earned = run.flux();
        assert_eq!(run.phase(), Phase::Reward);
        run.settle(&trial);
        assert_eq!(run.flux(), earned);
        let choice = run.rewards().len() - 1;
        assert!(run.choose_reward(choice, &mut trial));
        assert!(!run.choose_reward(choice, &mut trial));
        assert_eq!(run.flux(), earned + 15);
        assert_eq!(run.phase(), Phase::Map);
        let next = run.available()[0];
        assert_ne!(first.id, next.id);
        assert!(run.choose(next.id, &mut trial));
        assert_eq!(collection, trial.collection());
        assert_eq!(run.path().len(), 2);
    }
}
