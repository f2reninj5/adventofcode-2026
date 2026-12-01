use std::collections::HashMap;

pub fn solve(input: &str) -> anyhow::Result<String> {
    let ns: Vec<usize> = input.split('\n').filter_map(|x| x.parse().ok()).collect();
    let mut map: HashMap<usize, usize> = HashMap::new();

    for n in ns {
        *map.entry(n).or_insert(0) += 1;
    }

    let mut sorted_pairs: Vec<_> = map.iter().collect();
    sorted_pairs.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));

    let solution: usize = sorted_pairs.into_iter().rev().take(3).map(|(k, _)| k).product();

    Ok(solution.to_string())
}
