fn solve(s: &[u8]) -> usize {
    for chunk in 1..s.len() {
        let mut pattern = vec![b'?'; chunk];
        let mut ok = true;
        'outer: for i in (0..s.len()).step_by(chunk) {
            for j in 0..chunk.min(s.len() - i) {
                if pattern[j] != b'?' && s[i + j] != b'?' && pattern[j] != s[i + j] {
                    ok = false;
                    break 'outer;
                }
                if pattern[j] == b'?' {
                    pattern[j] = s[i + j];
                }
            }
        }
        if ok {
            return chunk;
        }
    }
    s.len()
}

fn main() {
    let mut p1 = 0;
    let mut t = vec![];
    for l in include_str!("../../input")
        .split_ascii_whitespace()
        .map(|l| l.as_bytes())
    {
        p1 += solve(l);
        t.extend_from_slice(l);
    }
    println!("{}\n{}", p1, solve(&t));
}
