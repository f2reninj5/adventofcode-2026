use itertools::Itertools;
use std::collections::HashSet;

pub fn solve(input: &str) -> anyhow::Result<String> {
    let line = input.trim().replace('\n', "");

    let counts: HashSet<_> = line.chars().unique().filter(|c| *c != '?').collect();

    if counts.len() <= 1 {
        return Ok(1.to_string());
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

        return Ok(l.to_string());
    }

    panic!("No solution found");
}
