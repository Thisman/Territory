use crate::game::{Board, Move, Position};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

// The gameplay and the exhaustive match test use exactly the same choices.
// None of the policies has access to the opponent's difficulty.
pub fn choose(b: &Board, p: Position, level: Level, seed: u64) -> Option<Move> {
    let moves = candidates(b, p, level);
    select(&moves, level, seed)
}

fn select(moves: &[Move], level: Level, seed: u64) -> Option<Move> {
    if moves.is_empty() {
        return None;
    }
    let index = match level {
        Level::Hard => usize::from(moves.len() > 1 && seed.is_multiple_of(5)),
        _ => seed as usize % moves.len(),
    };
    Some(moves[index])
}

// Spread equivalent openings across the board instead of favouring one edge.
fn openings(list: &[(i32, Move)], limit: usize) -> Vec<Move> {
    let Some(&(top, _)) = list.first() else {
        return vec![];
    };
    let count = list.iter().take_while(|&&(n, _)| n == top).count();
    let n = limit.min(count);
    (0..n)
        .map(|i| list[(2 * i + 1) * count / (2 * n)].1)
        .collect()
}

fn candidates(b: &Board, p: Position, level: Level) -> Vec<Move> {
    let opening = p.tiles[p.turn] == 0;
    match level {
        Level::Easy => {
            // Explore open areas with a single scout, then favour pieces
            // with lots of empty neighbours, even far from the main group.
            let mut list: Vec<_> = b
                .legal(p)
                .map(|m| {
                    let adjacent = b.border(m.cells);
                    let free = (adjacent & !p.occupied() & !m.cells).count_ones() as i32;
                    let friendly = (adjacent & p.tiles[p.turn]).count_ones() as i32;
                    let value = if opening {
                        free - 100 * m.cells.count_ones() as i32
                    } else {
                        10 * free + friendly
                    };
                    (value, m)
                })
                .collect();
            list.sort_by_key(|&(value, _)| -value);
            if opening {
                openings(&list, 8)
            } else {
                list.into_iter().take(2).map(|(_, m)| m).collect()
            }
        }
        Level::Medium if opening => {
            let mut list: Vec<_> = b.legal(p).map(|m| (growth(b, p, m), m)).collect();

            list.sort_by_key(|&(value, _)| -value);
            openings(&list, 4)
        }
        Level::Medium => greedy(b, p).into_iter().collect(),
        Level::Hard => plan(b, p),
    }
}

fn growth(b: &Board, p: Position, m: Move) -> i32 {
    let group = b.largest(p.tiles[p.turn] | m.cells);
    let room = b.border(group) & !p.occupied() & !m.cells;
    100 * group.count_ones() as i32 + room.count_ones() as i32
}

fn greedy(b: &Board, p: Position) -> Option<Move> {
    b.legal(p).max_by_key(|&m| growth(b, p, m))
}

fn pressure(b: &Board, p: Position, m: Move) -> i32 {
    let adjacent = (b.border(m.cells) & p.tiles[p.turn ^ 1]).count_ones() as i32;
    3 * growth(b, p, m) + 2 * adjacent
}

// Play a plausible continuation to the actual no-moves boundary. Estimate
// margin against both an expanding opponent and one who favours contact.
fn forecast(b: &Board, mut p: Position, side: usize, aggressive: bool) -> i32 {
    loop {
        let next = if aggressive && p.turn != side {
            b.legal(p).max_by_key(|&m| pressure(b, p, m))
        } else {
            greedy(b, p)
        };
        let Some(m) = next else {
            break;
        };
        p = p.after(m);
    }
    let scores = p.tiles.map(|t| b.largest(t).count_ones() as i32);
    scores[side] - scores[side ^ 1]
}

fn plan(b: &Board, p: Position) -> Vec<Move> {
    let mut list: Vec<_> = b.legal(p).map(|m| (pressure(b, p, m), m)).collect();
    list.sort_by_key(|&(value, _)| -value);
    list.truncate(16);
    // Keep the natural continuation of the previous rollout, even when
    // the pressure heuristic filters it out of the shortlist.
    if let Some(m) = greedy(b, p)
        && !list.iter().any(|&(_, item)| item == m)
    {
        list.push((pressure(b, p, m), m));
    }
    let mut evaluated: Vec<_> = list
        .into_iter()
        .map(|(priority, m)| {
            let node = p.after(m);
            let margin = forecast(b, node, p.turn, false);
            let other = forecast(b, node, p.turn, true);
            // Weight expansion 3:1 and reward the outcome as well as the margin.
            let utility = |n: i32| n + 20 * n.signum();
            let value = 3 * utility(margin) + utility(other);
            ((value, priority), margin, m)
        })
        .collect();
    evaluated.sort_by_key(|&(score, _, _)| std::cmp::Reverse(score));
    let Some(&(best, lead, m)) = evaluated.first() else {
        return vec![];
    };
    let mut moves = vec![m];
    // Choose a strictly weaker alternative only when the projected cost
    // is small. Never deliberately turn a forecast win into a draw/loss.
    if p.hand[p.turn].count_ones() > 1
        && let Some(&(_, _, second)) = evaluated.iter().skip(1).find(|&&(score, margin, _)| {
            score.0 < best.0
                && best.0 - score.0 <= 4
                && margin >= lead - 1
                && margin.signum() >= lead.signum()
        })
    {
        moves.push(second);
    }
    moves
}
#[cfg(test)]
mod tests {
    use super::*;
    use Level::*;
    #[derive(Default)]
    struct Results {
        games: usize,
        min_lead: i32,
        turns: f64,
        errors: f64,
        clean: f64,
    }

    // Visit every possible game history, even consecutive mistakes. Weigh
    // histories by play probability to avoid overcounting rare alternatives.
    fn walk(b: &Board, p: Position, levels: [Level; 2], prob: f64, clean: bool, s: &mut Results) {
        let level = levels[p.turn];
        let moves = candidates(b, p, level);
        if moves.is_empty() {
            assert!(b.finished(p));
            let scores = p.tiles.map(|t| b.largest(t).count_ones() as i32);
            let strong = usize::from((levels[1] as u8) > (levels[0] as u8));
            let margin = scores[strong] - scores[strong ^ 1];
            assert!(margin > 0, "{levels:?}, scores={scores:?}, position={p:?}");
            s.min_lead = if s.games == 0 {
                margin
            } else {
                s.min_lead.min(margin)
            };
            s.games += 1;
            if clean {
                s.clean += prob;
            }
            return;
        }
        if level == Hard {
            s.turns += prob;
        }
        let period = if level == Hard { 5 } else { moves.len() as u64 };
        for (i, &m) in moves.iter().enumerate() {
            assert!(b.valid(p, m));
            let weight = (0..period)
                .filter(|&seed| select(&moves, level, seed) == Some(m))
                .count();
            assert!(weight > 0);
            let next_prob = prob * weight as f64 / period as f64;
            let mistake = level == Hard && i == 1;
            if mistake {
                s.errors += next_prob;
            }
            walk(b, p.after(m), levels, next_prob, clean && !mistake, s);
        }
    }

    #[test]
    fn all_difficulty_paths() {
        let b = Board::new();
        for levels in [
            [Medium, Easy],
            [Easy, Medium],
            [Hard, Medium],
            [Medium, Hard],
        ] {
            let mut s = Results::default();
            walk(&b, b.start(), levels, 1., true, &mut s);
            println!("{levels:?} wins={} minimum lead={}", s.games, s.min_lead);
            if levels.contains(&Hard) {
                assert!(s.errors > 0. && s.clean > 0. && s.clean < 1.);
                println!(
                    "Hard lower-rated moves {:.2}%, games with mistakes {:.2}%",
                    100. * s.errors / s.turns,
                    100. * (1. - s.clean)
                );
            }
        }
    }

    #[test]
    fn every_pair_finishes() {
        let b = Board::new();
        for first in [Easy, Medium, Hard] {
            for second in [Easy, Medium, Hard] {
                let mut p = b.start();
                let mut turns = 0;
                while let Some(m) = choose(&b, p, [first, second][p.turn], 1234567 + turns * 4133) {
                    assert!(b.valid(p, m));
                    assert!(!b.finished(p));
                    p = p.after(m);
                    turns += 1;
                    assert!(turns <= 2 * crate::game::HAND_SIZE as u64);
                }
                assert!(b.finished(p));
                assert_eq!(p.tiles[0] & p.tiles[1], 0);
            }
        }
    }
}
