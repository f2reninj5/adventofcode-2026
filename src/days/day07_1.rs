use glam::IVec2;
use std::collections::HashMap;

enum DependsOn<'a> {
    IsAt(IVec2),
    IsVecFrom(IVec2, &'a str),
    IsBetween(&'a str, &'a str),
}

fn parse_vector(coordinates: &str) -> IVec2 {
    let (x, y) = coordinates.split_once(',').unwrap();
    IVec2::new(x.parse().unwrap(), y.parse().unwrap())
}

fn resolve(p: &str, dependencies: &HashMap<&str, DependsOn>) -> IVec2 {
    if let DependsOn::IsAt(v) = dependencies[p] {
        v
    } else if let DependsOn::IsVecFrom(v, q) = dependencies[p] {
        v + resolve(q, dependencies)
    } else if let DependsOn::IsBetween(a, b) = dependencies[p] {
        (resolve(a, dependencies) + resolve(b, dependencies)) / 2
    } else {
        unreachable!("Cannot resolve dependency")
    }
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let dependencies: HashMap<&str, DependsOn> = input
        .trim()
        .lines()
        .map(|line| {
            if let Some((p, coordinates)) = line.split_once(" is at ") {
                let v = parse_vector(coordinates);
                (p, DependsOn::IsAt(v))
            } else if let Some((p, neighbours)) = line.split_once(" is between ") {
                let (a, b) = neighbours.split_once(" and ").unwrap();
                (p, DependsOn::IsBetween(a, b))
            } else {
                let (p, reference) = line.split_once(" is ").unwrap();
                let (offset, q) = reference.split_once(" from ").unwrap();
                let v = parse_vector(offset);
                (p, DependsOn::IsVecFrom(v, q))
            }
        })
        .collect();

    let shovel = resolve("SHOVEL", &dependencies);

    Ok(format!("{},{}", shovel.x, shovel.y))
}
