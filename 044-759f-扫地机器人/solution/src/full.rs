use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use crate::{window::Proofs, Backend, Grid, Sat};

#[derive(Debug, Default)]
pub struct FullStats {
    pub forced: usize,
    pub chains: usize,
    /// Lazy acyclicity clauses, including movement and turn dependencies.
    pub cuts: usize,
}

// Emit each phase on entry so a process killed by the wall deadline still
// identifies the unfinished operation. Counters include only completed calls.
struct FullTrace {
    started: Instant,
    enabled: bool,
    iteration: usize,
    first_sat: Duration,
    later_sat: Duration,
    extract: Duration,
    add_cuts: Duration,
}

impl FullTrace {
    fn new() -> Self {
        Self {
            started: Instant::now(),
            enabled: std::env::var_os("QLCODER_FULL_PROFILE").as_deref()
                == Some(std::ffi::OsStr::new("1")),
            iteration: 0,
            first_sat: Duration::ZERO,
            later_sat: Duration::ZERO,
            extract: Duration::ZERO,
            add_cuts: Duration::ZERO,
        }
    }

    fn phase(&self, name: &str, stats: &FullStats) {
        if self.enabled {
            let ms = |d: Duration| d.as_secs_f64() * 1000.;
            eprintln!(
                "full_phase={name} thread={:?} full_elapsed_ms={:.3} iteration={} \
                 full_forced={} full_chains={} full_cuts={} first_sat_ms={:.3} \
                 later_sat_ms={:.3} extract_ms={:.3} add_cuts_ms={:.3}",
                std::thread::current().id(),
                ms(self.started.elapsed()),
                self.iteration,
                stats.forced,
                stats.chains,
                stats.cuts,
                ms(self.first_sat),
                ms(self.later_sat),
                ms(self.extract),
                ms(self.add_cuts)
            );
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Links {
    prev: Option<usize>,
    next: Option<usize>,
}

fn possible(links: &[Links], a: usize, b: usize) -> bool {
    links[a].next.is_none_or(|v| v == b)
        && links[b].prev.is_none_or(|v| v == a)
        && links[a].prev != Some(b)
        && links[b].next != Some(a)
}

fn connect(links: &mut [Links], a: usize, b: usize) -> Option<bool> {
    if !possible(links, a, b) {
        return None;
    }
    let changed = links[a].next.is_none();
    links[a].next = Some(b);
    links[b].prev = Some(a);
    Some(changed)
}

// Binding one edge can rule out another window's last endpoint, or leave a
// neighboring non-endpoint with only one possible way in or out.
fn propagate(grid: &Grid, proofs: &Proofs, starts: &[bool], ends: &[bool]) -> Option<Vec<Links>> {
    let mut links = vec![Links::default(); grid.cells.len()];
    let mut applied = vec![false; proofs.windows.len()];
    loop {
        let mut changed = false;
        for (i, window) in proofs.windows.iter().enumerate() {
            if applied[i]
                || window.cells.iter().any(|&v| {
                    (starts[v] && links[v].prev.is_none()) || (ends[v] && links[v].next.is_none())
                })
            {
                continue;
            }
            if window.requires_endpoint {
                return None;
            }
            for &(a, b) in &window.forced {
                changed |= connect(&mut links, a, b)?;
            }
            applied[i] = true;
        }
        for (v, neighbors) in grid.neighbors.iter().enumerate() {
            if !starts[v] && links[v].prev.is_none() {
                let mut it = neighbors
                    .iter()
                    .flatten()
                    .copied()
                    .filter(|&u| possible(&links, u, v));
                let u = it.next()?;
                if it.next().is_none() {
                    changed |= connect(&mut links, u, v)?;
                }
            }
            if !ends[v] && links[v].next.is_none() {
                let mut it = neighbors
                    .iter()
                    .flatten()
                    .copied()
                    .filter(|&u| possible(&links, v, u));
                let u = it.next()?;
                if it.next().is_none() {
                    changed |= connect(&mut links, v, u)?;
                }
            }
        }
        if !changed {
            return Some(links);
        }
    }
}

fn exactly_one(sat: &mut Sat, lits: &[i32]) {
    sat.add(lits);
    sat.at_most_one(lits);
}

pub fn forced_moves(grid: &Grid, proofs: &Proofs) -> Option<Vec<(usize, usize)>> {
    let links = propagate(grid, proofs, &proofs.starts, &proofs.ends)?;
    Some(
        links
            .iter()
            .enumerate()
            .filter_map(|(from, link)| link.next.map(|to| (from, to)))
            .collect(),
    )
}

struct Chains {
    endpoints: Vec<(usize, usize)>,
    id: Vec<usize>,
    pos: Vec<usize>,
}

impl Chains {
    fn new(links: &[Links]) -> Option<Self> {
        let mut chains = Self {
            endpoints: Vec::new(),
            id: vec![usize::MAX; links.len()],
            pos: vec![0; links.len()],
        };
        for (head, link) in links.iter().enumerate() {
            if link.prev.is_some() {
                continue;
            }
            let chain = chains.endpoints.len();
            let mut tail = head;
            let mut position = 0;
            loop {
                chains.id[tail] = chain;
                chains.pos[tail] = position;
                let Some(next) = links[tail].next else { break };
                tail = next;
                position += 1;
            }
            chains.endpoints.push((head, tail));
        }
        // A directed ring of forced moves has no head and can't join a path.
        (!chains.id.contains(&usize::MAX)).then_some(chains)
    }
}

struct OrderRule {
    from: usize,
    to: usize,
    guards: [i32; 2],
    order: i32,
}

struct Orders<'a> {
    chains: &'a Chains,
    always: i32,
    pairs: HashMap<(usize, usize), i32>,
    rules: Vec<OrderRule>,
}

impl Orders<'_> {
    fn imply(&mut self, sat: &mut Sat, a: usize, b: usize, guards: [i32; 2]) {
        if guards.contains(&-self.always) || guards[0] == -guards[1] {
            return;
        }
        let (from, to) = (self.chains.id[a], self.chains.id[b]);
        if from == to {
            if self.chains.pos[a] >= self.chains.pos[b] {
                sat.add(&[-guards[0], -guards[1]]);
            }
            return;
        }
        // A single signed literal represents the two orientations. Opposite
        // precedence requirements conflict immediately in unit propagation.
        let pair = (from.min(to), from.max(to));
        let var = *self.pairs.entry(pair).or_insert_with(|| sat.var());
        let order = if from < to { var } else { -var };
        sat.add(&[-guards[0], -guards[1], order]);
        self.rules.push(OrderRule {
            from,
            to,
            guards,
            order,
        });
    }

    // Tracing every directed grid edge with the face on its right visits each
    // face boundary once. In every legal route each fixed chain is one
    // contiguous interval. Project the closed walk onto chains, dropping
    // same-chain edges: the remaining strict chain orders cannot all point
    // around the walk in either direction. DFS still handles other cycles.
    fn face_cuts(&self, sat: &mut Sat, grid: &Grid) {
        let mut walked = vec![[false; 4]; grid.cells.len()];
        for origin in 0..walked.len() {
            for initial_dir in 0..4 {
                if walked[origin][initial_dir] || grid.neighbors[origin][initial_dir].is_none() {
                    continue;
                }
                let mut boundary = Vec::new();
                let mut complete = true;
                let (mut cell, mut dir) = (origin, initial_dir);
                while !walked[cell][dir] {
                    walked[cell][dir] = true;
                    let next = grid.neighbors[cell][dir].unwrap();
                    let a = self.chains.id[cell];
                    let b = self.chains.id[next];
                    if complete && a != b {
                        match self.pairs.get(&(a.min(b), a.max(b))) {
                            Some(&order) => boundary.push(if a < b { order } else { -order }),
                            None => complete = false,
                        }
                    }
                    // Right, straight, left, then back along a bridge.
                    dir = [(dir + 1) % 4, dir, (dir + 3) % 4, (dir + 2) % 4]
                        .into_iter()
                        .find(|&d| grid.neighbors[next][d].is_some())
                        .unwrap();
                    cell = next;
                }
                if complete && boundary.len() >= 3 {
                    Self::forbid_boundary(sat, &mut boundary);
                }
            }
        }
    }

    fn forbid_boundary(sat: &mut Sat, boundary: &mut Vec<i32>) {
        // Crossing a bridge in both directions already makes the conjunction
        // false. Repeated crossings in the same direction need one literal.
        boundary.sort_unstable_by_key(|&lit| (lit.abs(), lit));
        boundary.dedup();
        if boundary.windows(2).any(|pair| pair[0] == -pair[1]) {
            return;
        }
        sat.add(boundary);
        for lit in boundary.iter_mut() {
            *lit = -*lit;
        }
        sat.add(boundary);
    }
}

// Reuse the flat clause storage across iterations. The last cycle is
// recorded in full before the literal budget is checked.
#[derive(Default)]
struct CycleCuts {
    literals: Vec<i32>,
    ends: Vec<usize>,
}

impl CycleCuts {
    fn clauses(&self) -> impl Iterator<Item = &[i32]> {
        let mut start = 0;
        self.ends.iter().map(move |&end| {
            let clause = &self.literals[start..end];
            start = end;
            clause
        })
    }
}

struct GuardedOrder {
    to: usize,
    order: i32,
    guards_begin: usize,
    guards_end: usize,
}

struct CycleGraph {
    offsets: Vec<usize>,
    edges: Vec<GuardedOrder>,
    guards: Vec<[usize; 2]>,
    variables: Vec<i32>,
    values: Vec<bool>,
    state: Vec<u8>,
    parent: Vec<(usize, i32)>,
    stack: Vec<(usize, usize)>,
    cuts: CycleCuts,
}

impl CycleGraph {
    fn new(mut rules: Vec<OrderRule>, count: usize, always: i32) -> Self {
        rules.sort_unstable_by_key(|r| (r.from, r.to, r.order));
        let max_var = rules
            .iter()
            .flat_map(|r| r.guards)
            .map(i32::unsigned_abs)
            .max()
            .unwrap_or(0);
        let mut slots = vec![0; max_var as usize + 1];
        let mut variables = Vec::new();
        // Slot 0 is the constant true. Each other variable has two adjacent
        // slots, one for each polarity. Neither slot is true for Don'tCare.
        let mut slot = |lit: i32| {
            if lit == always {
                return 0;
            }
            let var = lit.abs();
            let base = &mut slots[var as usize];
            if *base == 0 {
                *base = 2 * variables.len() + 2;
                variables.push(var);
            }
            *base + usize::from(lit < 0)
        };
        let mut offsets = vec![0; count + 1];
        let mut edges = Vec::new();
        let mut guards = Vec::new();
        for group in rules.chunk_by(|a, b| (a.from, a.to, a.order) == (b.from, b.to, b.order)) {
            let rule = &group[0];
            let guards_begin = guards.len();
            // An empty range represents an unconditional edge. Otherwise
            // any one conjunction in the group suffices to activate it.
            if !group.iter().any(|r| r.guards == [always, always]) {
                for r in group {
                    guards.push([slot(r.guards[0]), slot(r.guards[1])]);
                }
            }
            edges.push(GuardedOrder {
                to: rule.to,
                order: rule.order,
                guards_begin,
                guards_end: guards.len(),
            });
            offsets[rule.from + 1] += 1;
        }
        for v in 0..count {
            offsets[v + 1] += offsets[v];
        }
        let mut values = vec![false; 2 * variables.len() + 2];
        values[0] = true;
        Self {
            offsets,
            edges,
            guards,
            variables,
            values,
            state: vec![0; count],
            parent: vec![(0, 0); count],
            stack: Vec::new(),
            cuts: CycleCuts::default(),
        }
    }

    fn cycle_cuts(&mut self, sat: &Sat) -> &CycleCuts {
        use rustsat::types::TernaryVal;
        let (slots, _) = self.values[2..].as_chunks_mut::<2>();
        for (&var, [positive, negative]) in self.variables.iter().zip(slots) {
            let value = sat.variable_value(var);
            *positive = value == TernaryVal::True;
            *negative = value == TernaryVal::False;
        }
        // Successors are already sorted by (to, order). Skipping inactive
        // edges reproduces the sorted, deduplicated graph for this model.
        self.state.fill(0);
        self.stack.clear();
        self.cuts.literals.clear();
        self.cuts.ends.clear();
        let count = self.state.len();
        let budget = count.saturating_mul(4).max(4096);
        for root in 0..count {
            if self.state[root] != 0 {
                continue;
            }
            self.state[root] = 1;
            self.stack.push((root, self.offsets[root]));
            while let Some((node, i)) = self.stack.last_mut() {
                let v = *node;
                if *i == self.offsets[v + 1] {
                    self.state[v] = 2;
                    self.stack.pop();
                    continue;
                }
                let edge = &self.edges[*i];
                *i += 1;
                if edge.guards_begin != edge.guards_end
                    && !self.guards[edge.guards_begin..edge.guards_end]
                        .iter()
                        .any(|&[a, b]| self.values[a] && self.values[b])
                {
                    continue;
                }
                let w = edge.to;
                match self.state[w] {
                    0 => {
                        self.parent[w] = (v, edge.order);
                        self.state[w] = 1;
                        self.stack.push((w, self.offsets[w]));
                    }
                    1 => {
                        self.cuts.literals.push(-edge.order);
                        let mut ancestor = v;
                        while ancestor != w {
                            let (p, order) = self.parent[ancestor];
                            self.cuts.literals.push(-order);
                            ancestor = p;
                        }
                        self.cuts.ends.push(self.cuts.literals.len());
                        if self.cuts.literals.len() >= budget {
                            return &self.cuts;
                        }
                    }
                    _ => {}
                }
            }
        }
        &self.cuts
    }
}

pub fn solve(
    grid: &Grid,
    proofs: &Proofs,
    starts: &[bool],
    ends: &[bool],
    backend: Backend,
) -> Result<(Option<Vec<usize>>, FullStats), String> {
    let mut stats = FullStats::default();
    let mut trace = FullTrace::new();
    trace.phase("propagate", &stats);
    let starts: Vec<_> = starts
        .iter()
        .zip(&proofs.starts)
        .map(|(a, b)| *a && *b)
        .collect();
    let ends: Vec<_> = ends
        .iter()
        .zip(&proofs.ends)
        .map(|(a, b)| *a && *b)
        .collect();
    let Some(links) = propagate(grid, proofs, &starts, &ends) else {
        trace.phase("unsat", &stats);
        return Ok((None, stats));
    };
    stats.forced = links.iter().filter(|link| link.next.is_some()).count();
    trace.phase("contract", &stats);
    let Some(chains) = Chains::new(&links) else {
        trace.phase("unsat", &stats);
        return Ok((None, stats));
    };
    stats.chains = chains.endpoints.len();
    trace.phase("encode", &stats);
    let mut sat = Sat::new(backend);
    let always = sat.var();
    sat.add(&[always]);
    let mut edge = vec![[-always; 4]; grid.cells.len()];
    let mut start = vec![-always; grid.cells.len()];
    let mut end = start.clone();
    let mut incoming = vec![Vec::new(); stats.chains];
    let mut outgoing = incoming.clone();
    let mut all_starts = Vec::new();
    let mut all_ends = Vec::new();
    let mut orders = Orders {
        chains: &chains,
        always,
        pairs: HashMap::new(),
        rules: Vec::new(),
    };
    for (a, ns) in grid.neighbors.iter().enumerate() {
        for (dir, neighbor) in ns.iter().enumerate() {
            let Some(b) = *neighbor else { continue };
            if links[a].next == Some(b) {
                edge[a][dir] = always;
            } else if links[a].next.is_none()
                && links[b].prev.is_none()
                && chains.id[a] != chains.id[b]
            {
                let lit = sat.var();
                edge[a][dir] = lit;
                outgoing[chains.id[a]].push(lit);
                incoming[chains.id[b]].push(lit);
                orders.imply(&mut sat, a, b, [lit, always]);
            }
        }
    }
    for (i, &(head, tail)) in chains.endpoints.iter().enumerate() {
        if starts[head] {
            start[head] = sat.var();
            all_starts.push(start[head]);
            incoming[i].push(start[head]);
        }
        if ends[tail] {
            end[tail] = sat.var();
            all_ends.push(end[tail]);
            outgoing[i].push(end[tail]);
        }
        exactly_one(&mut sat, &incoming[i]);
        exactly_one(&mut sat, &outgoing[i]);
    }
    exactly_one(&mut sat, &all_starts);
    exactly_one(&mut sat, &all_ends);

    for window in &proofs.windows {
        let mut options: Vec<_> = window
            .cells
            .iter()
            .flat_map(|&v| [start[v], end[v]])
            .filter(|&lit| lit != -always)
            .collect();
        if window.requires_endpoint {
            sat.add(&options);
        } else if !window.forced.is_empty() && !options.is_empty() {
            // Each edge proof is conditional on this entire window containing
            // neither endpoint. One shared guard keeps the clauses small.
            let has_endpoint = sat.var();
            options.push(-has_endpoint);
            sat.add(&options);
            for &(a, b) in &window.forced {
                let dir = grid.neighbors[a]
                    .iter()
                    .position(|&v| v == Some(b))
                    .ok_or("window proof contains nonadjacent cells")?;
                sat.add(&[has_endpoint, edge[a][dir]]);
            }
        }
    }
    for (a, ns) in grid.neighbors.iter().enumerate() {
        for (dir, neighbor) in ns.iter().enumerate() {
            let Some(b) = *neighbor else { continue };
            if let Some(c) = grid.neighbors[b][dir] {
                // Entering B from A but not continuing to C requires C < B.
                // This also holds at the final cell, when every floor is clean.
                orders.imply(&mut sat, c, b, [edge[a][dir], -edge[b][dir]]);
            }
        }
    }

    trace.phase("face_cuts", &stats);
    orders.face_cuts(&mut sat, grid);
    let mut rules = orders.rules;
    drop(orders.pairs);
    let mut cycles = None;
    loop {
        trace.iteration += 1;
        trace.phase("sat", &stats);
        let start_sat = Instant::now();
        let satisfiable = sat.solve(&[])?;
        if trace.iteration == 1 {
            trace.first_sat = start_sat.elapsed();
        } else {
            trace.later_sat += start_sat.elapsed();
        }
        if !satisfiable {
            trace.phase("unsat", &stats);
            return Ok((None, stats));
        }
        let cycles = cycles.get_or_insert_with(|| {
            trace.phase("order_graph", &stats);
            CycleGraph::new(std::mem::take(&mut rules), stats.chains, always)
        });
        trace.phase("extract", &stats);
        let start_extract = Instant::now();
        let cuts = cycles.cycle_cuts(&sat);
        trace.extract += start_extract.elapsed();
        if cuts.ends.is_empty() {
            trace.phase("decode", &stats);
            let mut v = start
                .iter()
                .position(|&lit| sat.value(lit))
                .ok_or("SAT model lacks a start")?;
            let mut path = vec![v];
            while let Some(dir) = edge[v].iter().position(|&lit| sat.value(lit)) {
                v = grid.neighbors[v][dir].ok_or("SAT model moves outside the floor")?;
                path.push(v);
                if path.len() > grid.cells.len() {
                    return Err("cycle in decoded SAT path".into());
                }
            }
            if path.len() != grid.cells.len() {
                return Err("incomplete decoded SAT path".into());
            }
            trace.phase("done", &stats);
            return Ok((Some(path), stats));
        }
        trace.phase("add_cuts", &stats);
        let start_add = Instant::now();
        let count = cuts.ends.len();
        for cut in cuts.clauses() {
            sat.add(cut);
        }
        trace.add_cuts += start_add.elapsed();
        stats.cuts += count;
    }
}

#[cfg(test)]
mod cycle_graph_tests {
    use super::*;

    #[test]
    fn grouped_guards_and_clause_boundaries_follow_each_new_model() {
        for backend in [Backend::Minisat, Backend::Batsat, Backend::Cadical] {
            let mut sat = Sat::new(backend);
            let (always, x, y) = (sat.var(), sat.var(), sat.var());
            sat.add(&[always]);
            let rule = |from, to, order, guards| OrderRule {
                from,
                to,
                order,
                guards,
            };
            let mut graph = CycleGraph::new(
                vec![
                    rule(0, 1, 11, [x, always]),
                    rule(0, 1, 11, [always, -y]),
                    rule(1, 2, 12, [always; 2]),
                    rule(2, 0, 13, [always; 2]),
                    rule(0, 3, 14, [-x, -y]),
                    rule(3, 4, 15, [always; 2]),
                    rule(4, 0, 16, [always; 2]),
                ],
                5,
                always,
            );
            let a = [-13, -12, -11];
            let b = [-16, -15, -14];
            for (assumptions, expected) in [
                ([x, -y], vec![a]),
                ([-x, y], vec![]),
                ([-x, -y], vec![a, b]),
                ([x, y], vec![a]),
            ] {
                assert!(sat.solve(&assumptions).unwrap());
                let cuts = graph.cycle_cuts(&sat);
                assert!(cuts.clauses().eq(expected.iter().map(<[_; 3]>::as_slice)));
            }
        }
    }
}

#[cfg(test)]
mod contracted_face_tests {
    use super::*;

    #[test]
    fn blocks_both_orientations_of_a_triangle_after_contraction() {
        // Clockwise the square crosses A -> A -> B -> C -> A.
        // Its intra-chain 0 -> 1 step imposes no extra guard on chain order.
        let grid = Grid::parse("00\n00").unwrap();
        let mut links = vec![Links::default(); 4];
        connect(&mut links, 0, 1).unwrap();
        let chains = Chains::new(&links).unwrap();
        let mut sat = Sat::new(Backend::Minisat);
        let always = sat.var();
        sat.add(&[always]);
        let ab = sat.var();
        let bc = sat.var();
        let ac = sat.var();
        let a = chains.id[0];
        let b = chains.id[3];
        let c = chains.id[2];
        let signed =
            |u: usize, v: usize, lit: i32| ((u.min(v), u.max(v)), if u < v { lit } else { -lit });
        let orders = Orders {
            chains: &chains,
            always,
            pairs: HashMap::from([signed(a, b, ab), signed(b, c, bc), signed(a, c, ac)]),
            rules: Vec::new(),
        };
        orders.face_cuts(&mut sat, &grid);
        assert!(!sat.solve(&[ab, bc, -ac]).unwrap());
        assert!(!sat.solve(&[-ab, -bc, ac]).unwrap());
        assert!(sat.solve(&[ab, bc, ac]).unwrap());
        assert!(sat.solve(&[-ab, -bc, -ac]).unwrap());
    }

    #[test]
    fn a_face_projected_to_one_chain_cannot_emit_an_empty_clause() {
        let grid = Grid::parse("00\n00").unwrap();
        let mut links = vec![Links::default(); 4];
        for (a, b) in [(0, 1), (1, 3), (3, 2)] {
            connect(&mut links, a, b).unwrap();
        }
        let chains = Chains::new(&links).unwrap();
        let mut sat = Sat::new(Backend::Minisat);
        let always = sat.var();
        sat.add(&[always]);
        let orders = Orders {
            chains: &chains,
            always,
            pairs: HashMap::new(),
            rules: Vec::new(),
        };
        orders.face_cuts(&mut sat, &grid);
        assert!(sat.solve(&[]).unwrap());
    }
}
