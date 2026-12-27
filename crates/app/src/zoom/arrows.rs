//! Which thing an arrow selects. All of it is measured on the floor and not on screen (D-150).

use service::world::Place;

use super::camera::Point;

/// The way of an arrow on the floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arrow {
    Left,
    Right,
    Back,
    Front,
}

/// How much more the way across counts than the way along.
const ACROSS: f64 = 2.0;
/// Nearer to each other than this, two ways are as long.
const ALIKE: f64 = 1e-6;

/// Which of the things in these places on one floor is the next one from this place that way: of
/// those within 45 degrees the nearest, and if there is none, of all that way.
pub(super) fn next(all: &[Place], from: Place, arrow: Arrow) -> Option<usize> {
    let from = middle(from);
    let ways = all.iter().enumerate().map(|(i, to)| {
        let to = middle(*to);
        let [x, y] = [to[0] - from[0], to[1] - from[1]];
        let (along, across) = match arrow {
            Arrow::Left => (-x, y),
            Arrow::Right => (x, y),
            Arrow::Back => (-y, x),
            Arrow::Front => (y, x),
        };
        (i, along, across.abs())
    });
    let that_way: Vec<_> = ways.filter(|(_, along, _)| *along > ALIKE).collect();
    let far = |(i, along, across): &(usize, f64, f64)| (*i, along + ACROSS * across);
    let ahead = that_way.iter();
    let ahead = ahead.filter(|(_, along, across)| *across <= along + ALIKE);
    least(ahead.map(far)).or_else(|| least(that_way.iter().map(far)))
}

/// Which of them has its middle nearest to this point.
pub(super) fn nearest(all: &[Place], to: Point) -> Option<usize> {
    least(all.iter().enumerate().map(|(i, it)| {
        let at = middle(*it);
        (i, (at[0] - to[0]).hypot(at[1] - to[1]))
    }))
}

/// The first of those that are nearest.
fn least(all: impl Iterator<Item = (usize, f64)>) -> Option<usize> {
    let least = all.reduce(|least, it| if it.1 < least.1 - ALIKE { it } else { least });
    least.map(|(i, _)| i)
}

fn middle(of: Place) -> Point {
    [of.x + of.width / 2.0, of.y + of.depth / 2.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Things of different sizes with their middles here.
    fn places(middles: &[Point]) -> Vec<Place> {
        let sized = middles.iter().enumerate().map(|(i, [x, y])| {
            let width = 1.0 + i as f64;
            let depth = 0.6 * width;
            Place {
                x: x - width / 2.0,
                y: y - depth / 2.0,
                width,
                depth,
                height: 1.0,
            }
        });
        sized.collect()
    }

    fn right_of(middles: &[Point]) -> Option<usize> {
        let from = places(&[[50.0, 30.0]])[0];
        next(&places(middles), from, Arrow::Right)
    }

    #[test]
    fn the_way_across_counts_twice() {
        // 10 + 2 × 4 = 18 against 17, and against 19.
        assert_eq!(right_of(&[[60.0, 34.0], [67.0, 30.0]]), Some(1));
        assert_eq!(right_of(&[[60.0, 26.0], [69.0, 30.0]]), Some(0));
    }

    #[test]
    fn those_within_45_degrees_come_first() {
        // One a little beside that and near, and one far away.
        assert_eq!(right_of(&[[52.0, 32.1], [90.0, 30.0]]), Some(1));
        assert_eq!(
            right_of(&[[52.0, 32.0], [90.0, 30.0]]),
            Some(0),
            "just in it"
        );
        assert_eq!(
            right_of(&[[52.0, 32.1], [51.0, 40.0]]),
            Some(0),
            "none in it"
        );
        assert_eq!(
            right_of(&[[50.0, 40.0], [40.0, 30.0]]),
            None,
            "none that way"
        );
    }

    #[test]
    fn of_two_as_near_it_is_the_first() {
        for off in [0.0, 1e-9, -1e-9] {
            assert_eq!(right_of(&[[60.0, 33.0], [60.0 + off, 27.0]]), Some(0));
            let all = places(&[[60.0, 30.0], [40.0 - off, 30.0]]);
            assert_eq!(nearest(&all, [50.0, 30.0]), Some(0));
        }
        let all = places(&[[60.0, 30.0], [40.1, 30.0]]);
        assert_eq!(nearest(&all, [50.0, 30.0]), Some(1));
    }

    #[test]
    fn each_arrow_has_its_way() {
        let all = places(&[[40.0, 30.0], [60.0, 30.0], [50.0, 20.0], [50.0, 40.0]]);
        let from = places(&[[50.0, 30.0]])[0];
        for (i, arrow) in [Arrow::Left, Arrow::Right, Arrow::Back, Arrow::Front]
            .into_iter()
            .enumerate()
        {
            assert_eq!(next(&all, from, arrow), Some(i), "{arrow:?}");
        }
    }
}
