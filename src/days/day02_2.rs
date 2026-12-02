use itertools::Itertools;

fn colour_to_index(colour: &char) -> i32 {
    match colour {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("Unexpected colour: {colour}"),
    }
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let colours: Vec<char> = input.trim().chars().collect();
    let is: Vec<i32> = colours.iter().map(colour_to_index).collect();
    let counts = is.into_iter().counts();

    let mut pos: i32 = counts
        .iter()
        .map(|(_, count)| (count - 1) as i32)
        .sum::<i32>()
        * 6;

    let is: Vec<i32> = counts
        .iter()
        .map(|(&k, _)| k)
        .sorted_by_key(|i| if *i == 0 { 6 } else { *i })
        .rev()
        .collect();

    for i_next in is {
        let i_current = pos % 6;
        let d = (i_next - i_current).rem_euclid(6);
        pos += (d - 1).rem_euclid(6) + 1;
    }

    Ok(pos.to_string())
}
