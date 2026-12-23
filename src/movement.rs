use crate::board::{Board, Cell};

/// Real-time input is supplied by the caller as monotonic milliseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drag {
    held: Cell,
    started_at: Option<u64>,
    duration_ms: u64,
    swaps: usize,
}

impl Drag {
    pub fn begin(board: &Board, cell: Cell, duration_ms: u64) -> Option<Self> {
        board.gem(cell)?;
        Some(Self {
            held: cell,
            started_at: None,
            duration_ms,
            swaps: 0,
        })
    }

    pub fn held(&self) -> Cell {
        self.held
    }

    pub fn swaps(&self) -> usize {
        self.swaps
    }

    pub fn remaining_ms(&self, now: u64) -> u64 {
        self.duration_ms.saturating_sub(
            self.started_at
                .map_or(0, |started| now.saturating_sub(started)),
        )
    }

    pub fn expired(&self, now: u64) -> bool {
        self.started_at.is_some() && self.remaining_ms(now) == 0
    }

    /// Interpolate skipped cells with orthogonal steps; ties favor horizontal.
    /// The held gem follows this path, never jumping over cells.
    pub fn move_to(&mut self, board: &mut Board, target: Cell, now: u64) {
        if self.expired(now) || board.index(target).is_none() || target == self.held {
            return;
        }
        self.started_at.get_or_insert(now);
        if self.expired(now) {
            return;
        }
        let origin = self.held;
        let dx = origin.x.abs_diff(target.x);
        let dy = origin.y.abs_diff(target.y);
        let (mut x_steps, mut y_steps) = (0, 0);
        while self.held != target {
            let mut next = self.held;
            if x_steps < dx
                && (y_steps == dy || (2 * x_steps + 1) * dy <= (2 * y_steps + 1) * dx)
            {
                next.x = if target.x > origin.x {
                    next.x + 1
                } else {
                    next.x - 1
                };
                x_steps += 1;
            } else {
                next.y = if target.y > origin.y {
                    next.y + 1
                } else {
                    next.y - 1
                };
                y_steps += 1;
            }
            if !board.swap_adjacent(self.held, next) {
                break;
            }
            self.held = next;
            self.swaps += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_begins_on_displacement_and_skipped_cells_are_traversed() {
        let mut board = Board::new(8, 8).unwrap();
        let start = Cell { x: 0, y: 0 };
        let end = Cell { x: 4, y: 2 };
        let original = board.gem(start);
        let mut drag = Drag::begin(&board, start, 5000).unwrap();
        assert_eq!(drag.remaining_ms(100_000), 5000);
        drag.move_to(&mut board, end, 100_000);
        assert_eq!(drag.swaps(), 6);
        assert_eq!(board.gem(end), original);
        assert_eq!(drag.remaining_ms(101_000), 4000);
        let snapshot = board.clone();
        drag.move_to(&mut board, start, 105_000);
        assert_eq!(board, snapshot);
        assert!(drag.expired(105_000));
    }

    #[test]
    fn no_displacement_is_free_and_revisits_are_allowed() {
        let mut board = Board::new(6, 6).unwrap();
        let original = board.clone();
        let start = Cell { x: 1, y: 1 };
        let mut drag = Drag::begin(&board, start, 5000).unwrap();
        drag.move_to(&mut board, start, 6000);
        assert_eq!(drag.swaps(), 0);
        drag.move_to(&mut board, Cell { x: 2, y: 1 }, 7000);
        drag.move_to(&mut board, start, 7100);
        assert_eq!(board, original);
        assert_eq!(drag.swaps(), 2);
    }
}
