use aoc::{fetch::fetch, read::read};

#[derive(PartialEq, Debug)]
enum Symbol {
    Entry,
    Empty,
    Splitter,
    Beam,
}

impl From<char> for Symbol {
    fn from(c: char) -> Self {
        match c {
            'S' => Symbol::Entry,
            '.' => Symbol::Empty,
            '^' => Symbol::Splitter,
            '|' => Symbol::Beam,
            _ => panic!("Invalid symbol"),
        }
    }
}

#[derive(Debug)]
struct Diagram {
    map: Vec<Vec<Symbol>>,
    splitted: usize,
}

impl Diagram {
    fn parse(input: Vec<String>) -> Self {
        let mut map = Vec::new();
        for s in input {
            map.push(
                s.chars()
                    .map(|c| c.into())
                    .collect(),
            );
        }
        Self {
            map,
            splitted: Default::default(),
        }
    }

    fn get_all_beams_or_entry(
        &self,
    ) -> Vec<(
        usize,
        usize,
    )> {
        let mut beams = Vec::new();
        for (y, row) in self
            .map
            .iter()
            .enumerate()
        {
            for (x, symbol) in row
                .iter()
                .enumerate()
            {
                if let Symbol::Beam = symbol {
                    beams.push(
                        (
                            y, x,
                        ),
                    );
                }
            }
        }
        if beams.is_empty() {
            for (y, row) in self
                .map
                .iter()
                .enumerate()
            {
                for (x, symbol) in row
                    .iter()
                    .enumerate()
                {
                    if let Symbol::Entry = symbol {
                        beams.push(
                            (
                                y, x,
                            ),
                        );
                    }
                }
            }
        }
        beams
    }

    fn is_next_splitter(
        &self,
        beam: (
            usize,
            usize,
        ),
    ) -> bool {
        let (y, x) = beam;
        if y + 1
            >= self
                .map
                .len()
        {
            return false;
        }
        if x >= self.map[y + 1].len() {
            return false;
        }
        if self.map[y + 1][x] == Symbol::Splitter {
            return true;
        }
        false
    }

    fn progress(&mut self) {
        let beams = self.get_all_beams_or_entry();
        for b in beams {
            let (y, x) = b;

            if y + 1
                >= self
                    .map
                    .len()
            {
                continue;
            }

            if self.is_next_splitter(b) {
                self.map[y][x] = Symbol::Empty;
                if x + 1 < self.map[y + 1].len() && self.map[y + 1][x + 1] == Symbol::Empty {
                    self.map[y + 1][x + 1] = Symbol::Beam;
                }
                if x > 0 && self.map[y + 1][x - 1] == Symbol::Empty {
                    self.map[y + 1][x - 1] = Symbol::Beam;
                }
                self.splitted += 1;
            } else {
                self.map[y][x] = Symbol::Empty;
                if x < self.map[y + 1].len() && self.map[y + 1][x] == Symbol::Empty {
                    self.map[y + 1][x] = Symbol::Beam;
                }
            }
        }
    }

    fn do_progress(&mut self) {
        while let Some(first) = self
            .get_all_beams_or_entry()
            .first()
        {
            if first.0
                >= self
                    .map
                    .len()
                    - 1
            {
                break;
            }
            self.progress();
        }
    }
}

pub fn part1() {
    // let input = read(
    //     "g", '\n',
    // );
    let input = fetch(
        7, '\n',
    );
    let mut diagram = Diagram::parse(input);
    diagram.do_progress();
    println!(
        "{}",
        diagram.splitted
    )
}

pub fn part2() {}
