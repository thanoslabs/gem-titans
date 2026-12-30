use crate::board::{Board, Cell, Gem, Kind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormationKind {
    Triplet,
    Quad,
    Quint,
    Longline,
    Corner,
    Tee,
    Cross,
    Cluster,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Formation {
    pub kind: FormationKind,
    pub cells: Vec<usize>,
}

/// Match maximal lines, then merge runs that share a cell. Each gem is
/// cleared and scored at most once in a wave.
pub fn formations(board: &Board) -> Vec<Formation> {
    let w = board.width();
    let h = board.height();
    let gems = board.gems();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let start = x;
            let kind = gems[y * w + x].kind;
            while x < w && gems[y * w + x].kind == kind {
                x += 1;
            }
            if x - start >= 3 {
                groups.push((start..x).map(|i| y * w + i).collect());
            }
        }
    }
    for x in 0..w {
        let mut y = 0;
        while y < h {
            let start = y;
            let kind = gems[y * w + x].kind;
            while y < h && gems[y * w + x].kind == kind {
                y += 1;
            }
            if y - start >= 3 {
                let mut group: Vec<_> = (start..y).map(|i| i * w + x).collect();
                let mut i = 0;
                while i < groups.len() {
                    if groups[i].iter().any(|cell| group.contains(cell)) {
                        group.extend(groups.remove(i));
                        i = 0;
                    } else {
                        i += 1;
                    }
                }
                group.sort_unstable();
                group.dedup();
                groups.push(group);
            }
        }
    }
    groups.sort_by_key(|group| group[0]);
    groups
        .into_iter()
        .map(|cells| {
            let horizontal = cells.iter().all(|i| i / w == cells[0] / w);
            let vertical = cells.iter().all(|i| i % w == cells[0] % w);
            let kind = if horizontal || vertical {
                match cells.len() {
                    3 => FormationKind::Triplet,
                    4 => FormationKind::Quad,
                    5 => FormationKind::Quint,
                    _ => FormationKind::Longline,
                }
            } else if cells.len() == 5 {
                let degree = cells
                    .iter()
                    .map(|&a| {
                        cells
                            .iter()
                            .filter(|&&b| {
                                a % w == b % w && (a / w).abs_diff(b / w) == 1
                                    || a / w == b / w && (a % w).abs_diff(b % w) == 1
                            })
                            .count()
                    })
                    .max()
                    .unwrap_or(0);
                match degree {
                    4 => FormationKind::Cross,
                    3 => FormationKind::Tee,
                    _ => FormationKind::Corner,
                }
            } else {
                FormationKind::Cluster
            };
            Formation { kind, cells }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wave {
    pub formations: Vec<Formation>,
    pub cleared: Vec<Gem>,
    pub before: Board,
    pub after: Board,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Resolution {
    pub waves: Vec<Wave>,
    pub capped: bool,
}

/// Refill receives cleared identities in row-major order and must return
/// exactly that many distinct, available gems. Gravity is column-major,
/// filling empty cells bottom-to-top after the survivors settle.
pub fn resolve(
    board: &mut Board,
    wave_limit: usize,
    mut refill: impl FnMut(&[Gem]) -> Vec<Gem>,
) -> Resolution {
    let mut result = Resolution::default();
    for _ in 0..wave_limit {
        let found = formations(board);
        if found.is_empty() {
            return result;
        }
        let w = board.width();
        let h = board.height();
        let mut marked = vec![false; w * h];
        for formation in &found {
            for &index in &formation.cells {
                marked[index] = true;
            }
        }
        let cleared: Vec<_> = board
            .gems()
            .iter()
            .zip(&marked)
            .filter_map(|(&gem, &matched)| matched.then_some(gem))
            .collect();
        let fresh = refill(&cleared);
        if fresh.len() != cleared.len() {
            result.capped = true;
            return result;
        }
        let mut cells = board.gems().to_vec();
        let mut incoming = fresh.into_iter();
        for x in 0..w {
            let mut dst = h;
            for y in (0..h).rev() {
                if !marked[y * w + x] {
                    dst -= 1;
                    cells[dst * w + x] = board.gems()[y * w + x];
                }
            }
            for y in (0..dst).rev() {
                cells[y * w + x] = incoming.next().expect("validated refill count");
            }
        }
        let Some(next) = Board::from_gems(w, h, cells) else {
            result.capped = true;
            return result;
        };
        let before = std::mem::replace(board, next);
        result.waves.push(Wave {
            formations: found,
            cleared,
            before,
            after: board.clone(),
        });
    }
    result.capped = !formations(board).is_empty();
    result
}

/// Small platform-independent seeded PRNG for reproducible simulations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    pub fn index(&mut self, upper: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % upper as u64) as usize
    }

    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (1..values.len()).rev() {
            values.swap(i, self.index(i + 1));
        }
    }
}

/// Temporary unbounded refill source for M3, replaced by the finite pool in M4.
pub struct Generator {
    rng: Rng,
    next_id: u64,
}

impl Generator {
    pub fn new(seed: u64, next_id: u64) -> Self {
        Self {
            rng: Rng::new(seed),
            next_id,
        }
    }

    pub fn refill(&mut self, cleared: &[Gem]) -> Vec<Gem> {
        cleared
            .iter()
            .map(|_| {
                let gem = Gem {
                    id: self.next_id,
                    kind: Kind::ALL[self.rng.index(Kind::ALL.len())],
                };
                self.next_id += 1;
                gem
            })
            .collect()
    }
}

/// Useful for opening board validation; timed dragging can create more
/// possibilities than the single-swap moves checked here.
pub fn has_simple_match(board: &Board) -> bool {
    suggested_swap(board).is_some()
}

/// A deterministic single-swap hint for the guided tutorial.
pub fn suggested_swap(board: &Board) -> Option<(Cell, Cell)> {
    for y in 0..board.height() {
        for x in 0..board.width() {
            for b in [Cell { x: x + 1, y }, Cell { x, y: y + 1 }] {
                let mut copy = board.clone();
                if copy.swap_adjacent(Cell { x, y }, b) && !formations(&copy).is_empty() {
                    return Some((Cell { x, y }, b));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(rows: &[&str]) -> Board {
        let gems = rows
            .iter()
            .flat_map(|row| row.bytes())
            .enumerate()
            .map(|(i, ch)| Gem {
                id: i as u64,
                kind: Kind::ALL[(ch - b'0') as usize],
            })
            .collect();
        Board::from_gems(rows[0].len(), rows.len(), gems).unwrap()
    }

    #[test]
    fn overlap_is_one_cross_and_independent_lines_are_separate() {
        let board = fixture(&["12012", "20003", "31021", "44423", "12345"]);
        let found = formations(&board);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].kind, FormationKind::Cross);
        assert_eq!(found[0].cells.len(), 5);
        assert_eq!(found[1].kind, FormationKind::Triplet);
    }

    #[test]
    fn gravity_preserves_survivors_and_cascades_are_bounded() {
        let mut board = fixture(&["123", "000", "345"]);
        let before = board.clone();
        let result = resolve(&mut board, 1, |removed| {
            removed
                .iter()
                .map(|gem| Gem {
                    id: gem.id + 100,
                    kind: Kind::Ruby,
                })
                .collect()
        });
        assert_eq!(result.waves.len(), 1);
        assert_eq!(board.gems()[3..6], before.gems()[0..3]);
        assert_eq!(board.gems()[6..9], before.gems()[6..9]);
        assert!(result.capped);
    }

    #[test]
    fn seeded_refill_is_reproducible() {
        let mut a = fixture(&["123", "000", "345"]);
        let mut b = a.clone();
        let mut first = Generator::new(42, 100);
        let mut second = Generator::new(42, 100);
        assert_eq!(
            resolve(&mut a, 10, |g| first.refill(g)),
            resolve(&mut b, 10, |g| second.refill(g))
        );
        assert_eq!(a, b);
    }
}
