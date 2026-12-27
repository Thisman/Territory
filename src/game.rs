use std::collections::BTreeSet;

pub type Mask = u128;
pub type Shape = Vec<Hex>;

// Shape indices in inventory() order. Each tray slot is a separate piece.
pub const HAND_SIZE: usize = 12;
pub const TRAYS: [[usize; HAND_SIZE]; 2] = [
    [0, 1, 2, 3, 4, 4, 6, 7, 8, 9, 10, 11], // second triangle instead of the straight four
    [0, 1, 2, 4, 5, 6, 7, 8, 8, 9, 10, 11], // second zigzag instead of the bent three
];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Hex(pub i32, pub i32);

pub const DIR: [Hex; 6] = [
    Hex(1, 0),
    Hex(0, 1),
    Hex(-1, 1),
    Hex(-1, 0),
    Hex(0, -1),
    Hex(1, -1),
];

impl Hex {
    pub fn plus(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
    pub fn minus(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
    pub fn rotate(self) -> Self {
        Self(-self.1, self.0 + self.1)
    }
    pub fn flip(self) -> Self {
        Self(-self.0 - self.1, self.1)
    }
}

fn orientations(s: &Shape) -> BTreeSet<Shape> {
    let mut result = BTreeSet::new();
    let mut variant = s.clone();
    for _ in 0..2 {
        for _ in 0..6 {
            variant.sort();
            let origin = variant[0];
            result.insert(variant.iter().map(|p| p.minus(origin)).collect());
            variant.iter_mut().for_each(|p| *p = p.rotate());
        }
        variant.iter_mut().for_each(|p| *p = p.flip());
    }
    result
}

// Grow each free polyhex once, factoring out translations and all 12 symmetries.
fn inventory(max: usize) -> Vec<Shape> {
    let mut level = BTreeSet::from([vec![Hex(0, 0)]]);
    let mut all = Vec::new();
    for size in 1..=max {
        all.extend(level.iter().cloned());
        if size == max {
            break;
        }
        let mut next = BTreeSet::new();
        for shape in level {
            for p in &shape {
                for d in DIR {
                    let neighbor = p.plus(d);
                    if !shape.contains(&neighbor) {
                        let mut larger = shape.clone();
                        larger.push(neighbor);
                        next.insert(orientations(&larger).pop_first().unwrap());
                    }
                }
            }
        }
        level = next;
    }
    all
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub slot: usize,
    pub cells: Mask,
}

#[derive(Clone, Copy, Debug)]
pub struct Position {
    pub tiles: [Mask; 2],
    pub hand: [u16; 2],
    pub turn: usize,
}

impl Position {
    pub fn occupied(&self) -> Mask {
        self.tiles[0] | self.tiles[1]
    }
    pub fn has(&self, player: usize, slot: usize) -> bool {
        self.hand[player] & (1 << slot) != 0
    }
    pub fn after(mut self, m: Move) -> Self {
        self.tiles[self.turn] |= m.cells;
        self.hand[self.turn] &= !(1 << m.slot);
        self.turn ^= 1;
        self
    }
}

pub struct Board {
    pub grid: Vec<Hex>,
    pub shapes: Vec<Shape>,
    moves: Vec<Vec<Mask>>,
    neighbors: Vec<Mask>,
}

impl Board {
    pub fn new() -> Self {
        let (height, width, max) = (5, 10, 4);
        let mut grid = vec![];
        for r in 0..height * 2 {
            let taper = (height - 1 - r).max(r - height);
            let start = -r.min(height - 1);
            for q in start..start + width - taper {
                grid.push(Hex(q, r));
            }
        }
        let shapes = inventory(max);
        let mut b = Self {
            grid,
            shapes,
            moves: vec![],
            neighbors: vec![],
        };
        b.neighbors = b
            .grid
            .iter()
            .map(|p| DIR.iter().map(|&d| b.bit(p.plus(d))).sum())
            .collect();
        for s in &b.shapes {
            let mut list = BTreeSet::new();
            for variant in orientations(s) {
                for &p in &b.grid {
                    if let Some(m) = b.fit(&variant, p) {
                        list.insert(m);
                    }
                }
            }
            b.moves.push(list.into_iter().collect());
        }
        b
    }
    pub fn start(&self) -> Position {
        Position {
            tiles: [0; 2],
            hand: [(1 << HAND_SIZE) - 1; 2],
            turn: 0,
        }
    }
    pub fn bit(&self, p: Hex) -> Mask {
        self.grid.iter().position(|&x| x == p).map_or(0, |i| 1 << i)
    }
    pub fn fit(&self, s: &[Hex], origin: Hex) -> Option<Mask> {
        let mut mask = 0;
        for &p in s {
            let bit = self.bit(origin.plus(p));
            if bit == 0 || mask & bit != 0 {
                return None;
            }
            mask |= bit;
        }
        Some(mask)
    }
    pub fn playable(&self, pos: Position, slot: usize) -> bool {
        let shape = TRAYS[pos.turn][slot];
        pos.has(pos.turn, slot) && self.moves[shape].iter().any(|m| m & pos.occupied() == 0)
    }
    pub fn finished(&self, pos: Position) -> bool {
        !(0..HAND_SIZE).any(|slot| self.playable(pos, slot))
    }
    pub fn valid(&self, pos: Position, m: Move) -> bool {
        TRAYS[pos.turn].get(m.slot).is_some_and(|&shape| {
            pos.has(pos.turn, m.slot)
                && pos.occupied() & m.cells == 0
                && self.moves[shape].binary_search(&m.cells).is_ok()
        })
    }
    pub fn legal(&self, pos: Position) -> impl Iterator<Item = Move> + '_ {
        let tray = &TRAYS[pos.turn];
        tray.iter()
            .enumerate()
            // Equal shapes are adjacent. Score each placement only once in the bot.
            .filter(move |&(slot, &shape)| {
                pos.has(pos.turn, slot)
                    && (slot == 0 || tray[slot - 1] != shape || !pos.has(pos.turn, slot - 1))
            })
            .flat_map(move |(slot, &shape)| {
                self.moves[shape]
                    .iter()
                    .filter(move |&&m| m & pos.occupied() == 0)
                    .map(move |&cells| Move { slot, cells })
            })
    }
    pub fn border(&self, mut cells: Mask) -> Mask {
        let mut out = 0;
        while cells != 0 {
            out |= self.neighbors[cells.trailing_zeros() as usize];
            cells &= cells - 1;
        }
        out
    }
    pub fn largest(&self, mut cells: Mask) -> Mask {
        let mut best: Mask = 0;
        while cells != 0 {
            let mut group = 0;
            let mut edge = cells.isolate_lowest_one();
            while edge != 0 {
                group |= edge;
                cells &= !edge;
                edge = self.border(edge) & cells;
            }
            if group.count_ones() > best.count_ones() {
                best = group;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cover(b: &Board, left: Mask, hand: u16, side: usize, moves: &mut Vec<Move>) -> bool {
        if left == 0 {
            return hand == 0;
        }
        let bit = left.isolate_lowest_one();
        for (slot, &shape) in TRAYS[side].iter().enumerate().rev() {
            if hand & (1 << slot) == 0 {
                continue;
            }
            for &cells in &b.moves[shape] {
                if cells & bit != 0
                    && cells & left == cells
                    && cover(b, left ^ cells, hand ^ (1 << slot), side, moves)
                {
                    moves.push(Move { slot, cells });
                    return true;
                }
            }
        }
        false
    }
    #[test]
    fn exact_partition() {
        let b = Board::new();
        assert_eq!(b.grid.len(), 80);
        let mut p = b.start();
        let first = (1u128 << 39) - 1;
        let sectors = [first, ((1u128 << 80) - 1) ^ first];
        let mut paths = [vec![], vec![]];
        for (side, area) in sectors.into_iter().enumerate() {
            assert!(TRAYS[side].is_sorted());
            assert_eq!(b.largest(area), area);
            assert!(cover(&b, area, p.hand[side], side, &mut paths[side]));
            assert_eq!(paths[side].len(), 12);
        }
        for _ in 0..24 {
            let m = paths[p.turn].pop().unwrap();
            assert!(!b.finished(p));
            assert!(b.valid(p, m));
            p = p.after(m);
        }
        assert_eq!(p.tiles, sectors);
        assert_eq!(p.hand, [0, 0]);
        assert!(b.finished(p));
    }

    #[test]
    fn copies_are_independent_but_bot_moves_are_unique() {
        let b = Board::new();
        for (side, duplicate, missing) in [(0, 4, 5), (1, 8, 3)] {
            let start = Position {
                turn: side,
                ..b.start()
            };
            let copies: Vec<_> = (0..HAND_SIZE)
                .filter(|&i| TRAYS[side][i] == duplicate)
                .collect();
            assert_eq!(copies.len(), 2);
            assert!(!TRAYS[side].contains(&missing));
            let cells = b.moves[duplicate][0];
            assert_eq!(b.legal(start).filter(|m| m.cells == cells).count(), 1);
            for &slot in &copies {
                let first = Move { slot, cells };
                assert!(b.valid(start, first));
                let mut p = start.after(first);
                assert!(!p.has(side, slot));
                p = p.after(b.legal(p).next().unwrap());
                let second = b.legal(p).find(|m| copies.contains(&m.slot)).unwrap();
                assert_ne!(second.slot, slot);
                assert!(!b.valid(p, Move { slot, ..second }));
                assert!(b.valid(p, second));
                p = p.after(second);
                assert!(copies.iter().all(|&i| !p.has(side, i)));
            }
        }
    }
    #[test]
    fn sectors_and_blocked_moves() {
        let b = Board::new();
        assert_eq!(b.largest(0), 0);
        assert_eq!(b.largest(7 | (1 << 23)), 7);
        assert_eq!(
            b.largest(b.bit(Hex(0, 0)) | b.bit(Hex(-1, 1))).count_ones(),
            2
        );
        let a = Move { slot: 0, cells: 1 };
        let pos = b.start().after(a);
        assert!(!b.valid(pos, a));
        assert!(!b.valid(
            pos,
            Move {
                slot: 1,
                cells: 2 | (1 << 23)
            }
        ));
        assert!(!b.valid(
            pos,
            Move {
                slot: 0,
                cells: 1 << 80
            }
        ));
        assert!(!b.valid(
            pos.after(Move { slot: 0, cells: 2 }),
            Move { slot: 0, cells: 4 }
        ));
        assert!(b.fit(&[Hex(0, 0), Hex(-1, 0)], Hex(0, 0)).is_none());
        let almost = Position {
            tiles: [(1 << 79) - 1, 0],
            turn: 1,
            hand: [1, 2],
        };
        assert!(b.finished(almost));
        assert!(!b.finished(Position { turn: 0, ..almost }));
    }
}
