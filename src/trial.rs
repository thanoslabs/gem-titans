use crate::{
    board::{Board, Cell, Gem, Kind},
    movement::Drag,
    relic::{Relic, Relics},
    resolution::{FormationKind, Resolution, Rng, has_simple_match, resolve},
};

pub const START_TURNS: u32 = 5;
pub const DRAG_MS: u64 = 9000;
pub const TARGET_SCORE: u64 = 1800;
const WAVE_LIMIT: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modifier {
    Standard,
    TemporalRift,
    CrystalDrought,
    ChromaticSurge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stage {
    pub number: u32,
    pub modifier: Modifier,
    pub target: u64,
    pub turns: u32,
    pub drag_ms: u64,
}

impl Stage {
    pub fn for_number(number: u32) -> Self {
        let modifier = match number.saturating_sub(1) % 4 {
            1 => Modifier::TemporalRift,
            2 => Modifier::CrystalDrought,
            3 => Modifier::ChromaticSurge,
            _ => Modifier::Standard,
        };
        Self::with_modifier(number, modifier)
    }

    pub fn with_modifier(number: u32, modifier: Modifier) -> Self {
        Self {
            number: number.max(1),
            modifier,
            target: TARGET_SCORE.saturating_add(u64::from(number.saturating_sub(1)) * 250),
            turns: if modifier == Modifier::CrystalDrought {
                4
            } else {
                START_TURNS
            },
            drag_ms: if modifier == Modifier::TemporalRift {
                7500
            } else {
                DRAG_MS
            },
        }
    }

    pub fn name(self) -> &'static str {
        match self.modifier {
            Modifier::Standard => "Standard",
            Modifier::TemporalRift => "Temporal Rift",
            Modifier::CrystalDrought => "Crystal Drought",
            Modifier::ChromaticSurge => "Ruby Surge",
        }
    }

    pub fn wave_score(self, wave: &crate::resolution::Wave, depth: usize) -> u64 {
        let base = score_wave(wave, depth);
        let bonus = if self.modifier == Modifier::ChromaticSurge {
            wave.cleared
                .iter()
                .filter(|gem| gem.kind == Kind::Ruby)
                .count() as u64
                * 20
        } else {
            0
        };
        base.saturating_add(bonus)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Playing,
    Won,
    Lost,
    InvalidBoard,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Pool {
    draw: Vec<Gem>,
    discard: Vec<Gem>,
    rng: Rng,
}

impl Pool {
    fn refill(&mut self, cleared: &[Gem]) -> Vec<Gem> {
        self.discard.extend_from_slice(cleared);
        (0..cleared.len())
            .map(|_| {
                if self.draw.is_empty() {
                    self.rng.shuffle(&mut self.discard);
                    std::mem::swap(&mut self.draw, &mut self.discard);
                }
                self.draw.pop().expect("cleared gems can be recycled")
            })
            .collect()
    }

    fn deal(&mut self, width: usize, height: usize) -> Option<Board> {
        // Retry with a new seeded order, while greedily avoiding opening
        // matches. Work on copies so failures preserve all identities.
        let all = self.draw.clone();
        for _ in 0..128 {
            let mut available = all.clone();
            self.rng.shuffle(&mut available);
            let mut cells: Vec<Gem> = Vec::with_capacity(width * height);
            for i in 0..width * height {
                let selected = available.iter().position(|gem| {
                    let horizontal = i % width >= 2
                        && cells[i - 1].kind == gem.kind
                        && cells[i - 2].kind == gem.kind;
                    let vertical = i >= 2 * width
                        && cells[i - width].kind == gem.kind
                        && cells[i - 2 * width].kind == gem.kind;
                    !horizontal && !vertical
                });
                let Some(index) = selected else {
                    break;
                };
                cells.push(available.swap_remove(index));
            }
            if let Some(board) = Board::from_gems(width, height, cells)
                && has_simple_match(&board)
            {
                self.rng.shuffle(&mut available);
                self.draw = available;
                return Some(board);
            }
        }
        None
    }
}

pub fn valid_collection(gems: &[Gem], board_cells: usize) -> bool {
    if gems.len() < board_cells || gems.is_empty() {
        return false;
    }
    let mut ids = std::collections::HashSet::new();
    let mut counts = [0; 6];
    for gem in gems {
        if !ids.insert(gem.id) {
            return false;
        }
        counts[gem.kind as usize] += 1;
    }
    counts.iter().filter(|&&n| n > 0).count() >= 3 && counts.iter().all(|&n| n <= gems.len() / 2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionEdit {
    Remove(Kind),
    Convert(Kind, Kind),
    Duplicate(Kind),
    Acquire(Kind),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trial {
    board: Board,
    pool: Pool,
    pub stage: Stage,
    relics: Relics,
    pending_collection: Option<Vec<Gem>>,
    next_id: u64,
    pub score: u64,
    pub turns_left: u32,
    pub outcome: Outcome,
    pub last: Resolution,
    pub last_score: u64,
}

impl Trial {
    pub fn new(width: usize, height: usize, seed: u64) -> Option<Self> {
        let _ = Board::new(width, height)?;
        let gems: Vec<_> = (0..120)
            .map(|i| Gem {
                id: i as u64,
                kind: Kind::ALL[i % 6],
            })
            .collect();
        Self::from_collection(width, height, seed, Stage::for_number(1), gems)
    }

    fn from_collection(
        width: usize,
        height: usize,
        seed: u64,
        stage: Stage,
        gems: Vec<Gem>,
    ) -> Option<Self> {
        if !valid_collection(&gems, width * height) {
            return None;
        }
        let next_id = gems.iter().map(|gem| gem.id).max()?.checked_add(1)?;
        let mut pool = Pool {
            draw: gems,
            discard: Vec::new(),
            rng: Rng::new(seed),
        };
        let board = pool.deal(width, height)?;
        Some(Self {
            board,
            pool,
            stage,
            relics: Relics::default(),
            pending_collection: None,
            next_id,
            score: 0,
            turns_left: stage.turns,
            outcome: Outcome::Playing,
            last: Resolution::default(),
            last_score: 0,
        })
    }

    /// A successful trial is the only way to advance; shuffle the entire owned collection.
    pub fn next_stage(&self, seed: u64) -> Option<Self> {
        if self.outcome != Outcome::Won {
            return None;
        }
        self.redeal_stage(seed, Stage::for_number(self.stage.number.saturating_add(1)))
    }

    pub(crate) fn redeal_stage(&self, seed: u64, stage: Stage) -> Option<Self> {
        let gems = self.collection();
        let mut next = Self::from_collection(
            self.board.width(),
            self.board.height(),
            seed,
            stage,
            gems,
        )?;
        next.relics = self.relics.clone();
        next.next_id = self.next_id;
        Some(next)
    }

    pub fn relics(&self) -> &Relics {
        &self.relics
    }

    pub fn can_edit_build(&self) -> bool {
        self.outcome == Outcome::Won
            || (self.outcome == Outcome::Playing && self.turns_left == self.stage.turns)
    }

    pub fn toggle_relic(&mut self, relic: Relic) -> bool {
        self.can_edit_build() && self.relics.toggle(relic)
    }

    pub fn rotate_relics(&mut self) {
        if self.can_edit_build() {
            self.relics.rotate();
        }
    }

    pub fn drag_ms(&self) -> u64 {
        self.relics.drag_ms(self.stage.drag_ms)
    }

    pub fn wave_score(&self, wave: &crate::resolution::Wave, depth: usize) -> u64 {
        self.relics
            .score(self.stage.wave_score(wave, depth), wave, depth)
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Sorted by identity, never by board, draw, or discard order.
    pub fn collection(&self) -> Vec<Gem> {
        if let Some(gems) = &self.pending_collection {
            return gems.clone();
        }
        let mut gems: Vec<_> = self
            .board
            .gems()
            .iter()
            .chain(&self.pool.draw)
            .chain(&self.pool.discard)
            .copied()
            .collect();
        gems.sort_by_key(|gem| gem.id);
        gems
    }

    pub fn composition(&self) -> [usize; 6] {
        let mut counts = [0; 6];
        for gem in self.collection() {
            counts[gem.kind as usize] += 1;
        }
        counts
    }

    /// Free prototype crafting transaction. Test feasibility before committing.
    /// During victory the pending collection is applied on the next fresh board.
    pub fn craft(&mut self, edit: CollectionEdit, seed: u64) -> bool {
        if !self.can_edit_build() {
            return false;
        }
        let mut gems = self.collection();
        let mut next_id = self.next_id;
        match edit {
            CollectionEdit::Remove(kind) => {
                let Some(index) = gems.iter().position(|gem| gem.kind == kind) else {
                    return false;
                };
                gems.remove(index);
            }
            CollectionEdit::Convert(from, to) => {
                if from == to {
                    return false;
                }
                let Some(gem) = gems.iter_mut().find(|gem| gem.kind == from) else {
                    return false;
                };
                gem.kind = to;
            }
            CollectionEdit::Duplicate(kind) | CollectionEdit::Acquire(kind) => {
                if matches!(edit, CollectionEdit::Duplicate(_))
                    && !gems.iter().any(|gem| gem.kind == kind)
                {
                    return false;
                }
                if gems.len() >= 240 {
                    return false;
                }
                let Some(id) = next_id.checked_add(1) else {
                    return false;
                };
                gems.push(Gem { id: next_id, kind });
                next_id = id;
            }
        }
        let Some(mut candidate) = Self::from_collection(
            self.board.width(),
            self.board.height(),
            seed,
            self.stage,
            gems.clone(),
        ) else {
            return false;
        };
        if self.outcome == Outcome::Won {
            self.pending_collection = Some(gems);
            self.next_id = next_id;
        } else {
            candidate.relics = self.relics.clone();
            candidate.next_id = next_id;
            *self = candidate;
        }
        true
    }

    pub fn begin_drag(&self, cell: Cell) -> Option<Drag> {
        if self.outcome != Outcome::Playing {
            return None;
        }
        Drag::begin(&self.board, cell, self.drag_ms())
    }

    pub fn move_drag(&mut self, drag: &mut Drag, target: Cell, now: u64) {
        if self.outcome == Outcome::Playing {
            drag.move_to(&mut self.board, target, now);
        }
    }

    pub fn finish_drag(&mut self, drag: Drag) {
        if self.outcome != Outcome::Playing || drag.swaps() == 0 {
            return;
        }
        self.turns_left -= 1;
        self.last = resolve(&mut self.board, WAVE_LIMIT, |cleared| {
            self.pool.refill(cleared)
        });
        self.last_score = self
            .last
            .waves
            .iter()
            .enumerate()
            .fold(0_u64, |total, (depth, wave)| {
                total.saturating_add(self.wave_score(wave, depth))
            });
        self.score = self.score.saturating_add(self.last_score);
        if self.score >= self.stage.target {
            self.outcome = Outcome::Won;
        } else if self.turns_left == 0 {
            self.outcome = Outcome::Lost;
        } else if (self.last.capped || !has_simple_match(&self.board)) && !self.recover() {
            self.outcome = Outcome::InvalidBoard;
        }
    }

    fn recover(&mut self) -> bool {
        // Transactional recovery: do not change the live collection until
        // a stable playable arrangement has been found. No repair score.
        let mut candidate = self.pool.clone();
        candidate.draw.extend_from_slice(self.board.gems());
        candidate.draw.append(&mut candidate.discard);
        let Some(board) = candidate.deal(self.board.width(), self.board.height()) else {
            return false;
        };
        self.pool = candidate;
        self.board = board;
        true
    }
}

pub fn score_resolution(resolution: &Resolution) -> u64 {
    resolution
        .waves
        .iter()
        .enumerate()
        .fold(0_u64, |total, (depth, wave)| {
            total.saturating_add(score_wave(wave, depth))
        })
}

pub fn score_wave(wave: &crate::resolution::Wave, depth: usize) -> u64 {
    let energy = wave
        .formations
        .iter()
        .fold(wave.cleared.len() as u64 * 10, |sum, group| {
            sum + match group.kind {
                FormationKind::Triplet => 30,
                FormationKind::Quad => 50,
                FormationKind::Quint => 80,
                FormationKind::Longline => 150,
                FormationKind::Corner | FormationKind::Tee => 100,
                FormationKind::Cross => 120,
                FormationKind::Cluster => 200,
            }
        });
    let resonance = depth as u64 + wave.formations.len() as u64;
    energy.saturating_mul(resonance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolution::formations;

    fn ids(trial: &Trial) -> Vec<u64> {
        let mut ids: Vec<_> = trial
            .board
            .gems()
            .iter()
            .chain(&trial.pool.draw)
            .chain(&trial.pool.discard)
            .map(|g| g.id)
            .collect();
        ids.sort_unstable();
        ids
    }

    #[test]
    fn opening_boards_are_stable_playable_and_conserve_collection() {
        for seed in 1..=50 {
            for size in [6, 7, 8] {
                let trial = Trial::new(size, size, seed).unwrap();
                assert!(formations(trial.board()).is_empty());
                assert!(has_simple_match(trial.board()));
                assert_eq!(trial.composition(), [20; 6]);
                assert_eq!(ids(&trial), (0..120).collect::<Vec<_>>());
            }
        }
    }

    #[test]
    fn recycle_works_when_every_gem_is_on_board() {
        let gems = Board::new(8, 8).unwrap().gems().to_vec();
        let mut pool = Pool {
            draw: Vec::new(),
            discard: Vec::new(),
            rng: Rng::new(17),
        };
        let mut result = pool.refill(&gems[..5]);
        result.sort_by_key(|g| g.id);
        assert_eq!(result, gems[..5]);
        assert!(pool.draw.is_empty() && pool.discard.is_empty());
    }

    #[test]
    fn seeded_turns_preserve_ids_and_score() {
        let mut a = Trial::new(8, 8, 42).unwrap();
        let mut b = a.clone();
        for turn in 0..START_TURNS {
            if a.outcome != Outcome::Playing {
                break;
            }
            for trial in [&mut a, &mut b] {
                let mut drag = trial.begin_drag(Cell { x: 0, y: 0 }).unwrap();
                trial.move_drag(&mut drag, Cell { x: 7, y: 7 }, 100 * turn as u64);
                trial.finish_drag(drag);
                assert_eq!(ids(trial), (0..120).collect::<Vec<_>>());
            }
            assert_eq!(a, b);
        }
        assert_ne!(a.outcome, Outcome::Playing);
    }

    #[test]
    fn reject_monochrome_and_duplicate_ids() {
        let mut gems = Board::new(8, 8).unwrap().gems().to_vec();
        assert!(valid_collection(&gems, 64));
        gems[1].id = gems[0].id;
        assert!(!valid_collection(&gems, 64));
        for (i, gem) in gems.iter_mut().enumerate() {
            gem.id = i as u64;
            gem.kind = Kind::Ruby;
        }
        assert!(!valid_collection(&gems, 64));
    }

    #[test]
    fn stage_constraints_and_fresh_board() {
        let mut trial = Trial::new(8, 8, 42).unwrap();
        assert!(trial.next_stage(43).is_none());
        trial.outcome = Outcome::Won;
        let next = trial.next_stage(43).unwrap();
        assert_eq!(next.stage.modifier, Modifier::TemporalRift);
        assert_eq!(
            next.begin_drag(Cell { x: 0, y: 0 })
                .unwrap()
                .remaining_ms(0),
            7500
        );
        assert_eq!(next.score, 0);
        assert_eq!(ids(&trial), ids(&next));
        assert_ne!(trial.board(), next.board());
        assert_eq!(Stage::for_number(3).turns, 4);
    }

    #[test]
    fn crafting_is_transactional_and_persists() {
        let mut trial = Trial::new(8, 8, 42).unwrap();
        assert!(trial.craft(CollectionEdit::Convert(Kind::Ruby, Kind::Amber), 42));
        assert_eq!(trial.composition(), [19, 20, 20, 20, 20, 21]);
        assert!(trial.craft(CollectionEdit::Remove(Kind::Ruby), 42));
        assert!(trial.craft(CollectionEdit::Duplicate(Kind::Amber), 42));
        assert!(trial.craft(CollectionEdit::Acquire(Kind::Sapphire), 42));
        let before = trial.clone();
        assert!(!trial.craft(CollectionEdit::Convert(Kind::Ruby, Kind::Ruby), 42));
        assert_eq!(trial, before);
        trial.outcome = Outcome::Won;
        let board = trial.board().clone();
        assert!(trial.craft(CollectionEdit::Remove(Kind::Sapphire), 43));
        assert_eq!(trial.board(), &board);
        let next = trial.next_stage(43).unwrap();
        assert_eq!(next.collection(), trial.collection());
        assert_eq!(next.composition(), [18, 20, 20, 20, 20, 22]);
    }

    #[test]
    fn no_motion_does_not_consume_turn() {
        let mut trial = Trial::new(8, 8, 42).unwrap();
        let drag = trial.begin_drag(Cell { x: 0, y: 0 }).unwrap();
        trial.finish_drag(drag);
        assert_eq!(trial.turns_left, START_TURNS);
        assert_eq!(trial.score, 0);
    }
}
