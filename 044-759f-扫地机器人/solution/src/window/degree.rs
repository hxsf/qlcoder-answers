use super::{chordal_orders, Backend, FixedMoves, Grid, Incident, Layout, Local, Sat};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default, PartialEq)]
enum State {
    #[default]
    Free,
    Required,
    Excluded,
}

struct Edge {
    a: usize,
    b: usize,
    dir: usize,
    state: State,
}

struct Tile {
    vertices: Vec<usize>,
    interior: Vec<bool>,
    edges: Vec<Edge>,
    neighbors: Vec<Vec<(usize, usize)>>,
}

impl Tile {
    fn new(grid: &Grid, cells: &[usize]) -> Self {
        let Layout {
            vertices,
            edges: pairs,
        } = Layout::new(grid, cells);
        let interior = vertices
            .iter()
            .map(|v| cells.binary_search(v).is_ok())
            .collect();
        let mut edges = Vec::with_capacity(pairs.len());
        let mut neighbors = vec![Vec::new(); vertices.len()];
        for (a, b, dir) in pairs {
            let i = edges.len();
            neighbors[a].push((b, i));
            neighbors[b].push((a, i));
            edges.push(Edge {
                a,
                b,
                dir,
                state: State::Free,
            });
        }
        Self {
            vertices,
            interior,
            edges,
            neighbors,
        }
    }

    // Interior floor has two traversed edges; boundary neighbors can use
    // additional edges outside the tile, so only the upper bound applies.
    fn propagate(&mut self) -> bool {
        let mut queue: Vec<_> = (0..self.vertices.len()).collect();
        while let Some(v) = queue.pop() {
            let ns = &self.neighbors[v];
            let known = ns
                .iter()
                .filter(|&&(_, i)| self.edges[i].state == State::Required)
                .count();
            let possible = ns
                .iter()
                .filter(|&&(_, i)| self.edges[i].state != State::Excluded)
                .count();
            if known > 2 || (self.interior[v] && possible < 2) {
                return false;
            }
            let choose = if known == 2 {
                State::Excluded
            } else if self.interior[v] && possible == 2 {
                State::Required
            } else {
                continue;
            };
            for &(other, i) in ns {
                if self.edges[i].state == State::Free {
                    self.edges[i].state = choose;
                    queue.push(other);
                }
            }
        }
        true
    }
}

struct Chains {
    id: Vec<usize>,
    pos: Vec<usize>,
    endpoints: Vec<(usize, usize)>,
}

impl Chains {
    fn new(tile: &Tile) -> Option<Self> {
        let n = tile.vertices.len();
        let mut id = vec![usize::MAX; n];
        let mut pos = vec![0; n];
        let mut endpoints = Vec::new();
        for start in 0..n {
            if id[start] != usize::MAX
                || tile.neighbors[start]
                    .iter()
                    .filter(|&&(_, i)| tile.edges[i].state == State::Required)
                    .count()
                    == 2
            {
                continue;
            }
            let chain = endpoints.len();
            let mut v = start;
            loop {
                id[v] = chain;
                let next = tile.neighbors[v]
                    .iter()
                    .find(|&&(u, i)| tile.edges[i].state == State::Required && id[u] == usize::MAX);
                let Some(&(next, _)) = next else { break };
                pos[next] = pos[v] + 1;
                v = next;
            }
            endpoints.push((start, v));
        }
        // Unvisited vertices constitute a forced closed loop.
        if id.contains(&usize::MAX) {
            return None;
        }
        Some(Self { id, pos, endpoints })
    }
}

pub(super) fn build(
    grid: &Grid,
    cells: &[usize],
    backend: Backend,
    fixed: Option<&FixedMoves>,
) -> Local {
    let mut tile = Tile::new(grid, cells);
    if let Some(facts) = fixed {
        for edge in &mut tile.edges {
            let (u, v) = (tile.vertices[edge.a], tile.vertices[edge.b]);
            if facts.requires(u, v) || facts.requires(v, u) {
                edge.state = State::Required;
            } else if !facts.allows(u, v) && !facts.allows(v, u) {
                edge.state = State::Excluded;
            }
        }
    }
    let mut sat = Sat::new(backend);
    let always = sat.var();
    sat.add(&[always]);
    let chains = if tile.propagate() {
        Chains::new(&tile)
    } else {
        None
    };
    let Some(chains) = chains else {
        sat.add(&[]);
        return Local {
            sat,
            arcs: Vec::new(),
            endpoints: Vec::new(),
        };
    };
    // Every forced undirected corridor is visited contiguously. Its
    // orientation determines all pairwise orders inside the corridor.
    // Orders between two corridors use one variable shared by every contact.
    let orientations: Vec<_> = chains
        .endpoints
        .iter()
        .map(|&(a, b)| if a != b { sat.var() } else { always })
        .collect();
    let mut pairs = BTreeMap::new();
    let mut adjacent = vec![Vec::new(); chains.endpoints.len()];
    for e in &tile.edges {
        let (a, b) = (chains.id[e.a], chains.id[e.b]);
        if a != b {
            pairs
                .entry((a.min(b), a.max(b)))
                .or_insert_with(|| sat.var());
        }
    }
    for (&(a, b), &lit) in &pairs {
        adjacent[a].push((b, lit));
        adjacent[b].push((a, -lit));
    }
    chordal_orders(&mut sat, adjacent);
    let mut arcs = Vec::new();
    let mut incident = vec![[Incident::default(); 4]; tile.vertices.len()];
    for e in &tile.edges {
        let (u, v, dir) = (e.a, e.b, e.dir);
        let (a, b) = (chains.id[u], chains.id[v]);
        let before = if a == b {
            if chains.pos[u] < chains.pos[v] {
                orientations[a]
            } else {
                -orientations[a]
            }
        } else if a < b {
            pairs[&(a, b)]
        } else {
            -pairs[&(b, a)]
        };
        let (forward, backward) = if e.state == State::Required {
            (before, -before)
        } else if e.state == State::Excluded || a == b {
            (-always, -always)
        } else {
            let forward = sat.var();
            let backward = sat.var();
            sat.add(&[-forward, before]);
            sat.add(&[-backward, -before]);
            (forward, backward)
        };
        if let Some(facts) = fixed {
            for (a, b, lit) in [
                (tile.vertices[u], tile.vertices[v], forward),
                (tile.vertices[v], tile.vertices[u], backward),
            ] {
                if facts.requires(a, b) {
                    sat.add(&[lit]);
                }
                if !facts.allows(a, b) && lit != -always {
                    sat.add(&[-lit]);
                }
            }
        }
        incident[u][dir] = Incident {
            before,
            incoming: backward,
            outgoing: forward,
        };
        incident[v][(dir + 2) % 4] = Incident {
            before: -before,
            incoming: forward,
            outgoing: backward,
        };
        if forward != -always {
            arcs.push(((tile.vertices[u], tile.vertices[v]), forward));
        }
        if backward != -always {
            arcs.push(((tile.vertices[v], tile.vertices[u]), backward));
        }
    }
    arcs.sort_unstable_by_key(|&(edge, _)| edge);
    for (v, steps) in incident.iter().enumerate() {
        let directions = steps.iter().filter(|s| s.before != 0);
        let incoming: Vec<_> = directions
            .clone()
            .map(|s| s.incoming)
            .filter(|&lit| lit != -always)
            .collect();
        let outgoing: Vec<_> = directions
            .map(|s| s.outgoing)
            .filter(|&lit| lit != -always)
            .collect();
        let count = tile.neighbors[v]
            .iter()
            .filter(|&&(_, i)| tile.edges[i].state == State::Required)
            .count();
        // For an internal position in a forced corridor the two opposing
        // directions already give exactly one incoming and outgoing move.
        if count < 2 {
            sat.at_most_one(&incoming);
            sat.at_most_one(&outgoing);
            if tile.interior[v] {
                sat.add(&incoming);
                sat.add(&outgoing);
            }
        }
        if tile.interior[v] {
            for (dir, edge) in steps.iter().enumerate() {
                let opposite = steps[(dir + 2) % 4];
                if edge.before != 0 && opposite.before != 0 && edge.incoming != -always {
                    sat.add(&[-edge.incoming, opposite.outgoing, -opposite.before]);
                }
            }
        }
    }
    Local {
        sat,
        arcs,
        endpoints: Vec::new(),
    }
}
