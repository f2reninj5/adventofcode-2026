use crate::days::day05_1::Operation::Backspace;
use radix_fmt::radix;
use std::collections::HashSet;

trait FancyMicrowave {
    fn append(self, n: u32) -> u32;
    fn multiply(self, n: u32) -> u32;
    fn divide(self, n: u32) -> u32;
    fn replace(self, n: u32, m: u32) -> u32;
    fn oct(self) -> u32;
    fn backspace(self) -> u32;
}

impl FancyMicrowave for u32 {
    fn append(self, n: u32) -> u32 {
        self * 10 + n
    }

    fn multiply(self, n: u32) -> u32 {
        self * n
    }

    fn divide(self, n: u32) -> u32 {
        self / n
    }

    fn replace(self, n: u32, m: u32) -> u32 {
        self.to_string()
            .replace(
                char::from_digit(n, 10).expect("Invalid search digit"),
                &char::from_digit(m, 10)
                    .expect("Invalid replacement digit")
                    .to_string(),
            )
            .parse()
            .expect("Failed to parse replaced number")
    }

    fn oct(self) -> u32 {
        radix(self, 8)
            .to_string()
            .parse()
            .expect("Failed to parse octal number")
    }

    fn backspace(self) -> u32 {
        if self < 10 {
            return 0;
        }

        let s = self.to_string();
        (&s[0..s.len() - 1])
            .parse()
            .expect("Failed to parse number")
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Backspace,
}

fn parse_button(button: &str) -> Operation {
    if button == "oct" {
        Operation::Oct
    } else if button == "bksp" {
        Backspace
    } else if let Some((n, m)) = button.split_once("->") {
        let (n, m) = (n.parse().unwrap(), m.parse().unwrap());
        Operation::Replace(n, m)
    } else if let Some(n) = button.strip_prefix('*') {
        let n = n.parse().unwrap();
        Operation::Multiply(n)
    } else if let Some(n) = button.strip_prefix('/') {
        let n = n.parse().unwrap();
        Operation::Divide(n)
    } else {
        let n = button.parse().unwrap();
        Operation::Append(n)
    }
}

fn execute(x: u32, operation: Operation) -> u32 {
    match operation {
        Operation::Append(n) => x.append(n),
        Operation::Multiply(n) => x.multiply(n),
        Operation::Divide(n) => x.divide(n),
        Operation::Replace(n, m) => x.replace(n, m),
        Operation::Oct => x.oct(),
        Backspace => x.backspace(),
    }
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let operations = input
        .trim()
        .split(' ')
        .map(|button| button.strip_prefix('[').unwrap().strip_suffix(']').unwrap())
        .map(parse_button)
        .collect::<Vec<_>>();

    let mut results: HashSet<u32> = HashSet::from([0]);

    for _ in 0..3 {
        let mut additions: HashSet<u32> = HashSet::new();

        for i in results.iter() {
            for operation in &operations {
                additions.insert(execute(*i, *operation));
            }
        }

        results.extend(&additions);
    }

    Ok(results.iter().sum::<u32>().to_string())
}
