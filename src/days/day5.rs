use std::collections::HashSet;

use rustc_hash::FxHashSet;

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize,usize),
    Oct,
    Backspace,
}

fn parse(line: &str) -> Vec<Operation> {
    let mut operations: Vec<Operation> = Vec::new();
    for operation in line.split(" ") {
        let operation = operation[1..operation.len()-1].to_string();

        if operation == "oct" {
            operations.push(Operation::Oct);
        } else if operation == "bksp" {
            operations.push(Operation::Backspace);
        } else if operation.starts_with('*') {
            let n = operation[1..].parse().unwrap();
            operations.push(Operation::Multiply(n));
        } else if operation.starts_with('/') {
            let n = operation[1..].parse().unwrap();
            operations.push(Operation::Divide(n));
        } else if operation.contains("->") {
            let parts: Vec<usize> = operation.split("->").map(|x| x.parse().unwrap()).collect();
            operations.push(Operation::Replace(parts[0], parts[1]));
        } else {
            let n = operation.parse().unwrap();
            operations.push(Operation::Append(n));
        }
    }
    operations
}

fn press(operation: &Operation, display: usize) -> usize {
    match operation {
        Operation::Append(n) => display * 10 + n,
        Operation::Multiply(n) => display * n,
        Operation::Divide(n) => display / n,
        Operation::Replace(a, b) => {
            display.to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse().unwrap()
        }
        Operation::Oct => {
            let s = format!("{:o}", display);
            s.parse().unwrap_or(display)
        }
        Operation::Backspace => display / 10,
    }
}

pub fn part_one(lines: Vec<&str>) -> String {
    let operations = parse(lines[0]);
    let mut numbers: FxHashSet<usize> = FxHashSet::default();

    for x in &operations {
        for y in &operations {
            for z in &operations {
                let mut display = 0;
                display = press(&x, display);
                display = press(&y, display);
                display = press(&z, display);
                numbers.insert(display);
            }
        }
    }

    numbers.iter().sum::<usize>().to_string()
}

pub fn part_two(lines: Vec<&str>) -> String {
    let operations = parse(lines[0]);

    let mut seen: FxHashSet<usize> = FxHashSet::default();
    let mut unseen: Vec<usize> = vec![0];

    // Next numbers to check which haven't been seen yet
    while let Some(current) = unseen.pop() {

        for op in &operations {
            let next = press(&op, current);
            if next > 9999 {
                continue;
            }

            if !seen.contains(&next) {
                seen.insert(next);
                unseen.push(next);
            }
        }
    }

    seen.iter().sum::<usize>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_part_one() {
        assert_eq!(part_one(vec!["[9] [*9] [/2] [1->9] [oct] [bksp]"]), "4268");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(vec!["[9] [*9] [/2] [1->9] [oct] [bksp]"]), "35332647");
    }
}
