use grid::Grid;
use std::fmt::Display;

fn print_grid<T: Display>(grid: &Grid<T>) {
    for row in grid.iter_rows() {
        for cell in row {
            print!("{cell}");
        }
        println!();
    }
}

#[derive(PartialEq, Eq, Copy, Clone)]
enum Connects {
    Yes,
    No,
    Unsure,
}

use Connects::*;

fn trace_to_time(trace: &char) -> usize {
    match trace {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let mut board: Grid<char> = input
        .trim()
        .split('\n')
        .map(|r| r.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>()
        .into();

    let (rows, cols) = board.size();

    loop {
        let mut changes: usize = 0;

        for (row, col) in (0..rows).flat_map(move |r| (0..cols).map(move |c| (r, c))) {
            if board[(row, col)] != '.' {
                continue;
            }
            let neighbours = [(-1, 0), (0, 1), (1, 0), (0, -1)]
                .map(|(o_row, o_col)| (row as i32 + o_row, col as i32 + o_col))
                .map(|(row, col)| {
                    if row < 0
                        || row >= board.rows() as i32
                        || col < 0
                        || col >= board.cols() as i32
                    {
                        '#'
                    } else {
                        board[(row as usize, col as usize)]
                    }
                });

            let connecting_sets = [
                ['|', 'F', '7'],
                ['-', 'J', '7'],
                ['|', 'L', 'J'],
                ['-', 'F', 'L'],
            ];

            let connections: [Connects; 4] = neighbours
                .iter()
                .zip(connecting_sets.iter())
                .map(|(neighbour, connecting_set)| {
                    if connecting_set.contains(&neighbour) {
                        Yes
                    } else if *neighbour == '.' {
                        Unsure
                    } else {
                        No
                    }
                })
                .collect::<Vec<_>>()
                .try_into()
                .ok()
                .unwrap();

            board[(row, col)] = match connections
                .clone()
                .map(|c| if matches!(c, No) { 0 } else { 1 })
            {
                [1, 0, 1, 0] => '|',
                [0, 1, 0, 1] => '-',
                [1, 1, 0, 0] => 'L',
                [0, 1, 1, 0] => 'F',
                [0, 0, 1, 1] => '7',
                [1, 0, 0, 1] => 'J',
                _ => match connections.map(|c| if matches!(c, Yes) { 1 } else { 0 }) {
                    [1, 0, 1, 0] => '|',
                    [0, 1, 0, 1] => '-',
                    [1, 1, 0, 0] => 'L',
                    [0, 1, 1, 0] => 'F',
                    [0, 0, 1, 1] => '7',
                    [1, 0, 0, 1] => 'J',
                    _ => '.',
                },
            };

            if board[(row, col)] != '.' {
                changes += 1;
            }
        }

        if changes == 0 {
            break;
        }
    }

    print_grid(&board);

    let time = board
        .indexed_iter()
        .map(|((row, col), c)| (1 + row + (1000 * col)) * trace_to_time(c))
        .sum::<usize>();

    Ok(time.to_string())
}
