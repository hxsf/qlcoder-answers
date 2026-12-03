use super::{chordal_orders, Backend, FixedMoves, Grid, Local, Sat};
use std::collections::BTreeMap;

// Each proven directed chain is traversed as one uninterrupted interval.
// Its cells can leave a tile and re-enter it with their relative order intact.
pub(super) struct Chains {
    id: Vec<usize>,
    pos: Vec<usize>,
}

impl Chains {
    pub(super) fn new(facts: &FixedMoves) -> Option<Self> {
        let n = facts.0.len();
        let mut id = vec![usize::MAX; n];
        let mut pos = vec![0; n];
        for head in 0..n {
            if facts.0[head][0] != usize::MAX {
                continue;
            }
            let mut v = head;
            let mut position = 0;
            while v != usize::MAX {
                if id[v] != usize::MAX {
                    return None;
                }
                id[v] = head;
                pos[v] = position;
                let next = facts.0[v][1];
                if next != usize::MAX && facts.0[next][0] != v {
                    return None;
                }
                v = next;
                position += 1;
            }
        }
        if id.contains(&usize::MAX) {
            None
        } else {
            Some(Self { id, pos })
        }
    }
}

struct Tile<'a> {
    facts: &'a FixedMoves,
    chains: &'a Chains,
    sat: Sat,
    always: i32,
    moves: BTreeMap<(usize, usize), i32>,
    orders: BTreeMap<(usize, usize), i32>,
}

impl Tile<'_> {
    fn before(&mut self, a: usize, b: usize) -> i32 {
        let (from, to) = (self.chains.id[a], self.chains.id[b]);
        if from == to {
            return if self.chains.pos[a] < self.chains.pos[b] {
                self.always
            } else {
                -self.always
            };
        }
        let v = *self
            .orders
            .entry((from.min(to), from.max(to)))
            .or_insert_with(|| self.sat.var());
        if from < to {
            v
        } else {
            -v
        }
    }

    fn movement(&mut self, a: usize, b: usize) -> i32 {
        if self.facts.requires(a, b) {
            return self.always;
        }
        if !self.facts.allows(a, b) || self.chains.id[a] == self.chains.id[b] {
            return -self.always;
        }
        if let Some(&lit) = self.moves.get(&(a, b)) {
            return lit;
        }
        let lit = self.sat.var();
        let ord = self.before(a, b);
        self.sat.add(&[-lit, ord]);
        self.moves.insert((a, b), lit);
        lit
    }

    fn turn(&mut self, a: usize, b: usize, c: usize) {
        let incoming = self.movement(a, b);
        if incoming == -self.always {
            return;
        }
        let onward = self.movement(b, c);
        if onward == self.always {
            return;
        }
        let ord = self.before(c, b);
        if ord != self.always {
            self.sat.add(&[-incoming, onward, ord]);
        }
    }
}

pub(super) fn build(
    grid: &Grid,
    cells: &[usize],
    backend: Backend,
    facts: &FixedMoves,
    chains: &Chains,
) -> Local {
    let mut sat = Sat::new(backend);
    let always = sat.var();
    sat.add(&[always]);
    let mut tile = Tile {
        facts,
        chains,
        sat,
        always,
        moves: BTreeMap::new(),
        orders: BTreeMap::new(),
    };
    for &v in cells {
        let neighbors = &grid.neighbors[v];
        for (incoming, fixed) in [(true, facts.0[v][0]), (false, facts.0[v][1])] {
            if fixed != usize::MAX {
                continue;
            }
            let mut options = [0; 4];
            let mut n = 0;
            for &u in neighbors.iter().flatten() {
                let lit = if incoming {
                    tile.movement(u, v)
                } else {
                    tile.movement(v, u)
                };
                if lit != -always {
                    options[n] = lit;
                    n += 1;
                }
            }
            tile.sat.add(&options[..n]);
            tile.sat.at_most_one(&options[..n]);
        }
        let [prev, next] = facts.0[v];
        for (dir, &n) in neighbors.iter().enumerate() {
            if let (Some(a), Some(c)) = (n, neighbors[(dir + 2) % 4]) {
                if prev != usize::MAX && prev != a || next == c {
                    continue;
                }
                tile.turn(a, v, c);
            }
        }
    }
    // Boundary vertices have additional incident edges outside the window.
    // Only impose upper bounds on the moves visible within this model.
    let mut outside = BTreeMap::<(usize, bool), Vec<i32>>::new();
    for (&(a, b), &lit) in &tile.moves {
        for (cell, out) in [(a, true), (b, false)] {
            if cells.binary_search(&cell).is_err() {
                outside.entry((cell, out)).or_default().push(lit);
            }
        }
    }
    for lits in outside.values() {
        tile.sat.at_most_one(lits);
    }
    // Only neighboring chain pairs used by a move or turn need order variables.
    let mut ids: Vec<_> = tile.orders.keys().flat_map(|&(a, b)| [a, b]).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut neighbors = vec![Vec::new(); ids.len()];
    for ((a, b), lit) in tile.orders {
        let a = ids.binary_search(&a).unwrap();
        let b = ids.binary_search(&b).unwrap();
        neighbors[a].push((b, lit));
        neighbors[b].push((a, -lit));
    }
    chordal_orders(&mut tile.sat, neighbors);
    Local {
        sat: tile.sat,
        arcs: tile.moves.into_iter().collect(),
        endpoints: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::degree;

    #[test]
    fn a_chain_leaving_and_reentering_the_tile_cannot_close_on_its_head() {
        let grid = Grid::parse("00\n00").unwrap();
        // 0 -> 2 -> 3 -> 1 goes around the square. A window containing
        // only cell 1 cannot see the edge at the far side (0 -> 2).
        let none = usize::MAX;
        let facts = FixedMoves(vec![[none, 2], [3, none], [0, 3], [2, 1]]);
        let chains = Chains::new(&facts).unwrap();
        for backend in [Backend::Minisat, Backend::Batsat, Backend::Cadical] {
            let mut local = degree::build(&grid, &[1], backend, Some(&facts));
            assert!(local.sat.solve(&[]).unwrap());
            let mut projected = build(&grid, &[1], backend, &facts, &chains);
            assert!(!projected.sat.solve(&[]).unwrap());
        }
    }
}
