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
                for r in 0..l - 1 {
                    if [
                        (x + r, y),
                        (x + l - 1, y + r),
                        (x + l - 1 - r, y + l - 1),
                        (x, y + l - 1 - r),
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
    }

    Ok(count.to_string())
}
