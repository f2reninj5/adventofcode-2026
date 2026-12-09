fn index_to_steps(start_length: u64, index: u64) -> Option<u64> {
    if index < start_length {
        return None;
    }
    let y = 1 + index - start_length;
    Some((((((8 * y) + 1) as f64).sqrt() - 1.0) / 2.0).ceil() as u64)
}

fn step_to_index(start_length: u64, step: u64) -> u64 {
    start_length + (step * (step - 1) / 2) - 1
}

fn index_to_step_and_position(start_length: u64, index: u64) -> Option<(u64, u64)> {
    let step = index_to_steps(start_length, index);
    match step {
        None => None,
        Some(step) => {
            let position = index - step_to_index(start_length, step) - 1;
            Some((step, position))
        }
    }
}

fn step_and_position_to_source_index(step: u64, position: u64) -> u64 {
    (2 * step) - position - 2
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let mut lines = input.trim().lines();
    let s: Vec<char> = lines
        .next()
        .unwrap()
        .trim_start_matches("Seed: ")
        .chars()
        .collect();
    let start = lines
        .next()
        .unwrap()
        .trim_start_matches("Password start: ")
        .parse::<u64>()?
        - 1
        + 100_000_000_000_000;
    let length = lines
        .next()
        .unwrap()
        .trim_start_matches("Password length: ")
        .parse::<u64>()?;
    let end = start + length;

    let password = (start..end)
        .map(|mut index| {
            while let Some((step, position)) = index_to_step_and_position(s.len() as u64, index) {
                index = step_and_position_to_source_index(step, position);
            }
            s[index as usize]
        })
        .collect::<String>();

    Ok(password)
}
