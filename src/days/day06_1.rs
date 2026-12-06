use std::collections::{HashMap, VecDeque};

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

    let dijkstra = |start: u32| -> HashMap<u32, usize> {
        let mut d: HashMap<u32, usize> = HashMap::from([(start, 0)]);
        let mut queue: VecDeque<u32> = VecDeque::from([start]);

        while let Some(u) = queue.pop_front() {
            for v in &g[&u] {
                if !d.contains_key(v) {
                    d.insert(*v, d[&u] + 1);
                    queue.push_back(*v);
                }
            }
        }

        d
    };

    let corners = g.iter().filter(|(_, v)| v.len() == 2).map(|(u, _)| *u);
    let [d_1, d_2, d_3]: [_; 3] = corners
        .take(3)
        .map(dijkstra)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let middle = *d_1
        .iter()
        .filter(|(v, d)| d_2[*v] == **d)
        .filter(|(v, d)| d_3[*v] == **d)
        .max_by_key(|(_, d)| **d)
        .unwrap()
        .0;

    Ok(middle.to_string())
}
