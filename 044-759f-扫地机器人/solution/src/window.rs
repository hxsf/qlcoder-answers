mod coarse;
mod degree;
mod projected;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use crate::{Backend, Grid, Sat};

pub struct WindowProof {
    pub cells: Vec<usize>,
    pub requires_endpoint: bool,
    /// Directed moves shared by every model with both endpoints outside this window.
    pub forced: Vec<(usize, usize)>,
}

pub struct Proofs {
    pub windows: Vec<WindowProof>,
    pub starts: Vec<bool>,
    pub ends: Vec<bool>,
}

impl Proofs {
    fn narrow_endpoints(&mut self, grid: &Grid, leaves: &[[usize; 1]]) {
        let regions: Vec<&[usize]> = leaves
            .iter()
            .map(<[_; 1]>::as_slice)
            .chain(
                self.windows
                    .iter()
                    .filter(|w| w.requires_endpoint)
                    .map(|w| w.cells.as_slice()),
            )
            .collect();
        filter_partners(grid, &regions, &mut self.starts, &self.ends);
        filter_partners(grid, &regions, &mut self.ends, &self.starts);
    }
}

/// Every entry is a predecessor and a successor in the original floor numbering.
/// A movement becomes unconditional only after neither endpoint can be in its tile.
struct FixedMoves(Vec<[usize; 2]>);

impl FixedMoves {
    fn collect(proofs: &Proofs) -> Option<Self> {
        let mut links = Vec::new();
        let mut count = 0;
        for window in &proofs.windows {
            if window.forced.is_empty()
                || window
                    .cells
                    .iter()
                    .any(|&v| proofs.starts[v] || proofs.ends[v])
            {
                continue;
            }
            if links.is_empty() {
                links.resize(proofs.starts.len(), [usize::MAX; 2]);
            }
            for &(u, v) in &window.forced {
                if links[u][1] == usize::MAX {
                    count += 1;
                }
                links[u][1] = v;
                links[v][0] = u;
            }
        }
        eprintln!("tile_seeded={count}");
        (!links.is_empty()).then_some(Self(links))
    }

    fn requires(&self, u: usize, v: usize) -> bool {
        self.0[u][1] == v || self.0[v][0] == u
    }

    fn allows(&self, u: usize, v: usize) -> bool {
        (self.0[u][1] == usize::MAX || self.0[u][1] == v)
            && (self.0[v][0] == usize::MAX || self.0[v][0] == u)
    }
}

// Eliminate the lowest-degree vertex, with the smallest cell ID breaking ties.
// Each sorted adjacency list stores (neighbor, literal meaning this < neighbor).
// A chord in any longer directed cycle creates a shorter cycle, so banning
// both directed triangles at each elimination suffices for a common order.
fn chordal_orders(sat: &mut Sat, mut adjacent: Vec<Vec<(usize, i32)>>) {
    let mut queue: BinaryHeap<_> = adjacent
        .iter()
        .enumerate()
        .map(|(v, ns)| Reverse((ns.len(), v)))
        .collect();
    let mut eliminated = vec![false; adjacent.len()];
    while let Some(Reverse((degree, v))) = queue.pop() {
        if eliminated[v] || adjacent[v].len() != degree {
            continue;
        }
        eliminated[v] = true;
        let rest = std::mem::take(&mut adjacent[v]);
        for (i, &(a, va)) in rest.iter().enumerate() {
            let at = adjacent[a].binary_search_by_key(&v, |&(u, _)| u).unwrap();
            adjacent[a].remove(at);
            for &(b, vb) in &rest[..i] {
                let ab = match adjacent[a].binary_search_by_key(&b, |&(u, _)| u) {
                    Ok(at) => adjacent[a][at].1,
                    Err(at) => {
                        let literal = sat.var();
                        adjacent[a].insert(at, (b, literal));
                        let reverse = adjacent[b].partition_point(|&(u, _)| u < a);
                        adjacent[b].insert(reverse, (a, -literal));
                        literal
                    }
                };
                // Forbid both directed cycles on the triangle a, v, b.
                sat.add(&[va, -vb, ab]);
                sat.add(&[-va, vb, -ab]);
            }
        }
        for &(a, _) in &rest {
            queue.push(Reverse((adjacent[a].len(), a)));
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Incident {
    before: i32,
    incoming: i32,
    outgoing: i32,
}

struct Local {
    sat: Sat,
    arcs: Vec<((usize, usize), i32)>,
    endpoints: Vec<(usize, i32, i32)>,
}

/// Dense, ordered indices for interior cells and their immediately adjacent floor.
struct Layout {
    vertices: Vec<usize>,
    // (lower local index, higher local index, direction from lower to higher).
    edges: Vec<(usize, usize, usize)>,
}

impl Layout {
    fn new(grid: &Grid, cells: &[usize]) -> Self {
        let mut vertices = cells.to_vec();
        let mut pairs = Vec::new();
        for &u in cells {
            for (dir, &neighbor) in grid.neighbors[u].iter().enumerate() {
                if let Some(v) = neighbor {
                    vertices.push(v);
                    let edge = if u < v {
                        (u, v, dir)
                    } else {
                        (v, u, (dir + 2) % 4)
                    };
                    pairs.push(edge);
                }
            }
        }
        vertices.sort_unstable();
        vertices.dedup();
        pairs.sort_unstable();
        pairs.dedup();

        for (u, v, _) in &mut pairs {
            *u = vertices.binary_search(u).unwrap();
            *v = vertices.binary_search(v).unwrap();
        }
        Self {
            vertices,
            edges: pairs,
        }
    }
}

impl Local {
    fn with_endpoints(grid: &Grid, cells: &[usize], global: &Proofs, backend: Backend) -> Self {
        let mut sat = Sat::new(backend);
        let Layout { vertices, edges } = Layout::new(grid, cells);
        // Give the tile and its boundary neighbors dense local indices, ordered
        // by their global IDs to preserve variable allocation and degree ties.
        let mut adjacent = vec![Vec::new(); vertices.len()];
        let mut incident = vec![[Incident::default(); 4]; vertices.len()];
        for (u, v, dir) in &edges {
            let order = sat.var();
            adjacent[*u].push((*v, order));
            adjacent[*v].push((*u, -order));
            incident[*u][*dir].before = order;
            incident[*v][(*dir + 2) % 4].before = -order;
        }
        // Traversing pairs in (lower, higher) order appends each vertex's
        // lower neighbors in order, then its higher neighbors in order.
        chordal_orders(&mut sat, adjacent);
        for (u, v, dir) in edges {
            let reverse = (dir + 2) % 4;
            let forward = sat.var();
            sat.add(&[-forward, incident[u][dir].before]);
            let backward = sat.var();
            sat.add(&[-backward, incident[v][reverse].before]);
            incident[u][dir].outgoing = forward;
            incident[u][dir].incoming = backward;
            incident[v][reverse].incoming = forward;
            incident[v][reverse].outgoing = backward;
        }

        let mut endpoints = Vec::new();
        for (local, &v) in vertices.iter().enumerate() {
            let steps = &incident[local];
            let mut incoming = [0; 5];
            let mut outgoing = [0; 5];
            let mut len = 0;
            for edge in steps.iter().filter(|e| e.before != 0) {
                incoming[len] = edge.incoming;
                outgoing[len] = edge.outgoing;
                len += 1;
            }
            if cells.binary_search(&v).is_ok() {
                let start = sat.var();
                let end = sat.var();
                endpoints.push((v, start, end));
                if !global.starts[v] {
                    sat.add(&[-start]);
                }
                if !global.ends[v] {
                    sat.add(&[-end]);
                }
                if grid.cells.len() > 1 {
                    sat.add(&[-start, -end]);
                }
                incoming[len] = start;
                outgoing[len] = end;
                len += 1;
                sat.add(&incoming[..len]);
                sat.add(&outgoing[..len]);
                for (dir, edge) in steps.iter().enumerate() {
                    if edge.before == 0 {
                        continue;
                    }
                    sat.add(&[-start, edge.before]);
                    sat.add(&[-end, -edge.before]);
                    let opposite = &steps[(dir + 2) % 4];
                    if opposite.before != 0 {
                        // When an incoming path turns, the cell straight ahead
                        // must already have been visited.
                        sat.add(&[-edge.incoming, opposite.outgoing, -opposite.before]);
                    }
                }
            }
            // Paths may enter or leave through edges omitted outside the tile.
            sat.at_most_one(&incoming[..len]);
            sat.at_most_one(&outgoing[..len]);
        }
        sat.at_most_one(&endpoints.iter().map(|e| e.1).collect::<Vec<_>>());
        sat.at_most_one(&endpoints.iter().map(|e| e.2).collect::<Vec<_>>());
        Self {
            sat,
            arcs: Vec::new(),
            endpoints,
        }
    }

    fn prove(
        grid: &Grid,
        global: &Proofs,
        cells: Vec<usize>,
        backend: Backend,
        probe_all_endpoints: bool,
        fixed: Option<&FixedMoves>,
        chains: Option<&projected::Chains>,
    ) -> Result<(WindowProof, Vec<(usize, bool)>), String> {
        // Degree two at every interior cell forces undirected corridors when
        // both endpoints lie outside. Their direction is still a SAT choice.
        let mut local = match (fixed, chains) {
            (Some(facts), Some(chains)) => projected::build(grid, &cells, backend, facts, chains),
            _ => degree::build(grid, &cells, backend, fixed),
        };
        let requires_endpoint = !local.sat.solve(&[])?;
        let mut candidates = Vec::new();
        if !requires_endpoint {
            candidates.extend(
                local
                    .arcs
                    .iter()
                    .copied()
                    .filter(|&(_, lit)| local.sat.value(lit)),
            );
            // One counterexample can refute several candidate moves.
            while !candidates.is_empty() {
                let counterexample = candidates.iter().map(|&(_, lit)| -lit).collect::<Vec<_>>();
                local.sat.add(&counterexample);
                if !local.sat.solve(&[])? {
                    break;
                }
                candidates.retain(|&(_, lit)| local.sat.value(lit));
            }
        }
        drop(local);
        // Endpoint candidates need a fresh model: a path may terminate in
        // a corridor, and counterexamples above assumed both endpoints outside.
        let excluded = if (requires_endpoint || probe_all_endpoints)
            && cells.iter().any(|&v| global.starts[v] || global.ends[v])
        {
            Self::with_endpoints(grid, &cells, global, backend).filter_endpoints(global)?
        } else {
            Vec::new()
        };
        Ok((
            WindowProof {
                cells,
                requires_endpoint,
                forced: candidates.into_iter().map(|e| e.0).collect(),
            },
            excluded,
        ))
    }

    fn filter_endpoints(&mut self, global: &Proofs) -> Result<Vec<(usize, bool)>, String> {
        // Each model witnesses up to one start and one end. At UNSAT the
        // remaining literals cannot occur, even with boundary edges free.
        let mut untested: Vec<_> = self
            .endpoints
            .iter()
            .flat_map(|&(u, s, e)| [(u, true, s), (u, false, e)])
            .filter(|&(u, start, _)| {
                if start {
                    global.starts[u]
                } else {
                    global.ends[u]
                }
            })
            .collect();
        while !untested.is_empty() {
            self.sat
                .add(&untested.iter().map(|&(_, _, lit)| lit).collect::<Vec<_>>());
            if !self.sat.solve(&[])? {
                break;
            }
            untested.retain(|&(_, _, lit)| !self.sat.value(lit));
        }
        Ok(untested
            .into_iter()
            .map(|(cell, start, _)| (cell, start))
            .collect())
    }
}

fn partitions(grid: &Grid, size: usize) -> [Vec<Vec<usize>>; 2] {
    // Keep the first tiling local on small boards as well.
    let size = size.min(grid.rows.max(grid.cols).div_ceil(2)).max(1);
    let mut windows = [Vec::new(), Vec::new()];
    let mut seen = BTreeSet::new();
    for (phase, offset) in [0, size / 2].into_iter().enumerate() {
        let mut tiles: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (u, &(r, c)) in grid.cells.iter().enumerate() {
            tiles
                .entry(((r + offset) / size, (c + offset) / size))
                .or_default()
                .push(u);
        }
        for cells in tiles.into_values() {
            if seen.insert(cells.clone()) {
                windows[phase].push(cells);
            }
        }
    }
    windows
}

// A half-window row shift with no column shift samples different seams from
// both diagonal tilings. Disjoint interiors keep each worker independent.
fn third_tiling(grid: &Grid, requested: usize) -> Vec<Vec<usize>> {
    let width = requested.min(grid.rows.max(grid.cols).div_ceil(2)).max(1);
    let offset = width / 2;
    let columns = grid.cols.div_ceil(width);
    let rows = (grid.rows + offset).div_ceil(width);
    let mut tiles = vec![Vec::new(); rows * columns];
    for (v, &(row, col)) in grid.cells.iter().enumerate() {
        tiles[(row + offset) / width * columns + col / width].push(v);
    }
    tiles.retain(|cells| !cells.is_empty());
    tiles
}

fn color(grid: &Grid, u: usize) -> usize {
    let (r, c) = grid.cells[u];
    (r + c) % 2
}

// For a proposed endpoint v, its partner must lie in every required region
// that misses v, and have the color dictated by the length of the path.
fn filter_partners(grid: &Grid, required: &[&[usize]], own: &mut [bool], other: &[bool]) {
    let mut totals = [0usize; 2];
    for (u, &possible) in other.iter().enumerate() {
        if possible {
            totals[color(grid, u)] += 1;
        }
    }
    for (u, possible) in own.iter_mut().enumerate().filter(|(_, p)| **p) {
        let partner_color = color(grid, u) ^ usize::from(grid.cells.len().is_multiple_of(2));
        let missing: Vec<_> = required
            .iter()
            .copied()
            .filter(|t| t.binary_search(&u).is_err())
            .collect();
        *possible = match missing.iter().min_by_key(|t| t.len()) {
            None => {
                totals[partner_color]
                    > usize::from(
                        other[u] && color(grid, u) == partner_color && grid.cells.len() > 1,
                    )
            }
            Some(smallest) => smallest.iter().any(|&v| {
                other[v]
                    && color(grid, v) == partner_color
                    && missing.iter().all(|t| t.binary_search(&v).is_ok())
            }),
        };
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct WindowOptions {
    pub(crate) coarse: Option<usize>,
    pub(crate) feedback: bool,
    pub(crate) extra: Option<usize>,
}

impl WindowOptions {
    fn from_env() -> Result<Self, String> {
        use std::env::{var, VarError};

        let coarse = match var("QLCODER_ENDPOINT_WINDOW") {
            Err(VarError::NotPresent) => None,
            value => Some(
                value
                    .ok()
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|&v| v > 0)
                    .ok_or("QLCODER_ENDPOINT_WINDOW must be a positive integer")?,
            ),
        };
        let extra = match var("QLCODER_EXTRA_WINDOW") {
            Err(VarError::NotPresent) => None,
            value => {
                let width = value
                    .ok()
                    .and_then(|v| v.parse::<usize>().ok())
                    .ok_or("QLCODER_EXTRA_WINDOW must be a nonnegative integer")?;
                (width > 0).then_some(width)
            }
        };
        let feedback = match var("QLCODER_WINDOW_FEEDBACK").as_deref() {
            Ok("0") => false,
            Ok("1") => true,
            Err(VarError::NotPresent) => coarse.is_some() || extra.is_some(),
            _ => return Err("QLCODER_WINDOW_FEEDBACK must be 0 or 1".into()),
        };
        Ok(Self {
            coarse,
            feedback,
            extra,
        })
    }
}

pub fn analyze(
    grid: &Grid,
    size: usize,
    backend: Backend,
    probe_all_endpoints: bool,
    workers: usize,
) -> Result<Proofs, String> {
    analyze_windows(
        grid,
        size,
        backend,
        probe_all_endpoints,
        workers,
        WindowOptions::from_env()?,
    )
}

pub(crate) fn analyze_windows(
    grid: &Grid,
    size: usize,
    backend: Backend,
    probe_all_endpoints: bool,
    workers: usize,
    options: WindowOptions,
) -> Result<Proofs, String> {
    if size == 0 || workers == 0 {
        return Err("window size and worker count must be positive".into());
    }
    let n = grid.cells.len();
    let black = (0..n).filter(|&v| color(grid, v) == 0).count();
    let count = [black, n - black];
    let possible: Vec<_> = (0..n)
        .map(|u| {
            count[0].abs_diff(count[1]) <= 1 && count[color(grid, u)] >= count[1 - color(grid, u)]
        })
        .collect();
    let mut proofs = Proofs {
        windows: vec![],
        starts: possible.clone(),
        ends: possible,
    };
    let leaves: Vec<_> = grid
        .neighbors
        .iter()
        .enumerate()
        .filter(|(_, ns)| ns.iter().flatten().count() == 1)
        .map(|(v, _)| [v])
        .collect();
    proofs.narrow_endpoints(grid, &leaves);
    let workers = workers.min(std::thread::available_parallelism().map_or(1, usize::from));
    if let Some(width) = options.coarse {
        coarse::locate(grid, width, backend, workers, &mut proofs)?;
    }
    let mut tilings = Vec::from(partitions(grid, size));
    if let Some(width) = options.extra {
        tilings.push(third_tiling(grid, width));
    }
    let rounds = tilings.len();
    let total = tilings.iter().map(Vec::len).sum::<usize>();
    let progress = (total >= 4096).then(|| {
        eprintln!("window_begin total_windows={total} window_workers={workers} floor={n}");
        std::sync::Mutex::new(0usize)
    });
    let mut fixed: Option<FixedMoves> = None;
    for (phase, mut tiling) in tilings.into_iter().enumerate() {
        let mut projection = None;
        if let Some(width) = options.extra.filter(|_| phase == 2) {
            let planned = tiling.len();
            if let Some(facts) = &fixed {
                tiling.retain(|cells| cells.iter().any(|&v| facts.0[v].contains(&usize::MAX)));
                if !tiling.is_empty() {
                    projection = projected::Chains::new(facts);
                }
            }
            let skipped = planned - tiling.len();
            eprintln!(
                "extra_window={width} extra_tiles={} extra_skipped={skipped}",
                tiling.len()
            );
            if let Some(counter) = &progress {
                let mut done = counter.lock().map_err(|_| "window progress lock failed")?;
                *done += skipped;
                if *done == total {
                    eprintln!("windows_done={total} total_windows={total}");
                }
            }
        }
        if tiling.is_empty() {
            continue;
        }
        let analyze_tiles = |tiles: &mut [Vec<usize>]| {
            let mut results = Vec::with_capacity(tiles.len());
            for group in tiles.chunks_mut(128) {
                for tile in group.iter_mut() {
                    let cells = std::mem::take(tile);
                    results.push(Local::prove(
                        grid,
                        &proofs,
                        cells,
                        backend,
                        probe_all_endpoints,
                        fixed.as_ref(),
                        projection.as_ref(),
                    )?);
                }
                // Only completed tiles count. The lock is taken at most once
                // per group, outside the SAT queries, and keeps log lines ordered.
                if let Some(counter) = &progress {
                    let mut done = counter.lock().map_err(|_| "window progress lock failed")?;
                    let previous = *done;
                    *done += group.len();
                    if previous / 1024 < *done / 1024 || *done == total {
                        eprintln!("windows_done={} total_windows={total}", *done);
                    }
                }
            }
            Ok::<_, String>(results)
        };
        // Within one tiling, a local SAT instance consults endpoint masks only
        // for its own interior, and every interior belongs to just one tile.
        // Merge exclusions before starting the overlapping tiling.
        let results = if workers == 1 {
            analyze_tiles(&mut tiling)?
        } else {
            let chunk = tiling.len().div_ceil(workers);
            std::thread::scope(|scope| {
                let tasks: Vec<_> = tiling
                    .chunks_mut(chunk)
                    .map(|tiles| scope.spawn(move || analyze_tiles(tiles)))
                    .collect();
                let mut ordered = Vec::new();
                for task in tasks {
                    ordered.extend(task.join().map_err(|_| "window proof worker failed")??);
                }
                Ok::<_, String>(ordered)
            })?
        };
        for (proof, excluded) in results {
            for (u, start) in excluded {
                if start {
                    proofs.starts[u] = false;
                } else {
                    proofs.ends[u] = false;
                }
            }
            proofs.windows.push(proof);
        }
        if phase + 1 < rounds && options.feedback {
            proofs.narrow_endpoints(grid, &leaves);
            fixed = FixedMoves::collect(&proofs);
        }
    }
    proofs.narrow_endpoints(grid, &leaves);
    Ok(proofs)
}
