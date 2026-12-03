mod days;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    day: u8,

    #[arg(short, long, default_value_t = false)]
    part_two: bool,
}

const DAYS: [[fn(Vec<&str>) -> isize; 2]; 3] = [
    [days::day1::part_one, days::day1::part_two],
    [days::day2::part_one, days::day2::part_two],
    [days::day3::part_one, days::day3::part_two],
];

fn main() {
    let cli = Cli::parse();
    
    println!("Hello, world! Day: {}", cli.day);

    let contents = std::fs::read_to_string(format!("data/{}", cli.day))
        .expect("Failed to read data for day");

    let lines: Vec<&str> = contents.lines().collect();

    let start = std::time::Instant::now();
    let result = if cli.part_two {
        DAYS[(cli.day - 1) as usize][1](lines.clone())
    } else {
        DAYS[(cli.day - 1) as usize][0](lines.clone())
    };

    println!("Result ({}µs): {}", start.elapsed().as_micros(), result);
}
