use grid::*;
use std::cmp::min;

pub fn solve(input: &str) -> anyhow::Result<String> {
    let g: Grid<bool> = input
        .trim()
        .split('\n')
        .map(|r| {
            r.chars()
                .map(|c| if c == '.' { false } else { true })
                .collect()
        })
        .collect::<Vec<Vec<bool>>>()
        .into();

    let (w, h) = g.size();
    let l_square = min(w, h);

    let mut count: usize = 0;

    for l in 2..=l_square {
        for y in 0..=h - l {
            for x in 0..=w - l {
                if [
                    (x, y),
                    (x + l - 1, y),
                    (x, y + l - 1),
                    (x + l - 1, y + l - 1),
                ]
                .into_iter()
                .map(|c| g[c])
                .all(|t| t)
                {
                    count += 1;
                }
            }
        }
    }

    Ok(count.to_string())
}
