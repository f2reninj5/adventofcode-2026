use glam::IVec2;
use itertools::Itertools;
use std::collections::{HashMap, VecDeque};

#[derive(Debug, PartialEq, Eq)]
enum DependsOn<'a> {
    IsVecFrom(IVec2, &'a str),
    IsBetween(&'a str, &'a str),
    IsNextSpaced(&'a str, &'a str),
    IsSameAs(&'a str),
}

fn parse_vector(coordinates: &str) -> IVec2 {
    let (x, y) = coordinates.split_once(',').unwrap();
    IVec2::new(x.parse().unwrap(), y.parse().unwrap())
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let mut positions: HashMap<&str, IVec2> = HashMap::new();
    let mut dependencies: VecDeque<(&str, DependsOn)> = VecDeque::new();

    for line in input.trim().lines() {
        if let Some((p, coordinates)) = line.split_once(" is at ") {
            let v = parse_vector(coordinates);
            positions.insert(p, v);
        } else if let Some((p, neighbours)) = line.split_once(" is between ") {
            let (a, b) = neighbours.split_once(" and ").unwrap();
            dependencies.push_back((p, DependsOn::IsBetween(a, b)));
            dependencies.push_back((b, DependsOn::IsNextSpaced(a, p)));
            dependencies.push_back((a, DependsOn::IsNextSpaced(b, p)));
        } else {
            let (p, reference) = line.split_once(" is ").unwrap();
            let (offset, q) = reference.split_once(" from ").unwrap();
            let v = parse_vector(offset);
            dependencies.push_back((p, DependsOn::IsVecFrom(v, q)));
            dependencies.push_back((q, DependsOn::IsVecFrom(-v, p)));
        }
    }

    let mut sames: Vec<(&str, DependsOn)> = Vec::new();

    for [(a, dep_a), (b, dep_b)] in dependencies.iter().array_combinations() {
        if dep_a == dep_b {
            sames.push((a, DependsOn::IsSameAs(b)));
            sames.push((b, DependsOn::IsSameAs(a)));
        }
    }

    dependencies.extend(sames);

    while !positions.contains_key("X")
        && let Some((p, dep)) = dependencies.pop_front()
    {
        println!("{}", dependencies.len());
        match dep {
            DependsOn::IsVecFrom(v, q) => {
                if let Some(v_q) = positions.get(q) {
                    positions.insert(p, v_q + v);
                    continue;
                }
            }
            DependsOn::IsBetween(a, b) => {
                if let Some(v_a) = positions.get(a)
                    && let Some(v_b) = positions.get(b)
                {
                    positions.insert(p, v_a + v_b);
                    continue;
                }
            }
            DependsOn::IsNextSpaced(a, b) => {
                if let Some(v_a) = positions.get(a)
                    && let Some(v_b) = positions.get(b)
                {
                    positions.insert(p, (2 * v_b) + v_a);
                    continue;
                }
            }
            DependsOn::IsSameAs(q) => {
                if let Some(v_q) = positions.get(q) {
                    positions.insert(p, *v_q);
                    continue;
                }
            }
        }

        dependencies.push_back((p, dep));
    }

    let x = positions.get("X").unwrap();

    Ok(format!("{},{}", x.x, x.y))
}
