use itertools::{Itertools, iproduct};
use std::ops::{Index, IndexMut};
use std::{fmt, iter};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn dist(self, other: Self) -> u32 {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dir {
    Right,
    Down,
}

impl Dir {
    pub fn step(self, p: Point) -> Point {
        match self {
            Self::Right => Point { x: p.x + 1, y: p.y },
            Self::Down => Point { x: p.x, y: p.y + 1 },
        }
    }
}

/// Grid with graph structure, allowing for storing type `V` in
/// vertices / grid points, and for storing type `E` on edges.
///
/// Not all points on the grid need be connected.
pub struct GridGraph<V, E> {
    width: i32,
    height: i32,
    cells: Vec<u8>, // Vertex mask with padding by one cell on each side
    vertex: Vec<V>,
    right: Vec<E>,
    down: Vec<E>,
}

/// Locate byte in bitmask
#[inline]
fn locate(i: usize) -> (usize, u8) {
    (i / 8, 1 << (i % 8))
}

#[inline]
fn is_set(bits: &[u8], i: usize) -> bool {
    let (b, mask) = locate(i);
    bits[b] & mask != 0
}

#[inline]
fn assign(bits: &mut [u8], i: usize, value: bool) {
    let (b, mask) = locate(i);
    let byte = &mut bits[b];
    if value {
        *byte |= mask
    } else {
        *byte &= !mask
    };
}

impl<V, E> GridGraph<V, E>
where
    V: Default + Clone,
    E: Default + Clone,
{
    // Empty grid
    pub fn new(width: i32, height: i32, vertex_default: V, edge_default: E) -> Self {
        assert!(
            width > 0 && height > 0,
            "Width {width} and height {height} must be grater than zero"
        );
        let n = ((width + 2) * (height + 2)) as usize;
        Self {
            width,
            height,
            cells: vec![0; n],
            vertex: vec![vertex_default; n],
            right: vec![edge_default.clone(); n],
            down: vec![edge_default; n],
        }
    }
}

impl<V, E> GridGraph<V, E> {
    fn in_box(&self, p: Point) -> bool {
        0 <= p.x && p.x < self.width && 0 <= p.y && p.y < self.height
    }

    fn in_padded_box(&self, p: Point) -> bool {
        -1 <= p.x && p.x <= self.width && -1 <= p.y && p.y <= self.height
    }

    fn idx(&self, p: Point) -> usize {
        (p.y + 1) as usize * (self.width as usize + 2) + (p.x + 1) as usize
    }

    fn vertex_idx(&self, p: Point) -> Option<usize> {
        self.in_box(p)
            .then(|| self.idx(p))
            .filter(|&i| is_set(&self.cells, i))
    }

    pub fn canonical(a: Point, b: Point) -> Option<(Point, Dir)> {
        match (b.x - a.x, b.y - a.y) {
            (1, 0) => Some((a, Dir::Right)),
            (-1, 0) => Some((b, Dir::Right)),
            (0, 1) => Some((a, Dir::Down)),
            (0, -1) => Some((b, Dir::Down)),
            _ => None,
        }
    }

    fn edge_idx(&self, p: Point, d: Dir) -> Option<usize> {
        let i = self.vertex_idx(p)?;
        self.vertex_idx(d.step(p))?;
        Some(i)
    }

    fn edge_slot(&self, d: Dir) -> &Vec<E> {
        match d {
            Dir::Right => &self.right,
            Dir::Down => &self.down,
        }
    }

    fn edge_slot_mut(&mut self, d: Dir) -> &mut Vec<E> {
        match d {
            Dir::Right => &mut self.right,
            Dir::Down => &mut self.down,
        }
    }

    pub fn is_vertex(&self, p: Point) -> bool {
        self.vertex_idx(p).is_some()
    }

    /// Panics in debug if vertex not within padded region
    pub fn is_vertex_unchecked(&self, p: Point) -> bool {
        debug_assert!(self.in_padded_box(p), "{p:?} out of bounds");
        is_set(&self.cells, self.idx(p))
    }

    pub fn insert_vertex(&mut self, p: Point, value: V) -> Result<Option<V>, V> {
        if !self.in_box(p) {
            return Err(value);
        }
        let i = self.idx(p);
        let old = std::mem::replace(&mut self.vertex[i], value);
        let was_vertex = is_set(&self.cells, i);
        assign(&mut self.cells, i, true);
        Ok(was_vertex.then_some(old))
    }

    pub fn get(&self, p: Point) -> Option<&V> {
        self.vertex_idx(p).map(|i| &self.vertex[i])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut V> {
        self.vertex_idx(p).map(|i| &mut self.vertex[i])
    }
    pub fn edge(&self, a: Point, b: Point) -> Option<&E> {
        let (p, d) = Self::canonical(a, b)?;
        self.edge_idx(p, d).map(|i| &self.edge_slot(d)[i])
    }

    pub fn edge_mut(&mut self, a: Point, b: Point) -> Option<&mut E> {
        let (p, d) = Self::canonical(a, b)?;
        let i = self.edge_idx(p, d)?;
        Some(&mut self.edge_slot_mut(d)[i])
    }

    fn incident(p: Point) -> [(Point, Point, Dir); 4] {
        let Point { x, y } = p;
        let r = Point { x: x + 1, y };
        let l = Point { x: x - 1, y };
        let d = Point { x, y: y + 1 };
        let u = Point { x, y: y - 1 };
        [
            (r, p, Dir::Right),
            (l, l, Dir::Right),
            (d, p, Dir::Down),
            (u, u, Dir::Down),
        ]
    }

    pub fn neighbours(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        debug_assert!(self.is_vertex(p), "{p:?} is not a vertex");
        Self::incident(p)
            .into_iter()
            .map(move |(q, ..)| q)
            .filter(move |&q| self.is_vertex_unchecked(q))
    }

    pub fn edges_of(&self, p: Point) -> impl Iterator<Item = (Point, &E)> + '_ {
        debug_assert!(self.is_vertex(p), "{p:?} is not a vertex");
        Self::incident(p)
            .into_iter()
            .filter(move |&(q, _, _)| is_set(&self.cells, self.idx(q)))
            .map(move |(q, owner, d)| (q, &self.edge_slot(d)[self.idx(owner)]))
    }

    pub fn edges_of_mut(&mut self, p: Point) -> impl Iterator<Item = (Point, &mut E)> + '_ {
        debug_assert!(self.is_vertex(p), "{p:?} is not a vertex");
        let Point { x, y } = p;
        let i = self.idx(p);
        let stride = (self.width + 2) as usize;

        // The four edges are right[i - 1], right[i], down[i - stride], down[i].
        // split_at_mut proves to the borrow checker that each pair is disjoint.
        let (right_lo, right_hi) = self.right.split_at_mut(i);
        let (down_lo, down_hi) = self.down.split_at_mut(i);

        [
            (i + 1, Point { x: x + 1, y }, &mut right_hi[0]),
            (i - 1, Point { x: x - 1, y }, &mut right_lo[i - 1]),
            (i + stride, Point { x, y: y + 1 }, &mut down_hi[0]),
            (i - stride, Point { x, y: y - 1 }, &mut down_lo[i - stride]),
        ]
        .into_iter()
        .filter(|(j, ..)| is_set(&self.cells, *j))
        .map(|(_, q, e)| (q, e))
    }
}

impl<V, E> Index<Point> for GridGraph<V, E> {
    type Output = V;
    fn index(&self, p: Point) -> &V {
        debug_assert!(self.is_vertex(p), "{p:?} is not a vertex");
        &self.vertex[self.idx(p)]
    }
}

impl<V, E> IndexMut<Point> for GridGraph<V, E> {
    fn index_mut(&mut self, p: Point) -> &mut V {
        debug_assert!(self.is_vertex(p), "{p:?} is not a vertex");
        let i = self.idx(p);
        &mut self.vertex[i]
    }
}

impl<V, E> Index<(Point, Dir)> for GridGraph<V, E> {
    type Output = E;
    fn index(&self, (p, d): (Point, Dir)) -> &E {
        debug_assert!(
            self.edge_idx(p, d).is_some(),
            "({p:?}, {d:?}) is not an edge"
        );
        &self.edge_slot(d)[self.idx(p)]
    }
}

impl<V, E> IndexMut<(Point, Dir)> for GridGraph<V, E> {
    fn index_mut(&mut self, (p, d): (Point, Dir)) -> &mut E {
        debug_assert!(
            self.edge_idx(p, d).is_some(),
            "({p:?}, {d:?}) is not an edge"
        );
        let i = self.idx(p);
        &mut self.edge_slot_mut(d)[i]
    }
}

/// `s` centred in `width` columns, padded with `fill`.
fn center(s: &str, width: usize, fill: char) -> String {
    let pad = width.saturating_sub(s.chars().count());
    let (l, r) = (pad / 2, pad - pad / 2);
    let fill = |n| std::iter::repeat_n(fill, n);
    fill(l).chain(s.chars()).chain(fill(r)).collect()
}

impl<V, E> GridGraph<V, E> {
    fn render(
        &self,
        f: &mut fmt::Formatter<'_>,
        show_v: impl Fn(&V) -> String,
        show_e: impl Fn(&E) -> String,
    ) -> fmt::Result {
        let (w, h) = (self.width, self.height);
        let p = |x, y| Point { x, y };
        let vertex = |x, y| self.get(p(x, y)).map_or_else(String::new, &show_v);
        let right = |x, y| self.edge(p(x, y), p(x + 1, y)).map(&show_e);
        let down = |x, y| self.edge(p(x, y), p(x, y + 1)).map(&show_e);

        let col_width = iproduct!(0..h, 0..w)
            .flat_map(|(y, x)| [Some(vertex(x, y)), right(x, y), down(x, y)])
            .flatten()
            .map(|s| s.chars().count())
            .fold(1, usize::max);
        let cell = col_width + 2;

        let border = |[left, mid, end]: [char; 3], seg: &dyn Fn(i32) -> String| {
            let junction = center(&mid.to_string(), col_width, '─');
            let body: String = Itertools::intersperse((0..w).map(seg), junction).collect();
            format!("{left}{body}{end}")
        };
        let plain = |_| "─".repeat(cell);

        let row = |y| {
            let cells = (0..w).map(|x| center(&vertex(x, y), cell, ' '));
            let walls = (1..w).map(|x| {
                let wall = right(x - 1, y).unwrap_or_else(|| "│".into());
                center(&wall, col_width, ' ')
            });
            format!("│{}│", cells.interleave(walls).collect::<String>())
        };
        let below = |y| {
            border(['├', '┼', '┤'], &|x| {
                down(x, y).map_or_else(|| "─".repeat(cell), |e| center(&e, cell, '─'))
            })
        };

        let lines = iter::once(border(['┌', '┬', '┐'], &plain))
            .chain((0..h).map(row).interleave((0..h - 1).map(below)))
            .chain(iter::once(border(['└', '┴', '┘'], &plain)));
        for line in Itertools::intersperse(lines, "\n".to_string()) {
            f.write_str(&line)?;
        }
        Ok(())
    }
}

impl<V: fmt::Display, E: fmt::Display> fmt::Display for GridGraph<V, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.render(f, |v| v.to_string(), |e| e.to_string())
    }
}

impl<V: fmt::Debug, E: fmt::Debug> fmt::Debug for GridGraph<V, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.render(f, |v| format!("{v:?}"), |e| format!("{e:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    #[test]
    fn checked_access() {
        let mut g: GridGraph<u32, f32> = GridGraph::new(4, 3, u32::default(), f32::default());
        for (x, y) in [(0, 0), (1, 0), (1, 1)] {
            assert_eq!(g.insert_vertex(p(x, y), 0), Ok(None));
        }
        *g.get_mut(p(1, 0)).unwrap() = 7;
        assert_eq!(g[p(1, 0)], 7);
        assert_eq!(g.insert_vertex(p(1, 0), 8), Ok(Some(7)));
        assert_eq!(g[p(1, 0)], 8);
        assert_eq!(g.insert_vertex(p(4, 0), 9), Err(9));
        assert_eq!(g.get(p(2, 0)), None);
        assert_eq!(g.get(p(9, 0)), None);

        *g.edge_mut(p(1, 1), p(1, 0)).unwrap() = 2.5;
        assert_eq!(g.edge(p(1, 0), p(1, 1)), Some(&2.5));
        assert_eq!(g[(p(1, 0), Dir::Down)], 2.5);
        assert_eq!(g.edge(p(1, 0), p(2, 0)), None);
        assert_eq!(g.edge(p(0, 0), p(1, 1)), None);

        let mut n: Vec<_> = g.neighbours(p(1, 0)).collect();
        n.sort_by_key(|q| (q.y, q.x));
        assert_eq!(n, vec![p(0, 0), p(1, 1)]);
    }

    #[test]
    fn edges_of_vertex() {
        let mut g: GridGraph<(), i32> = GridGraph::new(3, 2, (), i32::default());
        for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            g.insert_vertex(p(x, y), ()).unwrap();
        }
        for (q, e) in g.edges_of_mut(p(0, 0)) {
            *e = q.x * 10 + q.y + 1;
        }

        let at =
            |g: &GridGraph<(), i32>, v| -> Vec<_> { g.edges_of(v).map(|(q, &e)| (q, e)).collect() };
        assert_eq!(at(&g, p(0, 0)), vec![(p(1, 0), 11), (p(0, 1), 2)]);
        assert_eq!(at(&g, p(1, 0)), vec![(p(0, 0), 11), (p(1, 1), 0)]);
        assert_eq!(at(&g, p(0, 1)), vec![(p(1, 1), 0), (p(0, 0), 2)]);
        assert_eq!(g.edge(p(0, 1), p(0, 0)), Some(&2));
    }

    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "not a vertex"))]
    fn neighbors_of_non_vertex() {
        let g: GridGraph<(), ()> = GridGraph::new(3, 2, (), ());
        let _ = g.neighbours(p(1, 1)).count();
    }

    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "not a vertex"))]
    fn index_absent_vertex() {
        let g: GridGraph<u32, f32> = GridGraph::new(4, 3, 0, 0.0);
        let _ = g[p(2, 2)];
    }

    #[test]
    fn display_and_debug() {
        let mut g: GridGraph<i32, i32> = GridGraph::new(3, 2, 0, 0);
        for (x, y, v) in [(0, 0, 1), (1, 0, 2), (0, 1, 3)] {
            g.insert_vertex(p(x, y), v).unwrap();
        }
        *g.edge_mut(p(0, 0), p(1, 0)).unwrap() = 5;
        *g.edge_mut(p(0, 0), p(0, 1)).unwrap() = 7;
        let expected = "\
┌───┬───┬───┐
│ 1 5 2 │   │
├─7─┼───┼───┤
│ 3 │   │   │
└───┴───┴───┘";
        assert_eq!(g.to_string(), expected, "\n{g}");

        let mut g: GridGraph<char, u8> = GridGraph::new(2, 1, ' ', 0);
        g.insert_vertex(p(0, 0), 'a').unwrap();
        g.insert_vertex(p(1, 0), 'b').unwrap();
        let expected = "\
┌──────┬──────┐
│ 'a'  0  'b' │
└──────┴──────┘";
        assert_eq!(format!("{g:?}"), expected, "\n{g:?}");
    }
}
