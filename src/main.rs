mod days;

use anyhow::Result;

pub fn run(day: u32, part: u32, solver: fn(&str) -> Result<String>) -> Result<()> {
    let path = format!("inputs/day{day:02}.txt");
    let input = std::fs::read_to_string(path)?;

    let result = solver(&input)?;

    println!("{day:02}_{part}: {result}");

    Ok(())
}

fn main() -> Result<()> {
    // run(1, 1, days::day01_1::solve)?;
    // run(1, 2, days::day01_2::solve)?;
    // run(2, 1, days::day02_1::solve)?;
    // run(2, 2, days::day02_2::solve)?;
    // run(3, 1, days::day03_1::solve)?;
    // run(3, 2, days::day03_2::solve)?;
    // run(4, 1, days::day04_1::solve)?;
    // run(4, 2, days::day04_2::solve)?;
    // run(5, 1, days::day05_1::solve)?;
    // run(5, 2, days::day05_2::solve)?;
    // run(6, 1, days::day06_1::solve)?;
    // run(6, 2, days::day06_2::solve)?;
    // run(7, 1, days::day07_1::solve)?;
    // run(7, 2, days::day07_2::solve)?;
    // run(8, 1, days::day08_1::solve)?;
    // run(8, 2, days::day08_2::solve)?;
    // run(9, 1, days::day09_1::solve)?;
    run(10, 1, days::day10_1::solve)?;

    Ok(())
}
