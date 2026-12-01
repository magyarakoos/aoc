fn main() {
    let mut cnt = [0u16; 1000];
    {
        let mut x = 0u16;
        let mut in_num = false;
        for b in include_str!("../../input").as_bytes() {
            if *b >= b'0' && *b <= b'9' {
                in_num = true;
                x *= 10;
                x += (b - b'0') as u16;
            } else if in_num {
                in_num = false;
                cnt[x as usize] += 1;
                x = 0;
            }
        }
        if in_num {
            cnt[x as usize] += 1;
        }
    }
    let mut max1: (u16, u16) = (0, 0);
    let mut max2: (u16, u16) = (0, 0);
    let mut max3: (u16, u16) = (0, 0);
    let mut min1: (u16, u16) = (0, 1000);
    let mut min2: (u16, u16) = (0, 1000);
    let mut min3: (u16, u16) = (0, 1000);
    for (x, c) in cnt.iter().enumerate() {
        if *c == 0 {
            continue;
        }
        let cur = (x as u16, *c);
        if *c > max1.1 {
            max3 = max2;
            max2 = max1;
            max1 = cur;
        } else if *c > max2.1 {
            max3 = max2;
            max2 = cur;
        } else if *c > max3.1 {
            max3 = cur;
        }
        if *c < min1.1 {
            min3 = min2;
            min2 = min1;
            min1 = cur;
        } else if *c < min2.1 {
            min3 = min2;
            min2 = cur;
        } else if *c < min3.1 {
            min3 = cur;
        }
    }
    println!(
        "{} {}",
        max1.0 as u32 * max2.0 as u32 * max3.0 as u32,
        min1.0 as u32 * min2.0 as u32 * min3.0 as u32,
    )
}
