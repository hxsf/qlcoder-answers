use std::collections::HashMap;

const STEPS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
const LETTERS: &[u8; 4] = b"urdl";

pub struct Grid {
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<(usize, usize)>,
    pub neighbors: Vec<[Option<usize>; 4]>,
    floor: Vec<bool>,
}

impl Grid {
    /// Accept the site's form data or a rectangular array of 0/1 rows.
    pub fn parse(input: &str) -> Result<Self, String> {
        let (rows, cols, tiles) = Self::parse_tiles(input)?;
        Self::from_tiles(rows, cols, tiles.as_bytes())
    }

    pub(super) fn parse_tiles(input: &str) -> Result<(usize, usize, String), String> {
        let input = input.trim();
        let (rows, cols, tiles) = if input.contains('=') {
            let mut fields = HashMap::new();
            for pair in input.split('&') {
                let (key, value) = pair.split_once('=').ok_or("invalid form field")?;
                if fields.insert(key, value).is_some() {
                    return Err(format!("duplicate field {key}"));
                }
            }
            let dimension = |key| -> Result<usize, String> {
                fields
                    .get(key)
                    .ok_or_else(|| format!("missing {key}"))?
                    .parse()
                    .map_err(|_| format!("invalid dimension {key}"))
            };
            (
                dimension("x")?,
                dimension("y")?,
                fields.get("map").ok_or("missing map")?.to_string(),
            )
        } else {
            let lines: Vec<_> = input.lines().map(str::trim).collect();
            let cols = lines.first().ok_or("empty map")?.len();
            if lines.iter().any(|row| row.len() != cols) {
                return Err("map rows have different widths".into());
            }
            (lines.len(), cols, lines.concat())
        };
        if rows == 0 || cols == 0 || rows.checked_mul(cols) != Some(tiles.len()) {
            return Err("dimensions do not match map".into());
        }
        if !tiles.bytes().all(|byte| matches!(byte, b'0' | b'1')) {
            return Err("map tiles must be 0 (floor) or 1 (wall)".into());
        }
        Ok((rows, cols, tiles))
    }

    pub(super) fn from_tiles(rows: usize, cols: usize, tiles: &[u8]) -> Result<Self, String> {
        let floor: Vec<_> = tiles.iter().map(|&byte| byte == b'0').collect();
        let mut cells = Vec::new();
        let mut ids = vec![None; floor.len()];
        for (i, &open) in floor.iter().enumerate() {
            if open {
                ids[i] = Some(cells.len());
                cells.push((i / cols, i % cols));
            }
        }
        if cells.is_empty() {
            return Err("map contains no floor".into());
        }
        let neighbors = cells
            .iter()
            .map(|&(r, c)| {
                STEPS.map(|(dr, dc)| {
                    let nr = r.checked_add_signed(dr)?;
                    let nc = c.checked_add_signed(dc)?;
                    if nr >= rows || nc >= cols {
                        return None;
                    }
                    ids[nr * cols + nc]
                })
            })
            .collect();
        Ok(Self {
            rows,
            cols,
            cells,
            neighbors,
            floor,
        })
    }

    /// Turn an ordered sequence of adjacent cells into the site's maximal slides.
    pub fn moves(&self, order: &[usize]) -> Result<String, String> {
        let mut moves = String::new();
        let mut last = None;
        for pair in order.windows(2) {
            let direction = self.neighbors[pair[0]]
                .iter()
                .position(|&n| n == Some(pair[1]))
                .ok_or("path contains a non-adjacent step")?;
            if last != Some(direction) {
                moves.push(LETTERS[direction] as char);
                last = Some(direction);
            }
        }
        Ok(moves)
    }

    /// Validate the one-based start and direction string used by the judge.
    pub fn verify_answer(&self, answer: &str) -> Result<(), String> {
        let mut parts = answer.split('&');
        let mut coord = |key| {
            parts
                .next()
                .and_then(|v| v.strip_prefix(key))
                .and_then(|v| v.parse::<usize>().ok())
                .and_then(|v| v.checked_sub(1))
                .ok_or("invalid answer coordinate")
        };
        let start = (coord("x=")?, coord("y=")?);
        let path = parts
            .next()
            .and_then(|v| v.strip_prefix("path="))
            .ok_or("missing path")?;
        if parts.next().is_some() {
            return Err("unexpected answer fields".into());
        }
        self.replay(start, path)?;
        Ok(())
    }

    /// Independently replay the submitted form on the original floor bitmap.
    pub fn replay(
        &self,
        start: (usize, usize),
        moves: &str,
    ) -> Result<Vec<(usize, usize)>, String> {
        let (mut r, mut c) = start;
        let mut available = self.floor.clone();
        if r >= self.rows || c >= self.cols || !available[r * self.cols + c] {
            return Err("start is outside the floor".into());
        }
        let mut visited = vec![start];
        available[r * self.cols + c] = false;
        for letter in moves.bytes() {
            let direction = LETTERS
                .iter()
                .position(|&x| x == letter)
                .ok_or("invalid direction")?;
            let (dr, dc) = STEPS[direction];
            let old = (r, c);
            while let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
                if nr >= self.rows || nc >= self.cols || !available[nr * self.cols + nc] {
                    break;
                }
                r = nr;
                c = nc;
                available[r * self.cols + c] = false;
                visited.push((r, c));
            }
            if old == (r, c) {
                return Err("slide does not move".into());
            }
        }
        if available.iter().any(|&open| open) {
            return Err(format!(
                "only swept {} of {} cells",
                visited.len(),
                self.cells.len()
            ));
        }
        Ok(visited)
    }
}
