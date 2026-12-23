/// Row zero is the top of the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ruby,
    Sapphire,
    Emerald,
    Amethyst,
    Topaz,
    Amber,
}

impl Kind {
    pub const ALL: [Self; 6] = [
        Self::Ruby,
        Self::Sapphire,
        Self::Emerald,
        Self::Amethyst,
        Self::Topaz,
        Self::Amber,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gem {
    pub id: u64,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    width: usize,
    height: usize,
    cells: Vec<Gem>,
}

impl Board {
    pub fn new(width: usize, height: usize) -> Option<Self> {
        if !(3..=12).contains(&width) || !(3..=12).contains(&height) {
            return None;
        }
        let cells = (0..width * height)
            .map(|i| Gem {
                id: i as u64,
                kind: Kind::ALL[(i % width + 2 * (i / width)) % 6],
            })
            .collect();
        Some(Self {
            width,
            height,
            cells,
        })
    }

    pub fn from_gems(width: usize, height: usize, cells: Vec<Gem>) -> Option<Self> {
        if !(3..=12).contains(&width)
            || !(3..=12).contains(&height)
            || cells.len() != width * height
        {
            return None;
        }
        let mut ids = std::collections::HashSet::new();
        if !cells.iter().all(|gem| ids.insert(gem.id)) {
            return None;
        }
        Some(Self {
            width,
            height,
            cells,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn gems(&self) -> &[Gem] {
        &self.cells
    }

    pub fn index(&self, cell: Cell) -> Option<usize> {
        if cell.x < self.width && cell.y < self.height {
            Some(cell.y * self.width + cell.x)
        } else {
            None
        }
    }

    pub fn gem(&self, cell: Cell) -> Option<Gem> {
        self.index(cell).map(|i| self.cells[i])
    }

    pub fn swap_adjacent(&mut self, a: Cell, b: Cell) -> bool {
        let (Some(ai), Some(bi)) = (self.index(a), self.index(b)) else {
            return false;
        };
        if a.x.abs_diff(b.x) + a.y.abs_diff(b.y) != 1 {
            return false;
        }
        self.cells.swap(ai, bi);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn configurable_board_has_unique_ids() {
        for size in [6, 7, 8] {
            let board = Board::new(size, size).unwrap();
            assert_eq!(board.gems().len(), size * size);
            let ids: HashSet<_> = board.gems().iter().map(|gem| gem.id).collect();
            assert_eq!(ids.len(), size * size);
        }
        assert!(Board::new(0, 8).is_none());
    }

    #[test]
    fn only_orthogonal_adjacent_swaps_are_allowed() {
        let mut board = Board::new(8, 8).unwrap();
        let a = Cell { x: 0, y: 0 };
        let b = Cell { x: 1, y: 0 };
        let before = board.clone();
        assert!(!board.swap_adjacent(a, Cell { x: 1, y: 1 }));
        assert!(!board.swap_adjacent(a, Cell { x: 0, y: 8 }));
        assert_eq!(board, before);
        assert!(board.swap_adjacent(a, b));
        assert_eq!(board.gem(a), before.gem(b));
        assert_eq!(board.gem(b), before.gem(a));
    }
}
