use crate::{full, verify, window, Backend, Grid};

// Enumerate actual maximal slides. There are at most nine floor cells in the
// exhaustive test, so a short visited list is sufficient for backtracking.
fn extend(grid: &Grid, path: &mut Vec<usize>, solutions: &mut Vec<Vec<usize>>) {
    if path.len() == grid.cells.len() {
        solutions.push(path.clone());
        return;
    }
    let start = *path.last().unwrap();
    let initial_len = path.len();
    for dir in 0..4 {
        let mut cell = start;
        while let Some(next) = grid.neighbors[cell][dir] {
            if path.contains(&next) {
                break;
            }
            path.push(next);
            cell = next;
        }
        if cell != start {
            extend(grid, path, solutions);
            path.truncate(initial_len);
        }
    }
}

fn all_routes(grid: &Grid) -> Vec<Vec<usize>> {
    let mut routes = Vec::new();
    for start in 0..grid.cells.len() {
        extend(grid, &mut vec![start], &mut routes);
    }
    routes
}

#[test]
fn all_nonempty_3x3_maps_match_the_slide_oracle() {
    for mask in 1..512 {
        let map = (0..3)
            .map(|row| {
                (0..3)
                    .map(|col| {
                        if mask & (1 << (3 * row + col)) == 0 {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        let grid = Grid::parse(&map).unwrap();
        let routes = all_routes(&grid);
        let unrestricted = vec![true; grid.cells.len()];
        let starts: Vec<_> = (0..grid.cells.len())
            .map(|v| (mask + v * 5) % 3 != 0)
            .collect();
        let ends: Vec<_> = (0..grid.cells.len())
            .map(|v| (mask + v * 7) % 4 != 0)
            .collect();
        for backend in [Backend::Minisat, Backend::Batsat, Backend::Cadical] {
            for (detailed, feedback, extra) in [
                (false, false, None),
                (true, false, None),
                (false, true, None),
                (true, true, None),
                (false, true, Some(3)),
                (true, true, Some(2)),
                (true, false, Some(1)),
            ] {
                let options = window::WindowOptions {
                    extra,
                    coarse: None,
                    feedback,
                };
                let proofs =
                    window::analyze_windows(&grid, 2, backend, detailed, 1, options).unwrap();
                let unconditional = full::forced_moves(&grid, &proofs);
                for route in &routes {
                    let start = route[0];
                    let end = *route.last().unwrap();
                    assert!(proofs.starts[start] && proofs.ends[end], "{map}");
                    for &(a, b) in unconditional.as_ref().expect("a legal path exists") {
                        assert!(route.windows(2).any(|step| step == [a, b]), "{map}");
                    }
                    for w in &proofs.windows {
                        if w.cells.contains(&start) || w.cells.contains(&end) {
                            continue;
                        }
                        assert!(!w.requires_endpoint, "{map}");
                        for &(a, b) in &w.forced {
                            assert!(route.windows(2).any(|step| step == [a, b]), "{map}");
                        }
                    }
                }
                for (s, e) in [(&unrestricted, &unrestricted), (&starts, &ends)] {
                    let expected = routes.iter().any(|p| s[p[0]] && e[*p.last().unwrap()]);
                    let (actual, _) = full::solve(&grid, &proofs, s, e, backend).unwrap();
                    assert_eq!(actual.is_some(), expected, "{backend:?}\n{map}");
                    if let Some(route) = actual {
                        assert!(s[route[0]] && e[*route.last().unwrap()], "{map}");
                        assert!(routes.contains(&route), "{map}");
                        verify(&grid, &route).unwrap();
                    }
                }
            }
        }
    }
}

#[test]
fn conditional_move_depends_on_both_endpoints_being_outside() {
    // Floor indices:    0 1 2 3
    //                   4 # 5 6
    //                   7 8 9 #
    // Without endpoints in the top-right 2x2 window, 1 -> 2 is forced.
    // With the endpoint at 6, paths from 1 to 6 must instead begin 1 -> 0.
    let grid = Grid::parse("0000\n0100\n0001").unwrap();
    for (backend, detailed) in [
        (Backend::Minisat, false),
        (Backend::Minisat, true),
        (Backend::Batsat, false),
        (Backend::Batsat, true),
        (Backend::Cadical, false),
        (Backend::Cadical, true),
    ] {
        let proofs = window::analyze(&grid, 2, backend, detailed, 1).unwrap();
        let w = proofs
            .windows
            .iter()
            .find(|w| w.cells == [2, 3, 5, 6])
            .unwrap();
        assert!(!w.requires_endpoint && w.forced.contains(&(1, 2)));
        for (start, end, uses_move) in [(0, 4, true), (1, 6, false)] {
            let mut starts = vec![false; grid.cells.len()];
            let mut ends = starts.clone();
            starts[start] = true;
            ends[end] = true;
            let (result, _) = full::solve(&grid, &proofs, &starts, &ends, backend).unwrap();
            let path = result.expect("the endpoint pair admits a legal route");
            assert_eq!((path[0], *path.last().unwrap()), (start, end));
            assert_eq!(path.windows(2).any(|step| step == [1, 2]), uses_move);
            verify(&grid, &path).unwrap();
        }
    }
}

#[test]
fn parallel_window_proofs_preserve_serial_order_and_endpoint_filters() {
    let grid = Grid::parse(include_str!("../../question/level-50.txt")).unwrap();
    for detailed in [false, true] {
        let serial = window::analyze(&grid, 8, Backend::Minisat, detailed, 1).unwrap();
        let parallel = window::analyze(&grid, 8, Backend::Minisat, detailed, 4).unwrap();
        assert_eq!(serial.starts, parallel.starts);
        assert_eq!(serial.ends, parallel.ends);
        assert_eq!(serial.windows.len(), parallel.windows.len());
        assert!(serial.windows.iter().any(|w| !w.forced.is_empty()));
        for (first, second) in serial.windows.iter().zip(&parallel.windows) {
            assert_eq!(first.cells, second.cells);
            assert_eq!(first.requires_endpoint, second.requires_endpoint);
            assert_eq!(first.forced, second.forced);
        }
    }
}

#[test]
fn first_tiling_fixes_direction_across_a_second_window_boundary() {
    //               0 1 # #
    //               2 3 4 5
    //               6 # # #
    // The leaves 5 and 6 contain both endpoints. The one-cell shifted
    // window at 0 sees only its two neighbors, so either direction works
    // locally. The first tiling also sees the continuation through 3.
    let grid = Grid::parse("0011\n0000\n0111").unwrap();
    let routes = all_routes(&grid);
    assert!(!routes.is_empty());
    assert!(routes
        .iter()
        .all(|p| p.windows(2).any(|edge| edge == [0, 1])));

    for backend in [Backend::Minisat, Backend::Batsat, Backend::Cadical] {
        for feedback in [false, true] {
            let options = window::WindowOptions {
                extra: None,
                coarse: None,
                feedback,
            };
            let proofs = window::analyze_windows(&grid, 2, backend, false, 2, options).unwrap();
            let tile = proofs.windows.iter().find(|w| w.cells == [0]).unwrap();
            assert!(!tile.requires_endpoint);
            assert_eq!(tile.forced.contains(&(0, 1)), feedback);
            for route in &routes {
                assert!(proofs.starts[route[0]] && proofs.ends[*route.last().unwrap()]);
            }
        }
    }
}
