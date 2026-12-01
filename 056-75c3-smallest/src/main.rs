use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

/// Sort cyclic rotations by repeatedly doubling their known prefix length.
fn bwt(input: &[u8]) -> Vec<u8> {
    let n = input.len();
    if n == 0 {
        return Vec::new();
    }
    let mut order: Vec<_> = (0..n).collect();
    order.sort_unstable_by_key(|&i| input[i]);
    let mut rank = vec![0; n];
    let mut classes = 1;
    for pair in order.windows(2) {
        classes += usize::from(input[pair[0]] != input[pair[1]]);
        rank[pair[1]] = classes - 1;
    }

    let mut next_order = vec![0; n];
    let mut next_rank = vec![0; n];
    let mut counts = Vec::new();
    let mut span = 1;
    while span < n && classes < n {
        // Shifting the old order back by span already sorts the second halves.
        // Stable counting sort by the first half then orders each pair.
        counts.clear();
        counts.resize(classes, 0usize);
        for &r in &rank {
            counts[r] += 1;
        }
        let mut offset = 0;
        for count in &mut counts {
            let size = *count;
            *count = offset;
            offset += size;
        }
        for &i in &order {
            let start = (i + n - span) % n;
            let slot = &mut counts[rank[start]];
            next_order[*slot] = start;
            *slot += 1;
        }
        let key = |i: usize| (rank[i], rank[(i + span) % n]);
        classes = 1;
        next_rank[next_order[0]] = 0;
        for pair in next_order.windows(2) {
            classes += usize::from(key(pair[0]) != key(pair[1]));
            next_rank[pair[1]] = classes - 1;
        }
        std::mem::swap(&mut order, &mut next_order);
        std::mem::swap(&mut rank, &mut next_rank);
        span *= 2;
    }
    order.into_iter().map(|i| input[(i + n - 1) % n]).collect()
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("question/144982851178300.txt")
    });
    io::stdout().lock().write_all(&bwt(&fs::read(path)?))
}
