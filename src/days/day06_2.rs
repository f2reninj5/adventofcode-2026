use nalgebra::{Matrix3, Vector3};
use std::collections::{HashMap, VecDeque};

fn affine_transform(source: [[f64; 2]; 3], target: [[f64; 2]; 3], point: [f64; 2]) -> [f64; 2] {
    let a = Matrix3::from_rows(&[
        Vector3::new(source[0][0], source[0][1], 1.0).transpose(),
        Vector3::new(source[1][0], source[1][1], 1.0).transpose(),
        Vector3::new(source[2][0], source[2][1], 1.0).transpose(),
    ]);

    let bx = Vector3::new(target[0][0], target[1][0], target[2][0]);
    let by = Vector3::new(target[0][1], target[1][1], target[2][1]);

    let x = a.clone().lu().solve(&bx).unwrap();
    let y = a.lu().solve(&by).unwrap();

    [
        x[0] * point[0] + x[1] * point[1] + x[2],
        y[0] * point[0] + y[1] * point[1] + y[2],
    ]
}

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
    let [d1, d2, d3]: [_; 3] = corners
        .take(3)
        .map(dijkstra)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();

    let [[x1, y1], [x2, y2], [x3, y3], [x2026, y2026]]: [[f64; 2]; 4] = [1, 2, 3, 2026].map(|i| {
        [&d1, &d2, &d3]
            .map(|d| d[&i])
            .windows(2)
            .map(|w| w[0] as f64 - w[1] as f64)
            .collect::<Vec<f64>>()
            .try_into()
            .unwrap()
    });

    let result = affine_transform(
        [[x1, y1], [x2, y2], [x3, y3]],
        [[47.0, 30.0], [29.0, 59.0], [56.0, 35.0]],
        [x2026, y2026],
    );

    Ok(format!("{},{}", result[0] as u32, result[1] as u32))
}
