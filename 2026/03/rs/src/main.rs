fn main() {
    let mut a = [false; 141 * 141];
    let n = {
        let mut i = 0;
        let mut j = 0;
        let mut n = 0;
        for c in include_str!("../../input").as_bytes() {
            if *c == b'\n' {
                if i == 0 {
                    n = j;
                }
                i += 1;
                j = 0;
            } else {
                if *c == b'#' {
                    a[i * n + j] = true;
                }
                j += 1;
            }
        }
        n
    };

    let mut p1 = 0;
    let mut p2 = 0;
    for i in 0..n {
        for j in 0..n {
            if !a[i * n + j] {
                continue;
            }
            for k in 1..n - i.max(j) {
                if a[i * n + j + k] && a[(i + k) * n + j] && a[(i + k) * n + j + k] {
                    p1 += 1;
                }
            }
            for k in i..n {
                for l in j..n.min(n - i + j) {
                    if (k == i && l == j) || !a[k * n + l] {
                        continue;
                    }
                    let di = k - i;
                    let dj = l - j;
                    if k + dj < n
                        && j >= di
                        && l >= di
                        && a[(i + dj) * n + j - di]
                        && a[(k + dj) * n + l - di]
                    {
                        p2 += 1;
                    }
                }
            }
        }
    }
    println!("{} {}", p1, p2 - p1);
}
