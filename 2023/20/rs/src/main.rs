use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug)]
enum Module<'a> {
    FlipFlop(bool),
    Conjunction(HashMap<&'a str, bool>),
    Broadcast,
}

impl<'a> Module<'a> {
    fn from(name: &str) -> Option<(&str, Self)> {
        if name.chars().nth(0)? == '%' {
            Some((&name[1..], Module::FlipFlop(false)))
        } else if name.chars().nth(0)? == '&' {
            Some((&name[1..], Module::Conjunction(HashMap::new())))
        } else if name == "broadcaster" {
            Some((name, Module::Broadcast))
        } else {
            None
        }
    }
}

#[derive(Debug)]
struct ModuleConfig<'a> {
    modules: HashMap<&'a str, Module<'a>>,
    graph: HashMap<&'a str, Vec<&'a str>>,
    rx_parent: Option<&'a str>,
    rx_grandparent_count: usize,
}

impl<'a> ModuleConfig<'a> {
    fn from(input: &'a str) -> Option<Self> {
        let mut s = Self {
            modules: HashMap::new(),
            graph: HashMap::new(),
            rx_parent: None,
            rx_grandparent_count: 0,
        };
        for line in input.lines().filter(|l| !l.is_empty()) {
            let mut tokens = line
                .split(|c: char| "->, ".contains(c))
                .filter(|t| !t.is_empty());
            let (from, from_mod) = Module::from(tokens.next()?)?;
            s.modules.insert(&from, from_mod);
            for to in tokens {
                if to == "rx" {
                    s.rx_parent = Some(from);
                }
                s.graph.entry(from).or_insert(vec![]).push(to);
            }
        }
        for (from, to_list) in &s.graph {
            for to in to_list {
                if let Some(Module::Conjunction(map)) = s.modules.get_mut(to) {
                    map.insert(from, false);
                }
            }
        }
        Some(s)
    }
    fn press(&mut self) -> Option<(u64, u64, HashSet<&'a str>)> {
        #[derive(Debug)]
        struct Pulse<'a> {
            from: &'a str,
            to: &'a str,
            level: bool,
        }

        let start = "broadcaster";
        let mut q: VecDeque<Pulse> = VecDeque::new();
        q.push_back(Pulse {
            from: start,
            to: start,
            level: false,
        });

        let mut low_count = 0;
        let mut high_count = 0;
        let mut input_things = HashSet::new();
        while let Some(cur) = q.pop_front() {
            {
                let par = self.modules.get_mut(self.rx_parent?)?;
                if let Module::Conjunction(grandpar) = par {
                    self.rx_grandparent_count = grandpar.len();
                    for (input, level) in grandpar {
                        if *level == true {
                            input_things.insert(*input);
                        }
                    }
                } else {
                    // I assume the parent of "rx" is always a conjunction
                    unreachable!();
                }
            }
            if cur.level == true {
                high_count += 1;
            } else {
                low_count += 1;
            }
            let out_level = match self.modules.get_mut(cur.to) {
                Some(Module::FlipFlop(level)) => {
                    if cur.level == false {
                        *level = !*level;
                        Some(*level)
                    } else {
                        None
                    }
                }
                Some(Module::Conjunction(map)) => {
                    if cur.level == true {
                        map.insert(cur.from, true);
                    } else {
                        map.insert(cur.from, false);
                    }
                    let mut all_true = true;
                    for x in map.values() {
                        if !*x {
                            all_true = false;
                        }
                    }
                    Some(!all_true)
                }
                Some(Module::Broadcast) => Some(cur.level),
                None => None,
            };
            if let Some(level) = out_level {
                for to in self.graph.get(cur.to)? {
                    q.push_back(Pulse {
                        from: cur.to,
                        to,
                        level,
                    });
                }
            }
        }
        Some((low_count, high_count, input_things))
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b > 0 { gcd(b, a % b) } else { a }
}

fn lcm(a: u64, b: u64) -> u64 {
    a * b / gcd(a, b)
}

fn main() {
    let input = include_str!("../../input");
    let mut conf = ModuleConfig::from(input).unwrap();
    let mut low_cnt = 0;
    let mut high_cnt = 0;
    let mut rx_grandparents = HashMap::new();
    for i in 1.. {
        let (l, h, input_things) = conf.press().unwrap();
        for thing in input_things {
            if !rx_grandparents.contains_key(thing) {
                rx_grandparents.insert(thing, i);
            }
        }
        if rx_grandparents.len() == conf.rx_grandparent_count {
            let mut part2 = 1;
            for (_, val) in &rx_grandparents {
                part2 = lcm(part2, *val);
            }
            println!("{}", part2);
            return;
        }
        if i <= 1000 {
            low_cnt += l;
            high_cnt += h;
            if i == 1000 {
                println!("{}", low_cnt * high_cnt);
            }
        }
    }
}
