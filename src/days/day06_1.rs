use std::collections::{HashMap, HashSet, VecDeque};

pub fn solve(input: &str) -> anyhow::Result<String> {
    let lines = input.trim().lines().map(|l| {
        let l = l.split_once('-').unwrap();
        (
            l.0.parse::<u32>().unwrap(),
            l.1.split(',').map(|s| s.parse::<u32>().unwrap()),
        )
    });

    let mut g: HashMap<u32, Vec<u32>> = HashMap::new();

    for (u, vs) in lines {
        for v in vs {
            g.entry(u).or_default().push(v);
            g.entry(v).or_default().push(u);
        }
    }

    let start = *g.iter().min_by_key(|(_, v)| v.len()).unwrap().0;
    let mut visited: HashSet<u32> = HashSet::new();
    let mut queue: VecDeque<u32> = VecDeque::from([start]);
    let mut queue_history: Vec<u32> = Vec::from([start]);

    while let Some(u) = queue.pop_front() {
        let next = g[&u]
            .iter()
            .filter(|v| !visited.contains(v))
            .min_by_key(|v| g[v].iter().filter(|w| !visited.contains(w)).count());

        match next {
            None => {
                return Ok(u.to_string());
            }
            Some(next) => {
                queue.push_back(*next);
                queue_history.push(*next);
                visited.insert(u);
            }
        }
    }

    panic!("No solution found");
}
