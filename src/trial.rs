use crate::{
    board::{Board, Cell, Gem, Kind},
    movement::Drag,
    resolution::{FormationKind, Resolution, Rng, has_simple_match, resolve},
};

pub const START_TURNS: u32 = 5;
pub const DRAG_MS: u64 = 5000;
pub const TARGET_SCORE: u64 = 1800;
const WAVE_LIMIT: usize = 100;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trial {
    board: Board,
    pool: Pool,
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
        if !valid_collection(&gems, width * height) {
            return None;
        }
        let mut pool = Pool {
            draw: gems,
            discard: Vec::new(),
            rng: Rng::new(seed),
        };
        let board = pool.deal(width, height)?;
        Some(Self {
            board,
            pool,
            score: 0,
            turns_left: START_TURNS,
            outcome: Outcome::Playing,
            last: Resolution::default(),
            last_score: 0,
        })
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    /// Return composition only, not the order of future draws.
    pub fn composition(&self) -> [usize; 6] {
        let mut counts = [0; 6];
        for gem in self
            .board
            .gems()
            .iter()
            .chain(&self.pool.draw)
            .chain(&self.pool.discard)
        {
            counts[gem.kind as usize] += 1;
        }
        counts
    }

    pub fn begin_drag(&self, cell: Cell) -> Option<Drag> {
        if self.outcome != Outcome::Playing {
            return None;
        }
        Drag::begin(&self.board, cell, DRAG_MS)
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
        self.last_score = score_resolution(&self.last);
        self.score = self.score.saturating_add(self.last_score);
        if self.score >= TARGET_SCORE {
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
            let energy =
                wave.formations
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
            total.saturating_add(energy.saturating_mul(resonance))
        })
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
    fn no_motion_does_not_consume_turn() {
        let mut trial = Trial::new(8, 8, 42).unwrap();
        let drag = trial.begin_drag(Cell { x: 0, y: 0 }).unwrap();
        trial.finish_drag(drag);
        assert_eq!(trial.turns_left, START_TURNS);
        assert_eq!(trial.score, 0);
    }
}
