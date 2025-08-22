 use geo::{Line, Point};
// use geo::algorithm::Euclidean;
use geo::{Distance, Euclidean}; // <- new imports, replaces EuclideanDistance

fn distance(point: (f64, f64), line: &Line<f64>) -> f64 {
    let p = Point::from(point);
    Euclidean.distance(&p, line)
}

// Douglas-Peucker algorithm implementation
pub fn douglas_peucker(points: &[(f64, f64)], epsilon: f64) -> Vec<(f64, f64)> {
    // do some sanity checks
    if points.len() <= 2 {
        return points.to_vec();
    }


    let first = points[0];
    let last = points[points.len() - 1];
    let baseline: Line<f64> = Line::new(Point::from(first), Point::from(last));

    // find point longest away from line
    let mut max_distance: f64     = 0.0;
    let mut farthest_point_idx: usize = 0;
    for (i, p) in points.iter().enumerate().skip(1).take(points.len().saturating_sub(2)) {
        let d = distance(*p, &baseline);   
        if d > max_distance {
            max_distance = d;
            farthest_point_idx = i;
        }
    }

    if max_distance < epsilon {
        // all points are within epsilon, return
        return vec![*points.first().unwrap(), *points.last().unwrap()];
    } 

    let mut left_split = douglas_peucker(&points[..=farthest_point_idx], epsilon);
    let right_split = douglas_peucker(&points[farthest_point_idx..], epsilon);

    left_split.pop(); // remove last point of left split to avoid duplication

    let mut result = Vec::with_capacity(left_split.len() + right_split.len() - 1);
    result.extend(left_split);
    result.extend(right_split);

    return result;

}
