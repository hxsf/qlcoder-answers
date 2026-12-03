use super::{degree, partitions, Backend, Grid, Local, Proofs, WindowProof};

// Coarse tiles supply only existence and endpoint-domain proofs. The
// fine tiles will prove movements separately, reusing this narrowed domain.
pub(super) fn locate(
    grid: &Grid,
    size: usize,
    backend: Backend,
    workers: usize,
    proofs: &mut Proofs,
) -> Result<(), String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let started = std::time::Instant::now();
    let mut remaining = 2usize;
    let mut tested = 0;
    let mut claimed = vec![false; grid.cells.len()];
    for mut tiling in partitions(grid, size) {
        if remaining == 0 {
            break;
        }
        // Tiles within this tiling are disjoint. Retain only those also
        // disjoint from any region claimed in the previous tiling, since we
        // only need two independent regions to pin down both endpoints.
        tiling.retain(|cells| !cells.iter().any(|&v| claimed[v]));
        if tiling.is_empty() {
            continue;
        }
        let found = AtomicUsize::new(0);
        let search = |tiles: &mut [Vec<usize>]| -> Result<_, String> {
            let mut regions = Vec::new();
            let mut count = 0;
            for tile in tiles {
                if found.load(Ordering::Relaxed) >= remaining {
                    break;
                }
                let mut local = degree::build(grid, tile, backend, None);
                count += 1;
                if !local.sat.solve(&[])? {
                    found.fetch_add(1, Ordering::Relaxed);
                    regions.push(std::mem::take(tile));
                }
            }
            Ok((regions, count))
        };
        let chunk = tiling.len().div_ceil(workers);
        let batches = std::thread::scope(|scope| {
            let tasks: Vec<_> = tiling
                .chunks_mut(chunk)
                .map(|tiles| scope.spawn(move || search(tiles)))
                .collect();
            tasks
                .into_iter()
                .map(|task| task.join().map_err(|_| "endpoint window worker failed")?)
                .collect::<Result<Vec<_>, String>>()
        })?;
        for (regions, count) in batches {
            tested += count;
            for cells in regions {
                remaining = remaining.saturating_sub(1);
                for &v in &cells {
                    claimed[v] = true;
                }
                let mut local = Local::with_endpoints(grid, &cells, proofs, backend);
                for (v, start) in local.filter_endpoints(proofs)? {
                    if start {
                        proofs.starts[v] = false;
                    } else {
                        proofs.ends[v] = false;
                    }
                }
                proofs.windows.push(WindowProof {
                    cells,
                    requires_endpoint: true,
                    forced: Vec::new(),
                });
            }
        }
    }
    if remaining == 0 {
        // Each disjoint region contains at least one of the two endpoints.
        // There cannot be any other endpoints outside their union.
        for (v, &inside) in claimed.iter().enumerate() {
            proofs.starts[v] &= inside;
            proofs.ends[v] &= inside;
        }
    }
    let starts = proofs.starts.iter().filter(|&&p| p).count();
    let ends = proofs.ends.iter().filter(|&&p| p).count();
    let regions = proofs.windows.len();
    let elapsed = started.elapsed().as_secs_f64() * 1000.;
    eprintln!("endpoint_window={size} endpoint_tiles_tested={tested} endpoint_regions={regions} coarse_starts={starts} coarse_ends={ends} endpoint_ms={elapsed:.2}");
    Ok(())
}

#[cfg(test)]
mod endpoint_tests {
    use crate::{
        window::{analyze_windows, WindowOptions},
        Backend, Grid,
    };

    #[test]
    fn disjoint_coarse_regions_preserve_both_orientations_of_a_corridor() {
        let grid = Grid::parse("00000\n11110\n00000\n01111\n00000").unwrap();
        let fine = analyze_windows(
            &grid,
            2,
            Backend::Minisat,
            false,
            3,
            WindowOptions {
                extra: None,
                coarse: Some(3),
                feedback: true,
            },
        )
        .unwrap();
        let first = 0;
        let last = grid.cells.len() - 1;
        for v in [first, last] {
            assert!(fine.starts[v] && fine.ends[v]);
        }
        let coarse: Vec<_> = fine.windows.iter().take(2).collect();
        assert!(coarse
            .iter()
            .all(|w| w.requires_endpoint && w.forced.is_empty()));
        assert!(coarse[0].cells.iter().all(|v| !coarse[1].cells.contains(v)));
        assert!(coarse.iter().any(|w| w.cells.contains(&first)));
        assert!(coarse.iter().any(|w| w.cells.contains(&last)));
        for v in 0..grid.cells.len() {
            if !coarse.iter().any(|w| w.cells.contains(&v)) {
                assert!(!fine.starts[v] && !fine.ends[v]);
            }
        }
    }
}
