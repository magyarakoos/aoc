fn main() {
    let f = include_str!("../../input").as_bytes();
    let mut g = [0u8; 1024];
    let mut n = 0;
    let mut count = [0; 6];
    for (i, c) in f.iter().enumerate() {
        let order = b"roygbv";
        let mut ok = false;
        for (j, cx) in order.iter().enumerate() {
            if cx == c {
                g[i] = j as u8;
                n += 1;
                ok = true;
                count[j] += 1;
            }
        }
        if !ok {
            break;
        }
    }

    let mut pos = 0;
    let mut p1 = 0u32;
    for i in &g[..n] {
        if *i <= pos {
            p1 += 6 - (pos - i) as u32;
        } else {
            p1 += (i - pos) as u32;
        }
        pos = *i;
    }

    pos = 0;
    let mut p2 = 0u32;
    for i in [0, 5, 4, 3, 2, 1] {
        if count[i] == 0 {
            continue;
        }
        if i as u8 <= pos {
            p2 += 6 - (pos - i as u8) as u32;
        } else {
            p2 += (i as u8 - pos) as u32;
        }
        pos = i as u8;
        p2 += 6 * (count[i] - 1);
    }

    println!("{} {}", p1, p2);
}
