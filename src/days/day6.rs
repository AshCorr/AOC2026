
use rustc_hash::{FxHashMap, FxHashSet};

type Connections = FxHashMap<usize, FxHashSet<usize>>;

fn connections(lines: Vec<&str>) -> Connections {
    let mut connections: Connections = FxHashMap::default();

    for line in lines {
        let parts: Vec<&str> = line.split('-').collect();
        let from: usize = parts[0].parse().unwrap();
        let to_parts: Vec<&str> = parts[1].split(',').collect();
        let to: Vec<usize> = to_parts.iter().map(|x| x.parse().unwrap()).collect();

        for t in &to {
            connections.entry(*t).or_insert(FxHashSet::default()).insert(from);
        }

        connections.entry(from).or_insert(FxHashSet::default()).extend(to);
    }

    connections
}


fn unsorted_diagonals<'a>(connections: &'a Connections, skip_corners: &FxHashSet<usize>) -> Vec<FxHashSet<&'a usize>> {
    let corner = connections.iter().find(|x| x.1.len() == 2 && !skip_corners.contains(x.0)).unwrap().0;
    let mut seen: FxHashSet<&usize> = FxHashSet::default();
    seen.insert(corner);
    let mut next: FxHashSet<&usize> = FxHashSet::default();
    next.insert(corner);
    let mut diagonals: Vec<FxHashSet<&usize>> = Vec::new();

    while !next.is_empty() {
        let mut new_next: FxHashSet<&usize> = FxHashSet::default();

        for node in &next {
            for neighbor in connections.get(node).unwrap() {
                if !seen.contains(neighbor) {
                    new_next.insert(neighbor);
                    seen.insert(neighbor);
                }
            }
        }

        diagonals.push(next);
        next = new_next;
    }

    diagonals
}

fn position(grid: &(Vec<FxHashSet<&usize>>, Vec<FxHashSet<&usize>>), target: usize) -> (isize, isize) {
    let middle = grid.0.len() / 2;

    for (u, row) in grid.0.iter().enumerate() {
        if row.contains(&target) {
            for (v, col) in grid.1.iter().enumerate() {
                if col.contains(&target) {
                    return ((((u+v)/2)-1) as isize, (((v as isize -u as isize )/2 + middle as isize) as isize)-1);
                }
            }
        }
    }
    panic!("Target not found in grid");
}

pub fn part_one(lines: Vec<&str>) -> String {
    let connections: FxHashMap<usize, FxHashSet<usize>> = connections(lines);

    let mut skip_corners: FxHashSet<usize> = FxHashSet::default();
    let diagonals = unsorted_diagonals(&connections, &skip_corners);
    skip_corners.insert(**diagonals[0].iter().next().unwrap());
    skip_corners.insert(**diagonals[diagonals.len()-1].iter().next().unwrap());
    let diagonals_180 = unsorted_diagonals(&connections, &skip_corners);

    (**diagonals[(diagonals.len()-1)/2].iter().find(|&&x| diagonals_180[(diagonals_180.len()-1)/2].contains(&x)).unwrap() as isize).to_string()
}

fn vector(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (b.0 - a.0, b.1 - a.1)
}

fn rotate(a: (isize, isize)) -> (isize, isize) {
    (-a.1, a.0)
}

fn add(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 + b.0, a.1 + b.1)
}

fn multiply(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 * b.0, a.1 * b.1)
}

pub fn part_two(lines: Vec<&str>) -> String {
    let connections: FxHashMap<usize, FxHashSet<usize>> = connections(lines);

    let mut skip_corners: FxHashSet<usize> = FxHashSet::default();
    let diagonals = unsorted_diagonals(&connections, &skip_corners);
    skip_corners.insert(**diagonals[0].iter().next().unwrap());
    skip_corners.insert(**diagonals[diagonals.len()-1].iter().next().unwrap());
    let diagonals_180 = unsorted_diagonals(&connections, &skip_corners);

    let grid = (diagonals, diagonals_180);


    let positions = vec![(47, 30), (29, 59), (56, 35)];
    let twentytwentysix = position(&grid, 2026);

    // Uncomment for test
    // let positions = vec![(11, 20), (10, 22), (12, 20)];
    // let twentytwentysix = position(&grid, 7);

    let vectors = vec![
        vector(position(&grid, 1), twentytwentysix),
        vector(position(&grid, 2), twentytwentysix),
        vector(position(&grid, 3), twentytwentysix)
    ];

    let transformations = vec![
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1)
    ];

    for transformation in &transformations {
        let transformed_vectors = vectors.iter().map(|v| multiply(*v, *transformation)).collect::<Vec<_>>();
        let transformed_results = transformed_vectors.iter().zip(positions.iter()).map(|(v, p)| add(*p, *v)).collect::<FxHashSet<_>>();
        if transformed_results.len() == 1 {
            let res = transformed_results.iter().next().unwrap();
            return format!("{},{}", res.0, res.1);
        }
    }

    panic!("No valid transformation found");
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_part_one() {
        assert_eq!(part_one(vec![
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3"
        ]), "6");
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(vec![
            "7-8",
            "6-9,8",
            "1-4,6",
            "5-7,6,2",
            "9-2,4",
            "3-1",
            "8-3"
        ]), "12,22");
    }
}
