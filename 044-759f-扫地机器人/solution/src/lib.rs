mod full;
mod grid;
#[cfg(test)]
mod regression;
mod sat;
mod symmetry;
mod window;

pub use grid::Grid;
use sat::{Backend, Sat};
use std::{fs, process::ExitCode, time::Instant};

fn quadrants(grid: &Grid) -> Vec<Vec<bool>> {
    // The halves share their central rows/columns, including on even boards.
    let mut masks = Vec::new();
    for bottom in [false, true] {
        for right in [false, true] {
            masks.push(
                grid.cells
                    .iter()
                    .map(|&(r, c)| {
                        let row = if bottom {
                            r >= (grid.rows - 1) / 2
                        } else {
                            r <= grid.rows / 2
                        };
                        let col = if right {
                            c >= (grid.cols - 1) / 2
                        } else {
                            c <= grid.cols / 2
                        };
                        row && col
                    })
                    .collect(),
            );
        }
    }
    masks
}

fn run_one(
    file: &str,
    backend: Backend,
    full_backend: Backend,
    size: usize,
    workers: usize,
    extra: bool,
    verbose: bool,
) -> Result<(), String> {
    let input = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let transform = symmetry::Transform::selected()?;
    eprintln!("grid_transform={}", transform.name);
    let (rows, cols, tiles) = Grid::parse_tiles(&input)?;
    let (grid, original_tiles) = if transform.name == "identity" {
        let grid = Grid::from_tiles(rows, cols, tiles.as_bytes())?;
        drop(tiles);
        (grid, None)
    } else {
        let (h, w) = transform.dimensions(rows, cols);
        let grid = Grid::from_tiles(h, w, &transform.apply(tiles.as_bytes(), rows, cols))?;
        (grid, Some(tiles))
    };
    eprintln!("full_backend={full_backend:?}");
    let started = Instant::now();
    let proofs = window::analyze(&grid, size, backend, verbose, workers)?;
    let local_time = started.elapsed();
    let count = |mask: &[bool]| mask.iter().filter(|&&yes| yes).count();
    let required = proofs
        .windows
        .iter()
        .filter(|window| window.requires_endpoint)
        .count();
    let conditional_moves: usize = proofs
        .windows
        .iter()
        .map(|window| window.forced.len())
        .sum();
    eprintln!(
        "{file} {backend:?} floor={} windows={} required={required} conditional_moves={conditional_moves} \
         start_candidates={} end_candidates={} preprocessing_ms={:.2}",
        grid.cells.len(), proofs.windows.len(), count(&proofs.starts), count(&proofs.ends),
        local_time.as_secs_f64() * 1000.0
    );
    if verbose {
        let coord = |v: usize| {
            let (r, c) = transform.inverse_point(grid.cells[v], rows, cols);
            format!("({},{})", r + 1, c + 1)
        };
        if let Some(moves) = full::forced_moves(&grid, &proofs) {
            eprintln!(
                "forced_moves {}",
                moves
                    .iter()
                    .map(|&(a, b)| format!("{}->{}", coord(a), coord(b)))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
        for (label, mask) in [
            ("excluded_starts", &proofs.starts),
            ("excluded_ends", &proofs.ends),
        ] {
            eprintln!(
                "{label} {}",
                mask.iter()
                    .enumerate()
                    .filter(|(_, x)| !**x)
                    .map(|(v, _)| coord(v))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
        for (i, w) in proofs.windows.iter().enumerate() {
            eprintln!(
                "window={i} cells={} requires_endpoint={} forced_if_no_endpoint={}",
                w.cells
                    .iter()
                    .map(|&v| coord(v))
                    .collect::<Vec<_>>()
                    .join(" "),
                w.requires_endpoint,
                w.forced
                    .iter()
                    .map(|&(a, b)| format!("{}->{}", coord(a), coord(b)))
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
    let solve_start = Instant::now();
    let (order, stats) = std::thread::scope(|scope| {
        let mut workers = Vec::new();
        if extra {
            for (i, mask) in quadrants(&grid).into_iter().enumerate() {
                let (r, c) = transform.inverse_point((i / 2, i % 2), 2, 2);
                let quadrant = 2 * r + c + 1; // Label the mask in original map coordinates.
                let (g, p) = (&grid, &proofs);
                workers.push(scope.spawn(move || {
                    let (path, stats) = full::solve(g, p, &mask, &mask, full_backend)?;
                    eprintln!(
                        "quadrant={} result={} forced={} chains={} cuts={}",
                        quadrant,
                        if path.is_some() { "SAT" } else { "UNSAT" },
                        stats.forced,
                        stats.chains,
                        stats.cuts
                    );
                    Ok::<_, String>(path)
                }));
            }
        }
        let (result, stats) =
            full::solve(&grid, &proofs, &proofs.starts, &proofs.ends, full_backend)?;
        for worker in workers {
            let local = worker.join().map_err(|_| "quadrant worker failed")??;
            if let Some(order) = local {
                verify(&grid, &order)?;
                if result.is_none() {
                    return Err("quadrant SAT disagrees with global UNSAT".to_string());
                }
            }
        }
        Ok((result, stats))
    })?;
    eprintln!(
        "forced={} chains={} cuts={} solve_ms={:.2} total_ms={:.2}",
        stats.forced,
        stats.chains,
        stats.cuts,
        solve_start.elapsed().as_secs_f64() * 1000.,
        started.elapsed().as_secs_f64() * 1000.
    );
    if let Some(order) = order {
        let moves = verify(&grid, &order)?;
        let (r, c) = transform.inverse_point(grid.cells[order[0]], rows, cols);
        if let Some(tiles) = original_tiles {
            let mapped = transform.inverse_moves(&moves)?;
            let answer = format!("x={}&y={}&path={mapped}", r + 1, c + 1);
            drop(proofs);
            drop(grid);
            Grid::from_tiles(rows, cols, tiles.as_bytes())?.verify_answer(&answer)?;
            println!("{answer}");
        } else {
            println!("x={}&y={}&path={moves}", r + 1, c + 1);
        }
    } else {
        println!("UNSAT");
    }
    Ok(())
}

fn verify(grid: &Grid, order: &[usize]) -> Result<String, String> {
    let moves = grid.moves(order)?;
    let replay = grid.replay(grid.cells[order[0]], &moves)?;
    if !replay.into_iter().eq(order.iter().map(|&v| grid.cells[v])) {
        return Err("replay differs from SAT path".into());
    }
    Ok(moves)
}

fn run() -> Result<(), String> {
    const USAGE: &str =
        "usage: [--backend minisat|batsat|cadical] [--full-backend minisat|batsat|cadical] [--window N] [--window-workers N] [--quadrants] [--proofs] MAP ...";
    let mut args = std::env::args().skip(1);
    let mut backend = Backend::Minisat;
    let mut full_backend = None;
    let mut size = 16;
    let mut workers = 1;
    let mut extra = false;
    let mut verbose = false;
    let mut files = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--backend" | "--full-backend" => {
                let selected = match args.next().as_deref() {
                    Some("minisat") => Backend::Minisat,
                    Some("batsat") => Backend::Batsat,
                    Some("cadical") => Backend::Cadical,
                    _ => return Err(USAGE.into()),
                };
                if arg == "--backend" {
                    backend = selected;
                } else {
                    full_backend = Some(selected);
                }
            }
            "--window" | "--window-workers" => {
                let value = args
                    .next()
                    .and_then(|s| s.parse().ok())
                    .filter(|&n| n > 0)
                    .ok_or(USAGE)?;
                if arg == "--window" {
                    size = value;
                } else {
                    workers = value;
                }
            }
            "--quadrants" => extra = true,
            "--proofs" => verbose = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            s if s.starts_with('-') => return Err(format!("unknown option {s}\n{USAGE}")),
            _ => files.push(arg),
        }
    }
    if files.is_empty() {
        return Err(USAGE.into());
    }
    for file in files {
        run_one(
            &file,
            backend,
            full_backend.unwrap_or(backend),
            size,
            workers,
            extra,
            verbose,
        )
        .map_err(|e| format!("{file}: {e}"))?;
    }
    Ok(())
}

pub fn cli() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
