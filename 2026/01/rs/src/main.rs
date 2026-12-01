fn main() {
    let mut cnt = std::collections::HashMap::new();
    for x in std::fs::read_to_string("../input")
        .unwrap()
        .split('\n')
        .filter_map(|l| l.parse::<i32>().ok())
    {
        *cnt.entry(x).or_insert(0) += 1;
    }
    let mut d: Vec<_> = cnt.iter().map(|p| (*p.1, *p.0)).collect();
    d.sort();
    println!(
        "{}\n{}",
        d[0].1 * d[1].1 * d[2].1,
        d[d.len() - 1].1 * d[d.len() - 2].1 * d[d.len() - 3].1
    );
}
