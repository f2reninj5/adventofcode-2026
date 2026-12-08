pub fn solve(input: &str) -> anyhow::Result<String> {
    let mut lines = input.trim().lines();
    let mut s: Vec<char> = lines
        .next()
        .unwrap()
        .trim_start_matches("Seed: ")
        .chars()
        .collect();
    let start = lines
        .next()
        .unwrap()
        .trim_start_matches("Password start: ")
        .parse::<usize>()?
        - 1;
    let length = lines
        .next()
        .unwrap()
        .trim_start_matches("Password length: ")
        .parse::<usize>()?;
    let range = start..(start + length);

    let mut i: usize = 0;
    let mut l: usize = 1;
    while s.get(range.clone()).is_none() {
        let copy_range = i..(i + l);
        let len_prev = s.len();
        s.extend_from_within(copy_range);
        s[len_prev..].reverse();
        i += 1;
        l += 1;
    }

    Ok(s[range].iter().collect())
}
