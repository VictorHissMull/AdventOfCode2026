use itertools::{Itertools, intersperse};
use std::ops::Index;
use std::ops::IndexMut;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    data: Box<[T]>,
    width: usize,
}

impl<T> Grid<T> {
    pub fn new(input: &str, parser: impl FnMut(char) -> T) -> Self {
        let mut lines = input.lines().peekable();
        let width = lines.peek().expect("No input line").len();
        let data: Box<[T]> = lines.flat_map(str::chars).map(parser).collect();

        Self { data, width }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.data.len() / self.width
    }

    pub fn size(&self) -> (usize, usize) {
        (self.height(), self.width)
    }

    pub fn get_row(&self, row: usize) -> Option<&[T]> {
        if row >= self.height() {
            None
        } else {
            Some(&self[row])
        }
    }

    pub fn get(&self, (row, col): (usize, usize)) -> Option<&T> {
        self.get_row(row).and_then(|r| r.get(col))
    }

    pub fn get_mut_unchecked(&mut self, (row, col): (usize, usize)) -> &mut T {
        &mut self.data[self.width * row + col]
    }
}

impl<T> Index<usize> for Grid<T> {
    type Output = [T];

    fn index(&self, row: usize) -> &Self::Output {
        assert!(
            row < self.height(),
            "row {row} out of bounds (height {})",
            self.height()
        );
        let start = self.width * row;
        &self.data[start..start + self.width]
    }
}

impl<T> ToString for Grid<T>
where
    T: ToString,
{
    fn to_string(&self) -> String {
        (0..self.height())
            .map(|r| self[r].iter().map(|x| x.to_string()).collect::<String>())
            .intersperse("\n".to_string())
            .collect()
    }
}

impl Grid<u8> {
    pub fn from_ascii_string(input: String) -> Self {
        let width = input.lines().next().expect("No input line").len();
        let data: Box<[u8]> = {
            // fancy construction to reuse String internal buffer
            // unless realloc is triggered when converting to box
            let mut bytes = input.into_bytes();
            bytes.retain(|&b| b != b'\n' && b != b'\r');
            bytes.into()
        };

        Self { data, width }
    }

    pub fn from_ascii_str(input: &str) -> Self {
        let width = input.lines().next().expect("No input line").len();
        let data: Box<[u8]> = input.lines().flat_map(str::as_bytes).copied().collect();

        Self { data, width }
    }

    pub fn char_at(&self, row: usize, col: usize) -> char {
        self[row][col] as char
    }

    pub fn from_ascii_to_string(&self) -> String {
        (0..self.height())
            .map(|r| std::str::from_utf8(&self[r]).unwrap())
            .intersperse("\n")
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse_and_print_roundtrip() {
        let example = r#"...#..
......
F...F.
L..7..
......
...#.."#;

        let grid = Grid::<char>::new(example, |c| c);
        assert_eq!(example, &grid.to_string());

        let grid = Grid::<u8>::from_ascii_str(example);
        assert_eq!(example, &grid.from_ascii_to_string());
    }
}
