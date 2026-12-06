use std::collections::HashMap;

fn counts(lines: Vec<&str>) -> Vec<isize> {
    let count = lines.iter().fold(HashMap::new(), |mut acc, line| {
        let line: isize = line.parse().expect("Invalid number");
        *acc.entry(line).or_insert(0) += 1;
        acc
    });

    let mut test: Vec<(&isize, &isize)> = count.iter().collect();
    test.sort_by(|a, b| b.1.cmp(a.1));
    test.iter().map(|(k, _)| **k).collect::<Vec<isize>>()
}

pub fn part_one(lines: Vec<&str>) -> String {
    counts(lines).iter().take(3).product::<isize>().to_string()
}

pub fn part_two(lines: Vec<&str>) -> String {
    counts(lines).iter().rev().take(3).product::<isize>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> Vec<&'static str> {
        vec![
            "57",
            "57",
            "55",
            "57",
            "76",
            "78",
            "57",
            "45",
            "43",
            "78",
            "43",
            "76",
            "43",
            "78",
            "57",
            "45",
            "57",
            "76",
            "43",
            "43",
            "76",
        ]
    }

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(data()), "186276");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(data()), "193050");
    }
}