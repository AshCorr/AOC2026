use std::cmp::min;

type Grid = Vec<Vec<char>>;
type Vec2 = (isize, isize);

fn grid(input: Vec<&str>) -> Grid {
    input.iter().map(|line| line.chars().collect()).collect()
}

fn points(input: &Grid) -> Vec<Vec2> {
    let mut result: Vec<Vec2> = Vec::new();
    for x in 0..input.len() {
        for y in 0..input[0].len() {
            if input[x][y] == '#' {
                result.push((x as isize, y as isize));
            }
        }
    }
    result
}

fn vector(a: &Vec2, b: &Vec2) -> Vec2 {
    (b.0 as isize - a.0 as isize, b.1 as isize - a.1 as isize)
}

fn is_hash(grid: &Grid, point: Vec2) -> bool {
    let (x, y) = point;
    if x < 0 || y < 0  {
        return false;
    }
    grid.get(x as usize).and_then(|row| row.get(y as usize)) == Some(&'#')
}

fn is_square(grid: &Grid, first: &Vec2, vector: Vec2) -> bool {
    let (dx, dy) = vector;
    let (rdx, rdy) = (-dy, dx);

    let second = (first.0 + dx, first.1 + dy);
    let third = (second.0 + rdx, second.1 + rdy);
    let fourth = (first.0 + rdx, first.1 + rdy);

    if is_hash(grid, *first) &&
        is_hash(grid, second) &&
        is_hash(grid, third) &&
        is_hash(grid, fourth) {

        return true;
    }


    false
}

pub fn part_one(lines: Vec<&str>) -> String {
    let grid = grid(lines);

    let mut total = 0;

    for x in 0..grid.len() {
        for y in 0..grid[0].len() {
            if grid[x][y] != '#' {
                continue;
            }

            for j in 1..min(grid.len() - x, grid[0].len() - y) {
                if grid[x+j][y] != '#' {
                    continue;
                }
                if grid[x+j][y+j] != '#' {
                    continue;
                }
                if grid[x][y+j] != '#' {
                    continue;
                }
                total += 1;
            }
        
        }
    }

    total.to_string()
}

pub fn part_two(lines: Vec<&str>) -> String {
    let grid = grid(lines);
    let points = points(&grid);

    let mut total = 0;

    for i in 0..points.len() {
        for j in i+1..points.len() {
            let v = vector(&points[i], &points[j]);
            if is_square(&grid, &points[i], v) {
                total += 1;
            }
        }
    }

    // Theres duplicates, dividing by 2 fixes it. I'm sure theres some mathemagical reason for it, but this works.
    (total / 2).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(vec![
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        ]), "2");
        assert_eq!(part_one(vec![
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        ]), "5");
        assert_eq!(part_one(vec![
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ]), "30");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(vec![
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ]), "1");
        assert_eq!(part_two(vec![
            ".#...",
            "....#",
            ".....",
            "#....",
            "...#.",
        ]), "1");
        assert_eq!(part_two(vec![
            "..#..",
            ".....",
            "#...#",
            ".....",
            "..#..",
        ]), "1");
        assert_eq!(part_two(vec![
            "..#....",
            "....#..",
            ".#....#",
            "...#...",
            "#....#.",
            "..#....",
            "....#..",
        ]), "6");
        assert_eq!(part_two(vec![
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
            "#######",
        ]), "196");
    }
}
