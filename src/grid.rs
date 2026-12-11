use itertools::Itertools;
use std::ops::{Index, IndexMut};

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    data: Box<[T]>,
    width: usize,
}

impl<T> Grid<T> {
    pub fn new(width: usize, vec: Vec<T>) -> Self {
        assert!(vec.len().is_multiple_of(width));

        Self {
            data: vec.into(),
            width,
        }
    }

    pub fn from_parsing(input: &str, parser: impl FnMut(char) -> T) -> Self {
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

    pub fn get_row_mut(&mut self, row: usize) -> Option<&mut [T]> {
        if row >= self.height() {
            None
        } else {
            Some(&mut self[row])
        }
    }

    pub fn get(&self, (row, col): (usize, usize)) -> Option<&T> {
        self.get_row(row).and_then(|r| r.get(col))
    }

    pub fn get_mut(&mut self, (row, col): (usize, usize)) -> Option<&mut T> {
        self.get_row_mut(row).and_then(|r| r.get_mut(col))
    }

    pub fn get_mut_unchecked(&mut self, (row, col): (usize, usize)) -> &mut T {
        &mut self.data[self.width * row + col]
    }

    /// Iterates over every element in row-major order.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.data.iter()
    }

    /// Iterates mutably over every element in row-major order.
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, T> {
        self.data.iter_mut()
    }

    /// Iterates over the rows of the grid, top to bottom.
    pub fn rows(&self) -> std::slice::ChunksExact<'_, T> {
        self.data.chunks_exact(self.width)
    }

    /// Iterates mutably over the rows of the grid, top to bottom.
    pub fn rows_mut(&mut self) -> std::slice::ChunksExactMut<'_, T> {
        self.data.chunks_exact_mut(self.width)
    }

    /// Iterates over every element with its `(row, col)` position, in row-major order.
    pub fn iter_pos(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        let w = self.width;
        self.data
            .iter()
            .enumerate()
            .map(move |(i, x)| ((i / w, i % w), x))
    }

    /// Iterates mutably over every element with its `(row, col)` position, in row-major order.
    pub fn iter_pos_mut(&mut self) -> impl Iterator<Item = ((usize, usize), &mut T)> {
        let w = self.width;
        self.data
            .iter_mut()
            .enumerate()
            .map(move |(i, x)| ((i / w, i % w), x))
    }
}

impl<T> IntoIterator for Grid<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_vec().into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Grid<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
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

impl<T> IndexMut<usize> for Grid<T> {
    fn index_mut(&mut self, row: usize) -> &mut Self::Output {
        assert!(
            row < self.height(),
            "row {row} out of bounds (height {})",
            self.height()
        );
        let start = self.width * row;
        &mut self.data[start..start + self.width]
    }
}

impl<T> ToString for Grid<T>
where
    T: ToString,
{
    fn to_string(&self) -> String {
        let smax = self.iter().map(|x| x.to_string().len()).max();
        if let Some(smax) = smax {
            (0..self.height())
                .map(|r| {
                    self[r]
                        .iter()
                        .map(|x| format!("{:^smax$}", x.to_string()))
                        .collect::<String>()
                })
                .intersperse("\n".to_string())
                .collect()
        } else {
            String::default()
        }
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

        let grid = Grid::<char>::from_parsing(example, |c| c);
        assert_eq!(example, &grid.to_string());

        let grid = Grid::<u8>::from_ascii_str(example);
        assert_eq!(example, &grid.from_ascii_to_string());
    }

    #[test]
    fn test_iterators() {
        let mut grid = Grid::<u8>::from_ascii_str("ab\ncd\nef");

        assert_eq!(grid.rows().len(), 3);
        assert_eq!(grid.rows().nth(1), Some(&b"cd"[..]));
        assert_eq!(grid.iter().copied().collect::<Vec<_>>(), b"abcdef");

        for row in grid.rows_mut() {
            row[0] = b'x';
        }
        assert_eq!(grid.from_ascii_to_string(), "xb\nxd\nxf");

        for c in grid.iter_mut() {
            c.make_ascii_uppercase();
        }
        assert_eq!(grid.from_ascii_to_string(), "XB\nXD\nXF");

        assert_eq!(
            grid.iter_pos().map(|(p, &c)| (p, c)).collect::<Vec<_>>(),
            vec![
                ((0, 0), b'X'),
                ((0, 1), b'B'),
                ((1, 0), b'X'),
                ((1, 1), b'D'),
                ((2, 0), b'X'),
                ((2, 1), b'F'),
            ]
        );

        for ((r, c), x) in grid.iter_pos_mut() {
            if r == c {
                *x = b'.';
            }
        }
        assert_eq!(grid.from_ascii_to_string(), ".B\nX.\nXF");

        assert_eq!(grid.into_iter().collect::<Vec<_>>(), b".BX.XF");
    }
}
