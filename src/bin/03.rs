advent_of_code::solution!(3);

const TREE: char = '#';

fn parse_grid(input: &str) -> (Vec<Vec<char>>, usize) {
    let grid = input
        .lines()
        .map(|x| x.chars().collect())
        .collect::<Vec<Vec<char>>>();
    let grid_size = grid[0].len();
    (grid, grid_size)
}

fn get_square(p: (usize, usize), size: usize) -> [(isize, isize); 4] {
    let size = size - 1;
    [
        (p.0 as isize, p.1 as isize),
        (p.0 as isize, (p.1 + size) as isize),
        ((p.0 + size) as isize, p.1 as isize),
        ((p.0 + size) as isize, (p.1 + size) as isize),
    ]
}

fn is_square_in_grid_and_all_trees(square_coords: [(isize, isize); 4], grid: &[Vec<char>]) -> bool {
    let cells = square_coords.map(|(r, c)| {
        grid.get(r as usize)
            .and_then(|row| row.get(c as usize))
            .copied()
    });
    let [Some(a), Some(b), Some(c), Some(d)] = cells else {
        return false;
    };

    a == TREE && b == TREE && c == TREE && d == TREE
}

pub fn part_one(input: &str) -> Option<u64> {
    let (grid, grid_size) = parse_grid(input);

    let mut res = 0;

    for sq_size in 2..=grid_size {
        for x in 0..grid_size - sq_size + 1 {
            for y in 0..grid_size - sq_size + 1 {
                let square = get_square((x, y), sq_size);

                if is_square_in_grid_and_all_trees(square, &grid) {
                    res += 1;
                }
            }
        }
    }

    Some(res)
}

fn rotate_clock_1(square: &mut [(isize, isize); 4]) {
    square[1] = (square[1].0 + 1, square[1].1 - 1);
    square[2] = (square[2].0 - 1, square[2].1 - 1);
    square[3] = (square[3].0, square[3].1 - 2);
}

pub fn part_two(input: &str) -> Option<u64> {
    let (grid, grid_size) = parse_grid(input);

    let mut res = 0;

    for sq_size in 2..=grid_size {
        for x in 0..=grid_size {
            for y in 0..=grid_size {
                let mut square = get_square((x, y), sq_size);
                for _ in 0..sq_size - 1 {
                    if is_square_in_grid_and_all_trees(square, &grid) {
                        res += 1;
                    }

                    rotate_clock_1(&mut square);
                }
            }
        }
    }

    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(91));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
