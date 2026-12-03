// Use the same map isometry for the floor, coordinates, and slide directions.
// Transpose first, then reflect the resulting rows and columns.
pub(super) struct Transform {
    pub name: &'static str,
    transpose: bool,
    flip_rows: bool,
    flip_cols: bool,
}

impl Transform {
    pub(super) fn selected() -> Result<Self, String> {
        match std::env::var("QLCODER_GRID_TRANSFORM") {
            Ok(name) => Self::named(&name),
            Err(std::env::VarError::NotPresent) => Self::named("identity"),
            Err(std::env::VarError::NotUnicode(_)) => Err("invalid QLCODER_GRID_TRANSFORM".into()),
        }
    }

    fn named(name: &str) -> Result<Self, String> {
        let (name, transpose, flip_rows, flip_cols) = match name {
            "identity" => ("identity", false, false, false),
            "flipx" => ("flipx", false, false, true),
            "flipy" => ("flipy", false, true, false),
            "r90" => ("r90", true, false, true),
            "r180" => ("r180", false, true, true),
            "r270" => ("r270", true, true, false),
            "transpose" => ("transpose", true, false, false),
            "antitranspose" => ("antitranspose", true, true, true),
            _ => return Err(format!("unknown grid transform {name}")),
        };
        Ok(Self {
            name,
            transpose,
            flip_rows,
            flip_cols,
        })
    }
    pub(super) fn dimensions(&self, rows: usize, cols: usize) -> (usize, usize) {
        if self.transpose {
            (cols, rows)
        } else {
            (rows, cols)
        }
    }
    fn forward(&self, (r, c): (usize, usize), rows: usize, cols: usize) -> (usize, usize) {
        let (h, w) = self.dimensions(rows, cols);
        let (r, c) = if self.transpose { (c, r) } else { (r, c) };
        (
            if self.flip_rows { h - 1 - r } else { r },
            if self.flip_cols { w - 1 - c } else { c },
        )
    }
    pub(super) fn inverse_point(
        &self,
        (r, c): (usize, usize),
        rows: usize,
        cols: usize,
    ) -> (usize, usize) {
        let (h, w) = self.dimensions(rows, cols);
        let r = if self.flip_rows { h - 1 - r } else { r };
        let c = if self.flip_cols { w - 1 - c } else { c };
        if self.transpose {
            (c, r)
        } else {
            (r, c)
        }
    }
    pub(super) fn apply(&self, source: &[u8], rows: usize, cols: usize) -> Vec<u8> {
        let (_, w) = self.dimensions(rows, cols);
        let mut tiles = vec![b'1'; source.len()];
        for (r, row) in source.chunks_exact(cols).enumerate() {
            for (c, tile) in row.iter().enumerate() {
                let (y, x) = self.forward((r, c), rows, cols);
                tiles[y * w + x] = *tile;
            }
        }
        tiles
    }
    pub(super) fn inverse_moves(&self, moves: &str) -> Result<String, String> {
        const DIRECTIONS: [(i8, i8); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
        let mut inverse = [0; 4];
        for (i, &(mut dr, mut dc)) in DIRECTIONS.iter().enumerate() {
            if self.flip_rows {
                dr = -dr;
            }
            if self.flip_cols {
                dc = -dc;
            }
            if self.transpose {
                std::mem::swap(&mut dr, &mut dc);
            }
            let j = DIRECTIONS
                .iter()
                .position(|&delta| delta == (dr, dc))
                .unwrap();
            inverse[i] = b"urdl"[j];
        }
        let mut result = String::with_capacity(moves.len());
        for letter in moves.bytes() {
            let i = b"urdl"
                .iter()
                .position(|&x| x == letter)
                .ok_or("invalid direction")?;
            result.push(inverse[i] as char);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_isometries_map_non_square_coordinates_and_neighbors_back() {
        let dirs = [(-1isize, 0isize), (0, 1), (1, 0), (0, -1)];
        for name in [
            "identity",
            "flipx",
            "flipy",
            "r90",
            "r180",
            "r270",
            "transpose",
            "antitranspose",
        ] {
            let t = Transform::named(name).unwrap();
            for row in 0..3 {
                for col in 0..5 {
                    let transformed = t.forward((row, col), 3, 5);
                    assert_eq!(t.inverse_point(transformed, 3, 5), (row, col));
                    for (i, &(dr, dc)) in dirs.iter().enumerate() {
                        let Some(nr) = row.checked_add_signed(dr).filter(|&p| p < 3) else {
                            continue;
                        };
                        let Some(nc) = col.checked_add_signed(dc).filter(|&p| p < 5) else {
                            continue;
                        };
                        let (r, c) = t.forward((nr, nc), 3, 5);
                        let delta = (
                            r as isize - transformed.0 as isize,
                            c as isize - transformed.1 as isize,
                        );
                        let j = dirs.iter().position(|&d| delta == d).unwrap();
                        assert_eq!(
                            t.inverse_moves(&"urdl"[j..j + 1]).unwrap(),
                            &"urdl"[i..i + 1]
                        );
                    }
                }
            }
        }
        let cw = Transform::named("r90").unwrap();
        assert_eq!(cw.apply(b"abcdef", 2, 3), b"daebfc");
        assert_eq!(
            Transform::named("flipx").unwrap().apply(b"abcdef", 2, 3),
            b"cbafed"
        );
    }
}
