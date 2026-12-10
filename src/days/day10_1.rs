use grid::Grid;
use std::collections::{HashMap, VecDeque};

#[derive(PartialEq, Eq)]
enum Tile {
    Crystal,
    Empty,
    Robot,
    Shelter,
}

use Tile::*;

fn find_robots(grid: &Grid<Tile>) -> Vec<(usize, usize)> {
    grid.indexed_iter()
        .filter_map(|((row, col), tile)| match tile {
            Robot => Some((row, col)),
            _ => None,
        })
        .collect()
}

fn find_adjacent_empty(grid: &Grid<Tile>, position: (usize, usize)) -> Vec<(usize, usize)> {
    [(0, -1), (1, 0), (0, 1), (-1, 0)]
        .into_iter()
        .filter_map(|(o_row, o_col)| {
            let neighbour = (
                position.0.strict_add_signed(o_row),
                position.1.strict_add_signed(o_col),
            );
            match grid[neighbour] {
                Empty => Some(neighbour),
                Shelter => Some(neighbour),
                Crystal => None,
                Robot => None,
            }
        })
        .collect()
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let regions = input.trim().split("\n\n").map(|r| -> Grid<Tile> {
        r.split('\n')
            .map(|r| {
                r.chars()
                    .map(|c| match c {
                        '#' => Crystal,
                        '.' => Empty,
                        '@' => Robot,
                        'S' => Shelter,
                        _ => unreachable!("Invalid tile"),
                    })
                    .collect::<Vec<Tile>>()
            })
            .collect::<Vec<Vec<Tile>>>()
            .into()
    });

    let mut result: usize = 1;

    for region in regions {
        let mut total: usize = 0;

        'robots: for robot in find_robots(&region) {
            let mut queue: VecDeque<(usize, usize)> = VecDeque::from([robot]);
            let mut distance: HashMap<(usize, usize), usize> = HashMap::from([(robot, 0)]);

            while let Some(position) = queue.pop_front() {
                for neighbour in find_adjacent_empty(&region, position) {
                    if region[neighbour] == Shelter {
                        total += distance[&position] + 1;
                        continue 'robots;
                    }

                    if !distance.contains_key(&neighbour) {
                        distance.insert(neighbour, distance[&position] + 1);
                        queue.push_back(neighbour);
                    }
                }
            }
        }

        result *= total;
    }

    Ok(result.to_string())
}
