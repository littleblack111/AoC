use aoc::{Aoc, fetch::fetch};

#[derive(PartialEq, Debug)]
enum Pos {
    Tree,
    Land,
}

impl From<char> for Pos {
    fn from(value: char) -> Self {
        match value {
            '#' => Self::Tree,
            '.' => Self::Land,
            _ => unreachable!(),
        }
    }
}

pub struct AOC {
    map: Vec<Vec<Pos>>,
}

impl AOC {
    fn new(input: Vec<String>) -> Self {
        let mut v = Vec::new();
        for i in input {
            let mut vv = Vec::new();
            for ii in i.chars() {
                vv.push(ii.into());
            }
            v.push(vv);
        }
        Self {
            map: v,
        }
    }

    fn check_matches(&self, x: usize, y: usize) -> usize {
        let mut tt = 0;
        // only record when at position top left of the square

        // let mut up = false;
        // for i in (0..y).rev() {
        //     if self.map[i][x] == Pos::Tree {
        //         up = true;
        //         break;
        //     }
        // }
        // if up {
        //     tt += 1;
        // }
        let mut down = false;
        let mut down_vecs = Vec::new();
        for yy in y + 1..self.map.len() {
            if self.map[yy][x] == Pos::Tree {
                down = true;
                down_vecs.push(yy);
            }
        }
        if down {
            tt += 1;
        }

        // let mut left = false;
        // for i in (0..x).rev() {
        //     if self.map[y][i] == Pos::Tree {
        //         left = true;
        //         break;
        //     }
        // }
        // if left {
        //     tt += 1;
        // }

        let mut right = false;
        let mut right_vecs = Vec::new();
        for xx in x + 1..self.map[y].len() {
            if self.map[y][xx] == Pos::Tree {
                right = true;
                right_vecs.push(xx);
            }
        }
        if right {
            tt += 1;
        }

        for yy in down_vecs {
            for xx in &right_vecs {
                // println!("{yy}{xx}");
                // without the second condition it counts rectangles
                if self.map[yy][*xx] == Pos::Tree && yy - y == xx - x {
                    tt += 1;
                }
            }
        }

        tt
    }
}

impl Aoc<usize> for AOC {
    fn part1(&mut self) -> usize {
        let mut cnt = 0;
        for (y, i) in self.map.iter().enumerate() {
            for (x, j) in i.iter().enumerate() {
                if *j == Pos::Land {
                    continue;
                }
                let tt = self.check_matches(
                    x, y,
                );
                if tt >= 3 {
                    cnt += tt - 2;
                    // println!("{down}{right}");
                } else if tt == 2 {
                    // println!("2{down}{right}");
                }
                // println!("b");
            }
        }
        cnt
    }

    fn part2(&mut self) -> usize {
        let mut cnt = 0;
        // shitty inefficient solution, and recount everything twice since we
        // recorded it(top left then top right corner, and vice versa)
        let mut prevs = Vec::new();
        for (yy, i) in self.map.iter().enumerate() {
            for (xx, j) in i.iter().enumerate() {
                if *j == Pos::Land {
                    continue;
                }
                for (x, y) in &prevs {
                    // if x < xx then it's -x aka left
                    // always down since we're assuming we have the top corners
                    let v = xx.abs_diff(*x);
                    let mut h = yy.abs_diff(*y) as isize;
                    h = if *x < xx { -h } else { h };
                    if yy + v >= self.map.len()
                        || y + v >= self.map.len()
                        || *x as isize + h < 0
                        || *x as isize + h >= self.map[*y].len() as isize
                        || xx as isize + h < 0
                        || xx as isize + h >= self.map[yy + v].len() as isize
                    {
                        continue;
                    }
                    if self.map[yy + v][(xx as isize + h) as usize] == Pos::Tree
                        && self.map[y + v][(*x as isize + h) as usize] == Pos::Tree
                    {
                        println!("({x},{y}) ({xx},{yy}) v:{v} h:{h}");
                        cnt += 1;
                    }
                }
                prevs.push(
                    (
                        xx, yy,
                    ),
                );
                continue;
            }
        }
        cnt / 2
    }
}

fn main() {
    let input = fetch(
        3, "\n",
    )
    .unwrap();
    // #######
    // #######
    // #######
    // #######
    // #######
    // #######
    // #######
    // let input = vec![
    //     "#######".to_string(),
    //     "#######".to_string(),
    //     "#######".to_string(),
    //     "#######".to_string(),
    //     "#######".to_string(),
    //     "#######".to_string(),
    //     "#######".to_string(),
    // ];
    AOC::new(input).solve()
}
