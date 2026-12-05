enum Button {
    Number(u32),
    Mul(u32),
    Div(u32),
    Replace((u32, u32)),
    Oct,
    Bksp,
}

impl Button {
    fn from(s: &str) -> Option<Self> {
        if let Ok(x) = s.parse() {
            Some(Self::Number(x))
        } else if &s[0..1] == "*" {
            Some(Self::Mul(s[1..].parse().ok()?))
        } else if &s[0..1] == "/" {
            Some(Self::Div(s[1..].parse().ok()?))
        } else if &s[1..=2] == "->" {
            Some(Self::Replace((
                s[0..1].parse().ok()?,
                s[3..4].parse().ok()?,
            )))
        } else if s == "oct" {
            Some(Self::Oct)
        } else if s == "bksp" {
            Some(Self::Bksp)
        } else {
            None
        }
    }
    fn press(&self, mut m: u32) -> u32 {
        match self {
            Button::Number(x) => {
                m *= 10;
                m += x;
            }
            Button::Mul(x) => {
                m *= x;
            }
            Button::Div(x) => {
                m /= x;
            }
            Button::Replace((x, y)) => {
                m = m
                    .to_string()
                    .chars()
                    .map(|c| {
                        let d = c.to_digit(10).unwrap();
                        char::from_digit(if d == *x { *y } else { d }, 10).unwrap()
                    })
                    .collect::<String>()
                    .parse()
                    .unwrap();
            }
            Button::Oct => {
                m = format!("{:o}", m).parse().unwrap();
            }
            Button::Bksp => {
                m /= 10;
            }
        }
        m
    }
}
fn main() {
    let buttons: Vec<_> = include_str!("../../input")
        .split(|c| "[] \n".contains(c))
        .filter(|l| !l.is_empty())
        .map(|l| Button::from(l).unwrap())
        .collect();

    let mut nums = std::collections::HashSet::from([0]);
    for i in 0.. {
        let mut todo = vec![];
        for x in &nums {
            for b in &buttons {
                let y = b.press(*x);
                if y < 10000 {
                    todo.push(y);
                }
            }
        }
        let mut changed = false;
        for x in todo {
            if !nums.contains(&x) {
                changed = true;
                nums.insert(x);
            }
        }
        if !changed {
            break;
        }
        if i == 2 {
            println!("{:?}", nums.iter().sum::<u32>());
        }
    }
    println!("{:?}", nums.iter().sum::<u32>());
}
