fn letter_to_value(letter: char) -> isize {
    match letter {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid letter {}", letter),
    }
}

fn distance_between_letters(prev: isize, current: isize) -> isize {
    if current > prev {
        current - prev
    } else if current == prev {
        6
    } else {
        (6 - prev) + current
    }
}

fn distance(data: Vec<isize>) -> isize {
    data.iter().fold((letter_to_value('r'), 0), |(prev, total), &current| {
        let new_total = total + distance_between_letters(prev, current);
        (current, new_total)
    }).1
}

pub fn part_one(lines: Vec<&str>) -> String {
    let line = lines.get(0).expect("Expected atleast 1 line");
    let chars: Vec<isize> = line.chars().map(letter_to_value).collect();

    distance(chars).to_string()
}

pub fn part_two(lines: Vec<&str>) -> String {
    let line = lines.get(0).expect("Expected atleast 1 line");
    let mut chars: Vec<isize> = line.chars().map(letter_to_value).collect();
    chars.sort();
    chars.reverse();

    distance(chars).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(vec!["roygbv",]), "11");
        assert_eq!(part_one(vec!["vbgyor",]), "30");
        assert_eq!(part_one(vec!["vvvvvv",]), "35");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(vec!["vrvbvg",]), "33");
        assert_eq!(part_two(vec!["groovyyoyo",]), "55");
        assert_eq!(part_two(vec!["roygbvroygbvroygbv",]), "103");
    }
}
