use std::vec;

fn check(instructions: &Vec<char>, barcode: &Vec<char>) -> bool {
    for i in 0..barcode.len() {
        if barcode[i] == '?' {
            continue;
        }
        if !(instructions[i % instructions.len()] == barcode[i]) {
            return false;
        }
    }

    true
}

fn find_group(barcode: &Vec<char>, size: usize) -> Vec<char> {
    let mut group = 0;
    let mut window: Vec<char> = vec!['?'; size];

    loop {
        for i in 0..window.len() {
            if window[i] == '?' && group*window.len()+i < barcode.len() {
                window[i] = barcode[group*window.len() + i];
            }
        }

        if !window.contains(&'?') {
            break;
        }
        if group*window.len() >= barcode.len() {
            break;
        }

        group += 1;
    }

    for i in 0..window.len() {
        if window[i] == '?' {
            window[i] = 'r';
        }
    }

    window
}

fn solve(barcode: Vec<char>) -> usize {
    for i in 1..barcode.len() {
        let instructions = find_group(&barcode, i);
        if check(&instructions, &barcode) {
            return instructions.len();
        }
    }

    barcode.len()
}

pub fn part_one(lines: Vec<&str>) -> String {
    let mut total = 0;
    for line in lines {
        let barcode: Vec<char> = line.chars().collect();
        total += solve(barcode);
    }
    
    total.to_string()
}

pub fn part_two(lines: Vec<&str>) -> String {
    let barcode: Vec<char> = lines.join("").chars().collect();
    solve(barcode).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(vec!["rgbrgbrgbr"]), "3");
        assert_eq!(part_one(vec!["?rv"]), "2");
        assert_eq!(part_one(vec!["o??v???y"]), "5");
        assert_eq!(part_one(vec!["??bg?v??"]), "4");
        assert_eq!(part_one(vec!["??b?????"]), "1");
        assert_eq!(part_one(vec!["???"]), "1");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(vec![
            "rro??",
            "?g",
            "?g???",
            "??r?????",
            "??g?",
            "??",
            "yy?v?o",
            "???v",
            "b?g??",
            "?y??v?or",
            "????r?o",
            "??",
            "?????",
            "?r??v?r"
        ]), "16");
    }
}
