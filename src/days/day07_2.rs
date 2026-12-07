use glam::IVec2;
use std::collections::{HashMap, HashSet};

enum DependsOn<'a> {
    IsAt(IVec2),
    IsVecFrom(IVec2, &'a str),
    IsBetween(&'a str, &'a str),
    IsNextSpaced(&'a str, &'a str),
}

fn parse_vector(coordinates: &str) -> IVec2 {
    let (x, y) = coordinates.split_once(',').unwrap();
    IVec2::new(x.parse().unwrap(), y.parse().unwrap())
}

fn resolve<'a>(
    p: &'a str,
    dependencies: &HashMap<&str, Vec<DependsOn<'a>>>,
    visited: &mut HashSet<&'a str>,
) -> Option<IVec2> {
    println!("{p}");
    if visited.contains(p) {
        return None;
    }
    visited.insert(p);
    dependencies[p]
        .iter()
        .map(|d| match d {
            DependsOn::IsAt(v) => Some(*v),
            DependsOn::IsVecFrom(v, q) => {
                let res_q = resolve(q, dependencies, visited);
                match res_q {
                    None => None,
                    Some(v_q) => Some(v + v_q),
                }
            }
            DependsOn::IsBetween(a, b) => {
                let res_a = resolve(a, dependencies, visited);
                let res_b = resolve(b, dependencies, visited);
                if let Some(v_a) = res_a
                    && let Some(v_b) = res_b
                {
                    Some((v_a + v_b) / 2)
                } else {
                    None
                }
            }
            DependsOn::IsNextSpaced(a, b) => {
                let res_a = resolve(a, dependencies, visited);
                let res_b = resolve(b, dependencies, visited);
                if let Some(v_a) = res_a
                    && let Some(v_b) = res_b
                {
                    Some((2 * v_b) - v_a)
                } else {
                    None
                }
            }
            _ => None,
        })
        .find(Option::is_some)
        .flatten()
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let mut dependencies: HashMap<&str, Vec<DependsOn>> = HashMap::new();

    for line in input.trim().lines() {
        if let Some((p, coordinates)) = line.split_once(" is at ") {
            let v = parse_vector(coordinates);
            dependencies.entry(p).or_default().push(DependsOn::IsAt(v));
        } else if let Some((p, neighbours)) = line.split_once(" is between ") {
            let (a, b) = neighbours.split_once(" and ").unwrap();
            dependencies
                .entry(p)
                .or_default()
                .push(DependsOn::IsBetween(a, b));
            dependencies
                .entry(a)
                .or_default()
                .push(DependsOn::IsNextSpaced(b, p));
            dependencies
                .entry(b)
                .or_default()
                .push(DependsOn::IsNextSpaced(a, p));
        } else {
            let (p, reference) = line.split_once(" is ").unwrap();
            let (offset, q) = reference.split_once(" from ").unwrap();
            let v = parse_vector(offset);
            dependencies
                .entry(p)
                .or_default()
                .push(DependsOn::IsVecFrom(v, q));
            dependencies
                .entry(q)
                .or_default()
                .push(DependsOn::IsVecFrom(-v, p));
        }
    }

    let mut visited: HashSet<&str> = HashSet::new();
    let x = resolve("X", &dependencies, &mut visited).unwrap();

    Ok(format!("{},{}", x.x, x.y))
}
