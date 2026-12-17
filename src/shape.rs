use crate::body::{Body, Kind};
use crate::geometry::{Point, Rect, Ring};
use crate::noise::Noise;
use crate::tail::Tail;

const FIT_ROUNDS: i32 = 16;
const LEAST_BODY_PART: f64 = 0.2;

/// The outline of a balloon in its area, and the second outline inside it for a double border.
pub struct Shape {
    pub outer: Ring,
    pub inner: Option<Ring>,
}

/// The wobble of the outline: the noise and how deep its dents go, from 0 to 1.
pub struct Wobble<'a> {
    pub noise: &'a Noise,
    pub amount: f64,
}

/// A map that stretches each axis on its own.
struct Stretch {
    from: Rect,
    to: Rect,
}

impl Shape {
    /// Returns the balloon that fills `area`. The body gives way to the tail, so the tail keeps its
    /// length. `gap` is the distance of the second outline inside, if there is one.
    pub fn new(area: Rect, kind: Kind, tail: &Tail, wobble: &Wobble, gap: Option<f64>) -> Self {
        let body = Body {
            rect: body_rect(area, kind, tail),
            kind,
        };
        let stretch = Stretch {
            from: Rect::around(tail.attach(&body.plain(), body.rect.center()).points()),
            to: area,
        };
        let deepest = body.deepest_dent(wobble.amount);
        let center = body.rect.center();
        let outer_body = body.wobbled(wobble.noise, deepest);
        let outer = stretch.map(&tail.attach(&outer_body, center));
        let inner = gap.and_then(|gap| {
            let inner_body = inner_body(&body, gap)?.wobbled(wobble.noise, deepest);
            Some(stretch.map(&tail.attach_inside(&outer_body, center, &inner_body, gap)))
        });
        Self { outer, inner }
    }
}

/// Returns the rectangle of the body that leaves room for the tail in `area`.
fn body_rect(area: Rect, kind: Kind, tail: &Tail) -> Rect {
    let mut rect = area;
    for _ in 0..FIT_ROUNDS {
        let body = Body { rect, kind };
        let around = Rect::around(tail.attach(&body.plain(), rect.center()).points());
        rect = keep_least(
            Rect {
                left: rect.left + (area.left - around.left).max(0.),
                top: rect.top + (area.top - around.top).max(0.),
                right: rect.right - (around.right - area.right).max(0.),
                bottom: rect.bottom - (around.bottom - area.bottom).max(0.),
            },
            area,
        );
    }
    rect
}

/// Returns the rectangle, made larger around its center when it is narrower or lower than a part
/// of `area`.
fn keep_least(rect: Rect, area: Rect) -> Rect {
    let center = rect.center();
    let half_width = rect.width().max(area.width() * LEAST_BODY_PART) / 2.;
    let half_height = rect.height().max(area.height() * LEAST_BODY_PART) / 2.;
    Rect {
        left: center.x - half_width,
        top: center.y - half_height,
        right: center.x + half_width,
        bottom: center.y + half_height,
    }
}

fn inner_body(body: &Body, gap: f64) -> Option<Body> {
    let rect = body.rect.inset(gap);
    if rect.width() <= 0. || rect.height() <= 0. {
        return None;
    }
    let kind = match body.kind {
        Kind::Ellipse => Kind::Ellipse,
        Kind::RoundedRectangle { radius } => Kind::RoundedRectangle {
            radius: (radius - gap).max(0.),
        },
    };
    Some(Body { rect, kind })
}

impl Stretch {
    fn map(&self, ring: &Ring) -> Ring {
        let scale_x = self.to.width() / self.from.width().max(1e-12);
        let scale_y = self.to.height() / self.from.height().max(1e-12);
        Ring(
            ring.points()
                .iter()
                .map(|point| {
                    Point::new(
                        self.to.left + (point.x - self.from.left) * scale_x,
                        self.to.top + (point.y - self.from.top) * scale_y,
                    )
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;
    use crate::tail::Bend;

    fn area(width: f64, height: f64) -> Rect {
        Rect {
            left: 0.,
            top: 0.,
            right: width,
            bottom: height,
        }
    }

    fn tail(degrees: f64, length: f64) -> Tail {
        Tail::new(
            Point::at_angle(degrees.to_radians(), 1.),
            length,
            20.,
            Bend::Straight,
        )
    }

    fn shape(area: Rect, tail: &Tail, gap: Option<f64>) -> Shape {
        let noise = Noise::new([2., 3., 4., 5., 6.], &mut Random::new(1));
        let wobble = Wobble {
            noise: &noise,
            amount: 0.,
        };
        Shape::new(area, Kind::Ellipse, tail, &wobble, gap)
    }

    // 吹き出しは、しっぽの先まで含めて、領域いっぱいに収まる。
    #[test]
    fn balloon_fills_its_area_with_the_tail() {
        for degrees in [0., 45., 90., 200., 300.] {
            let area = area(300., 200.);
            let around = Rect::around(shape(area, &tail(degrees, 40.), None).outer.points());

            assert!((around.left - area.left).abs() < 1e-9);
            assert!((around.top - area.top).abs() < 1e-9);
            assert!((around.right - area.right).abs() < 1e-9);
            assert!((around.bottom - area.bottom).abs() < 1e-9);
        }
    }

    // 右向きのしっぽは、本体がしっぽの分だけ縮むので、指定の長さを保つ。
    #[test]
    fn tail_keeps_its_length_as_the_body_gives_way() {
        let rect = body_rect(area(300., 200.), Kind::Ellipse, &tail(0., 40.));

        assert_eq!((rect.left, rect.top, rect.bottom), (0., 0., 200.));
        assert!((rect.right - 260.).abs() < 1e-9);
    }

    // 二重線の内側の輪郭は、外側の輪郭より内側にある。
    #[test]
    fn inner_outline_lies_inside_the_outer_one() {
        let shape = shape(area(300., 200.), &tail(30., 40.), Some(6.));
        let inner = Rect::around(shape.inner.unwrap().points());

        assert!(inner.left >= 6. - 1e-9 && inner.top >= 6. - 1e-9);
        assert!(inner.right <= 294. + 1e-9 && inner.bottom <= 194. + 1e-9);
    }

    // ゆらぎがあっても、しっぽが曲がっていても、二重線の内側の輪郭は、外側の輪郭から間隔の半分より離れている。内側のしっぽの先では両側の線が交わるので、間隔は少し狭くなる。
    #[test]
    fn inner_outline_keeps_its_gap_with_wobble() {
        for (seed, bend) in (0..20).zip(
            [Bend::Straight, Bend::Clockwise, Bend::Counterclockwise]
                .into_iter()
                .cycle(),
        ) {
            for kind in [Kind::Ellipse, Kind::RoundedRectangle { radius: 16. }] {
                let tail = Tail::new(Point::at_angle(70_f64.to_radians(), 1.), 50., 24., bend);
                let noise = Noise::new([2., 3., 4., 5., 6.], &mut Random::new(seed));
                let wobble = Wobble {
                    noise: &noise,
                    amount: 1.,
                };
                let shape = Shape::new(area(200., 140.), kind, &tail, &wobble, Some(6.));
                let outer = shape.outer.points();

                for point in shape.inner.unwrap().points() {
                    let nearest = outer
                        .iter()
                        .map(|other| point.distance(*other))
                        .fold(f64::INFINITY, f64::min);
                    assert!(nearest > 6. * 0.5, "{seed} {kind:?} {bend:?} {nearest}");
                }
            }
        }
    }

    // 内側のしっぽは、短すぎるときはなくなり、本体だけの輪郭になる。
    #[test]
    fn inner_tail_disappears_when_it_is_too_short() {
        let noise = Noise::new([2., 3., 4., 5., 6.], &mut Random::new(1));
        let wobble = Wobble {
            noise: &noise,
            amount: 0.,
        };
        let inner_points = |tail: &Tail| {
            let shape = Shape::new(area(300., 200.), Kind::Ellipse, tail, &wobble, Some(6.));
            shape.inner.unwrap().points().len()
        };

        assert!(inner_points(&tail(0., 40.)) > 360);
        let narrow = Tail {
            width: 2.,
            ..tail(0., 40.)
        };
        assert_eq!(inner_points(&narrow), 360);
    }

    // 本体が内側の間隔より小さいとき、内側の輪郭はない。
    #[test]
    fn no_inner_outline_when_the_body_is_too_small() {
        assert!(
            shape(area(10., 10.), &tail(0., 2.), Some(20.))
                .inner
                .is_none()
        );
    }
}
