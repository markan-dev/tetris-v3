use tetris_core::Board;
use tetris_core::arrayvec::ArrayVec;
use tetris_core::block::BlockId;
use tetris_core::math::{Point, Rect, Size};

#[derive(Clone, Debug)]
pub struct DefaultBoard;

fn line_indices<const X: usize, const Y: usize, const BLOCK_CUBE_C: usize>(
    buf: &[[Option<BlockId>; X]; Y],
) -> ArrayVec<usize, BLOCK_CUBE_C> {
    buf.iter()
        .enumerate()
        .filter_map(|(i, line)| line.iter().all(Option::is_some).then_some(i))
        .collect::<ArrayVec<_, _>>()
}

impl<const X: usize, const Y: usize, const BLOCK_CUBE_C: usize>
    Board<X, Y, BLOCK_CUBE_C> for DefaultBoard
{
    fn is_empty(&self, buf: &[[Option<BlockId>; X]; Y]) -> bool {
        buf.iter().all(|r| r.iter().all(Option::is_none))
    }

    fn points_valid(
        &self,
        buf: &[[Option<BlockId>; X]; Y],
        points: &[Point],
    ) -> bool {
        points.iter().all(|&p| {
            if Rect::new(Point::ZERO, Size::new(X, Y)).contains(p) {
                return buf[p].is_none();
            }
            false
        })
    }

    fn insert(
        &self,
        buf: &mut [[Option<BlockId>; X]; Y],
        points: [Point; BLOCK_CUBE_C],
        id: BlockId,
    ) -> ArrayVec<usize, BLOCK_CUBE_C> {
        for point in points {
            buf[point] = Some(id);
        }
        let line_indices = line_indices(buf);
        if !(line_indices.is_empty() || X == 0 || Y == 0) {
            let mut indices = line_indices.iter().rev().peekable();
            let mut destination_i = *indices.next().unwrap();

            for src_i in (0..destination_i).rev() {
                if let Some(i) = indices.peek()
                    && src_i == **i
                {
                    indices.next();
                    continue;
                }
                buf[destination_i] = buf[src_i];
                buf[src_i].fill(None);
                destination_i -= 1;
            }
            buf[0].fill(None);
        }
        line_indices
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;
    use tetris_core::{board, points};

    use super::*;

    type BoardBuf<const X: usize, const Y: usize> = [[Option<BlockId>; X]; Y];

    #[test_case(
        board![
            [. .]
            [. .]
        ],
        true;
        "empty"
    )]
    #[test_case(
        board![
            [. .]
            [2 .]
        ],
        false;
        "one_element"
    )]
    #[test_case(
        board![
            [. 4 .]
            [. . 1]
            [2 . .]
        ],
        false;
        "multiple_elements"
    )]
    fn test_is_empty<const X: usize, const Y: usize>(
        buf: BoardBuf<X, Y>,
        expected_is_empty: bool,
    ) {
        let board = &DefaultBoard as &dyn Board<X, Y, 0>;
        assert_eq!(board.is_empty(&buf), expected_is_empty);
    }

    #[test_case(
        board![
            [. 2 .]
            [. . .]
            [. 1 .]
        ],
        &points![(0, 1), (1, 1), (2, 0)],
        true;
        "valid"
    )]
    #[test_case(
        board![
            [1 2 .]
            [4 6 5]
            [. 3 .]
        ],
        &points![(0, 2), (1, 2), (2, 2)],
        false;
        "invalid"
    )]
    #[test_case(
        board![
            [. .]
            [. .]
        ],
        &points![(0, 1), (0, 2)],
        false;
        "invalid_out_of_range"
    )]
    fn test_point_valid<const X: usize, const Y: usize>(
        buf: BoardBuf<X, Y>,
        points: &[Point],
        expected_valid: bool,
    ) {
        let board = &DefaultBoard as &dyn Board<X, Y, 0>;
        assert_eq!(board.points_valid(&buf, points), expected_valid);
    }

    #[test_case(
        board![
            [. . .]
            [. . .]
            [. . .]
        ],
        points!((0, 1), (1, 1), (0, 2), (1, 2)),
        board![
            [. . .]
            [0 0 .]
            [0 0 .]
        ],
        &[];
        "no_lines"
    )]
    #[test_case(
        board![
            [1 4 .]
            [. 3 .]
            [2 . .]
        ],
        points!((1, 2), (2, 2)),
        board![
            [. . .]
            [1 4 .]
            [. 3 .]
        ],
        &[2];
        "single_line"
    )]
    #[test_case(
        board![
            [1 . 2]
            [3 . .]
            [1 . 2]
        ],
        points!((1, 0), (1, 1), (1, 2)),
        board![
            [. . .]
            [. . .]
            [3 0 .]
        ],
        &[0, 2];
        "multiple_lines"
    )]
    fn test_insert<
        const X: usize,
        const Y: usize,
        const BLOCK_CUBE_C: usize,
    >(
        mut buf: BoardBuf<X, Y>,
        points: [Point; BLOCK_CUBE_C],
        expected_buf: BoardBuf<X, Y>,
        expected_line_indices: &[usize],
    ) {
        let board = &DefaultBoard as &dyn Board<X, Y, BLOCK_CUBE_C>;
        let line_indices = board.insert(&mut buf, points, BlockId::default());
        assert_eq!(buf, expected_buf);
        assert_eq!(&line_indices, expected_line_indices);
    }
}
