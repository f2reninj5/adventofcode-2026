use itertools::Itertools;
use std::collections::HashSet;

pub fn solve(input: &str) -> anyhow::Result<String> {
    let lines = input.trim().lines().map(str::trim);
    let mut count = 0;

    for line in lines {
        let counts: HashSet<_> = line.chars().unique().filter(|c| *c != '?').collect();

        if counts.len() <= 1 {
            count += 1;
            continue;
        }

        'lengths: for l in counts.len()..=line.len() {
            let chunks: Vec<Vec<char>> = line
                .chars()
                .chunks(l)
                .into_iter()
                .map(|v| v.collect_vec())
                .filter(|v| !v.iter().all(|c| *c == '?'))
                .collect();

            let mut instructions = ['?'].repeat(l);

            for chunk in chunks {
                for (c_chunk, instruction) in chunk.iter().zip(instructions.iter_mut()) {
                    if *c_chunk == '?' {
                        continue;
                    } else if *instruction == '?' {
                        *instruction = *c_chunk;
                    } else if *c_chunk != *instruction {
                        continue 'lengths;
                    }
                }
            }

            count += l;
            break 'lengths;
        }
    }

    Ok(count.to_string())
}
