use crate::geometry::{Point, Ring};

const CURVE_POINTS: i32 = 16;
const BEND: f64 = 0.5;
const CONTROL_PART: f64 = 0.7;
const INNER_STEPS: i32 = 48;
const CROSSING_ROUNDS: i32 = 24;
const DIFFERENCE: f64 = 1e-4;
const WIDEST_BASE_PART: f64 = 0.45;

/// How the tail curves on its way to the tip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bend {
    Straight,
    Clockwise,
    Counterclockwise,
}

/// The tail of a balloon. It starts at the outline of the body and points away from its center.
/// Its middle line is a curve to the tip. `curl` moves the tip to the clockwise side, as a part
/// of the length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tail {
    pub direction: Point,
    pub length: f64,
    pub width: f64,
    pub curl: f64,
}

/// Where a tail meets a body: the middle of its base and the two ends of the base.
struct Base {
    middle: Point,
    before: Point,
    after: Point,
    start: f64,
    end: f64,
}

impl Tail {
    pub fn new(direction: Point, length: f64, width: f64, bend: Bend) -> Self {
        let curl = match bend {
            Bend::Straight => 0.,
            Bend::Clockwise => BEND,
            Bend::Counterclockwise => -BEND,
        };
        Self {
            direction,
            length,
            width,
            curl,
        }
    }

    /// Returns the ring of the body with the tail on it. `body` goes clockwise on the screen
    /// around `center`.
    pub fn attach(&self, body: &Ring, center: Point) -> Ring {
        let distances = body.distances();
        let base = self.base(body, &distances, center);
        let mut points = around(body, &distances, base.end, base.start);
        let side = |part: f64, end: Point| self.side(&base, end, part);
        points.extend(self.parts().skip(1).map(|part| side(part, base.before)));
        let back: Vec<f64> = self.parts().collect();
        points.extend(
            back[1..back.len() - 1]
                .iter()
                .rev()
                .map(|part| side(*part, base.after)),
        );
        Ring(points)
    }

    /// Returns the ring of `inner`, a body that lies `gap` inside `outer`, with a tail whose sides
    /// lie `gap` inside the sides of this tail on `outer`. The tail ends where its sides reach the
    /// middle line. When the tail is too narrow for that, the ring is `inner` alone.
    pub fn attach_inside(&self, outer: &Ring, center: Point, inner: &Ring, gap: f64) -> Ring {
        let base = self.base(outer, &outer.distances(), center);
        let first = (gap / self.length).min(1.);
        let before = self.inner_side(&base, base.before, first, gap);
        let after = self.inner_side(&base, base.after, first, gap);
        if before.len() < 2 || after.len() < 2 {
            return Ring(inner.points().to_vec());
        }
        let distances = inner.distances();
        let nearest = |point: Point| nearest_distance(inner, &distances, point);
        let mut points = around(inner, &distances, nearest(after[0]), nearest(before[0]));
        points.extend(before);
        points.extend(after.into_iter().rev());
        Ring(points)
    }

    fn base(&self, body: &Ring, distances: &[f64], center: Point) -> Base {
        let perimeter = distances[distances.len() - 1];
        let middle = self.base_distance(body, distances, center);
        let half = (self.width / 2.).min(perimeter * WIDEST_BASE_PART);
        Base {
            middle: body.point_at(distances, middle),
            before: body.point_at(distances, middle - half),
            after: body.point_at(distances, middle + half),
            start: middle - half,
            end: middle + half,
        }
    }

    /// Returns the point at `part` on the side of the tail that starts at `end` of the base.
    fn side(&self, base: &Base, end: Point, part: f64) -> Point {
        self.axis(base.middle, part) + self.turn(end - base.middle, part) * (1. - part)
    }

    /// Returns the points of the line that lies `gap` inside the side that starts at `end`, from
    /// `first` up to the middle line of the tail.
    fn inner_side(&self, base: &Base, end: Point, first: f64, gap: f64) -> Vec<Point> {
        let inside = |part: f64| {
            let point = self.side(base, end, part);
            let toward = self.axis(base.middle, part) - point;
            let step =
                self.side(base, end, part + DIFFERENCE) - self.side(base, end, part - DIFFERENCE);
            let normal = step.turned().unit();
            let normal = if normal.dot(toward) < 0. {
                normal * -1.
            } else {
                normal
            };
            let moved = point + normal * gap;
            (
                moved,
                (moved - self.axis(base.middle, part)).dot(point - self.axis(base.middle, part)),
            )
        };
        let mut points = Vec::new();
        let mut last_inside = None;
        for step in 0..=INNER_STEPS {
            let part = first + (1. - first) * f64::from(step) / f64::from(INNER_STEPS);
            let (moved, room) = inside(part);
            if room <= 0. {
                if let Some(previous) = last_inside {
                    points.push(self.crossing(&inside, previous, part));
                }
                return points;
            }
            points.push(moved);
            last_inside = Some(part);
        }
        points
    }

    /// Returns the point between `from` and `to` where the inner side reaches the middle line.
    fn crossing(&self, inside: &impl Fn(f64) -> (Point, f64), from: f64, to: f64) -> Point {
        let (mut low, mut high) = (from, to);
        for _ in 0..CROSSING_ROUNDS {
            let middle = (low + high) / 2.;
            if inside(middle).1 > 0. {
                low = middle;
            } else {
                high = middle;
            }
        }
        inside(low).0
    }

    /// Returns the parts from 0 to 1, as many as the curve needs.
    fn parts(&self) -> impl Iterator<Item = f64> {
        let steps = if self.curl == 0. { 1 } else { CURVE_POINTS };
        (0..=steps).map(move |step| f64::from(step) / f64::from(steps))
    }

    /// Returns the point at `part`, from 0 to 1, on the middle line of the tail. The line leaves
    /// the body in the direction of the tail and bends to one side in a single arc. The tip is
    /// the length of the tail away from the base.
    fn axis(&self, base: Point, part: f64) -> Point {
        let [start, control, tip] = self.controls(base);
        let rest = 1. - part;
        start * (rest * rest) + control * (2. * rest * part) + tip * (part * part)
    }

    fn controls(&self, base: Point) -> [Point; 3] {
        let forward = (1. - self.curl * self.curl).max(0.).sqrt() * self.length;
        let tip =
            base + self.direction * forward + self.direction.turned() * (self.curl * self.length);
        [base, base + self.direction * (forward * CONTROL_PART), tip]
    }

    /// Returns the vector turned as far as the middle line turns from its start to `part`.
    fn turn(&self, vector: Point, part: f64) -> Point {
        let (start, here) = (self.heading(0.).unit(), self.heading(part).unit());
        let (cosine, sine) = if here == Point::new(0., 0.) {
            (1., 0.)
        } else {
            (start.dot(here), start.cross(here))
        };
        Point::new(
            vector.x * cosine - vector.y * sine,
            vector.x * sine + vector.y * cosine,
        )
    }

    /// Returns the direction of the middle line at `part`, from 0 to 1.
    fn heading(&self, part: f64) -> Point {
        let [start, control, tip] = self.controls(Point::new(0., 0.));
        (control - start) * (2. * (1. - part)) + (tip - control) * (2. * part)
    }

    /// Returns the distance along `body` to the point where the ray from `center` in the
    /// direction of the tail leaves the body.
    fn base_distance(&self, body: &Ring, distances: &[f64], center: Point) -> f64 {
        let direction = self.direction;
        let mut found: Option<(f64, f64)> = None;
        for (index, start) in body.points().iter().enumerate() {
            let step = body.next(index) - *start;
            let turn = direction.cross(step);
            if turn.abs() < 1e-12 {
                continue;
            }
            let offset = *start - center;
            let reach = offset.cross(step) / turn;
            let part = offset.cross(direction) / turn;
            if reach > 0. && (0.0..=1.).contains(&part) && found.is_none_or(|(far, _)| reach > far)
            {
                found = Some((reach, distances[index] + part * step.length()));
            }
        }
        found.map_or(0., |(_, distance)| distance)
    }
}

/// Returns the points of `ring` from the distance `from` forward to the distance `to`, with the
/// points at both distances.
fn around(ring: &Ring, distances: &[f64], from: f64, to: f64) -> Vec<Point> {
    let perimeter = distances[distances.len() - 1].max(1e-12);
    let length = (to - from).rem_euclid(perimeter);
    let mut inside: Vec<(f64, Point)> = ring
        .points()
        .iter()
        .zip(distances)
        .map(|(point, distance)| ((distance - from).rem_euclid(perimeter), *point))
        .filter(|(passed, _)| *passed > 0. && *passed < length)
        .collect();
    inside.sort_by(|first, second| first.0.total_cmp(&second.0));
    let mut points = vec![ring.point_at(distances, from)];
    points.extend(inside.into_iter().map(|(_, point)| point));
    points.push(ring.point_at(distances, to));
    points
}

/// Returns the distance along `ring` to its point nearest to `target`.
fn nearest_distance(ring: &Ring, distances: &[f64], target: Point) -> f64 {
    ring.points()
        .iter()
        .zip(distances)
        .min_by(|first, second| {
            first
                .0
                .distance(target)
                .total_cmp(&second.0.distance(target))
        })
        .map_or(0., |(_, distance)| *distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Body, Kind};
    use crate::geometry::Rect;

    const CENTER: Point = Point::new(100., 50.);

    fn ellipse() -> Ring {
        Body {
            rect: Rect {
                left: 0.,
                top: 0.,
                right: 200.,
                bottom: 100.,
            },
            kind: Kind::Ellipse,
        }
        .plain()
    }

    fn tail(degrees: f64, bend: Bend) -> Tail {
        Tail::new(Point::at_angle(degrees.to_radians(), 1.), 30., 20., bend)
    }

    fn tip(ring: &Ring, direction: Point) -> Point {
        let reach = |point: &Point| (*point - CENTER).cross(direction.turned());
        ring.points()
            .iter()
            .copied()
            .max_by(|first, second| reach(first).total_cmp(&reach(second)))
            .unwrap()
    }

    // まっすぐなしっぽの先は、本体の輪郭から向きの方へ、しっぽの長さだけ離れている。
    #[test]
    fn tip_of_a_straight_tail_is_its_length_away_from_the_body() {
        for (degrees, tip_at) in [
            (0., Point::new(230., 50.)),
            (90., Point::new(100., 130.)),
            (180., Point::new(-30., 50.)),
            (270., Point::new(100., -30.)),
        ] {
            let tail = tail(degrees, Bend::Straight);
            let ring = tail.attach(&ellipse(), CENTER);

            assert!(tip(&ring, tail.direction).distance(tip_at) < 1e-9);
        }
    }

    // しっぽの根元の2点は、本体の輪郭に沿って、根元の幅だけ離れている。楕円の端では、その弦は幅より短い。
    #[test]
    fn base_of_a_tail_spans_its_width_along_the_body() {
        let ring = tail(0., Bend::Straight).attach(&ellipse(), CENTER);
        let points = ring.points();
        let (after, before) = (points[0], points[points.len() - 2]);

        assert!((after.distance(before) - 50. * (0.4_f64).sin()).abs() < 0.1);
        assert!(after.y > 50. && before.y < 50.);
    }

    // 丸めのしっぽは、AとBで反対の側へ曲がり、先は根元からしっぽの長さだけ離れている。
    #[test]
    fn curly_tails_bend_to_opposite_sides_and_keep_their_length() {
        let forward = 30. * 0.75_f64.sqrt();
        for (bend, tip) in [
            (Bend::Clockwise, Point::new(200. + forward, 65.)),
            (Bend::Counterclockwise, Point::new(200. + forward, 35.)),
        ] {
            let ring = tail(0., bend).attach(&ellipse(), CENTER);

            assert!(ring.points().iter().any(|point| point.distance(tip) < 1e-9));
            assert!((tip.distance(Point::new(200., 50.)) - 30.).abs() < 1e-9);
        }
    }

    // しっぽの根元の幅は、輪郭の長さの45%で止まる。
    #[test]
    fn base_width_stops_at_a_part_of_the_perimeter() {
        let wide = |width| {
            Tail {
                width,
                ..tail(0., Bend::Straight)
            }
            .attach(&ellipse(), CENTER)
            .0
        };

        assert_eq!(wide(10_000.), wide(100_000.));
    }
}
