pub mod days;

pub const DAYS: [[fn(Vec<&str>) -> String; 2]; 6] = [
    [days::day1::part_one, days::day1::part_two],
    [days::day2::part_one, days::day2::part_two],
    [days::day3::part_one, days::day3::part_two],
    [days::day4::part_one, days::day4::part_two],
    [days::day5::part_one, days::day5::part_two],
    [days::day6::part_one, days::day6::part_two],
];
