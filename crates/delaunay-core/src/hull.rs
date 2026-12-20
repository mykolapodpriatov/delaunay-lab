use crate::point::Point;
use crate::predicates::orient;

/// Andrew's monotone chain. Returns CCW hull without repeating the first point.
pub fn convex_hull(points: &[Point]) -> Vec<Point> {
    let mut pts: Vec<Point> = points.to_vec();
    pts.sort_by(|a, b| a.x.cmp(&b.x).then(a.y.cmp(&b.y)));
    pts.dedup();
    if pts.len() <= 2 {
        return pts;
    }
    let mut lower = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && orient(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && orient(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i64, y: i64) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn square_returns_four_ccw_corners() {
        let hull = convex_hull(&[p(1, 1), p(0, 0), p(1, 0), p(0, 1)]);
        assert_eq!(hull, vec![p(0, 0), p(1, 0), p(1, 1), p(0, 1)]);
    }

    #[test]
    fn collinear_returns_the_two_endpoints() {
        let hull = convex_hull(&[p(2, 0), p(0, 0), p(1, 0)]);
        assert_eq!(hull, vec![p(0, 0), p(2, 0)]);
    }

    #[test]
    fn duplicates_collapse_to_the_same_square() {
        let hull = convex_hull(&[p(0, 0), p(1, 0), p(1, 1), p(0, 1), p(0, 0), p(1, 0)]);
        assert_eq!(hull, vec![p(0, 0), p(1, 0), p(1, 1), p(0, 1)]);
    }
}
