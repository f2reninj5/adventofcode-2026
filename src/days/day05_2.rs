use radix_fmt::radix;
use std::collections::{HashSet, VecDeque};

trait FancyMicrowave {
    fn append(self, n: u64) -> u64;
    fn multiply(self, n: u64) -> u64;
    fn divide(self, n: u64) -> u64;
    fn replace(self, n: u64, m: u64) -> u64;
    fn oct(self) -> u64;
    fn backspace(self) -> u64;
}

impl FancyMicrowave for u64 {
    fn append(self, n: u64) -> u64 {
        let a = self * 10 + n;
        if a > 9999 { self } else { a }
    }

    fn multiply(self, n: u64) -> u64 {
        let a = self * n;
        if a > 9999 { self } else { a }
    }

    fn divide(self, n: u64) -> u64 {
        self / n
    }

    fn replace(self, n: u64, m: u64) -> u64 {
        self.to_string()
            .replace(
                char::from_digit(n as u32, 10).expect("Invalid search digit"),
                &char::from_digit(m as u32, 10)
                    .expect("Invalid replacement digit")
                    .to_string(),
            )
            .parse()
            .expect("Failed to parse replaced number")
    }

    fn oct(self) -> u64 {
        let a = radix(self, 8)
            .to_string()
            .parse()
            .expect("Failed to parse octal number");
        if a > 9999 { self } else { a }
    }

    fn backspace(self) -> u64 {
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
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Oct,
    Backspace,
}

fn parse_button(button: &str) -> Operation {
    if button == "oct" {
        Operation::Oct
    } else if button == "bksp" {
        Operation::Backspace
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

fn execute(x: u64, operation: Operation) -> u64 {
    match operation {
        Operation::Append(n) => x.append(n),
        Operation::Multiply(n) => x.multiply(n),
        Operation::Divide(n) => x.divide(n),
        Operation::Replace(n, m) => x.replace(n, m),
        Operation::Oct => x.oct(),
        Operation::Backspace => x.backspace(),
    }
}

pub fn solve(input: &str) -> anyhow::Result<String> {
    let operations = input
        .trim()
        .split(' ')
        .map(|button| button.strip_prefix('[').unwrap().strip_suffix(']').unwrap())
        .map(parse_button)
        .collect::<Vec<_>>();

    let mut results: HashSet<u64> = HashSet::from([0]);
    let mut queue: VecDeque<u64> = VecDeque::from([0]);

    while let Some(i) = queue.pop_front() {
        for operation in &operations {
            let a = execute(i, *operation);
            if results.insert(a) {
                queue.push_back(a);
            }
        }
    }

    Ok(results.iter().sum::<u64>().to_string())
}
