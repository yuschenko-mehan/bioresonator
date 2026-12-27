//! The two body models and a small software renderer for them.
//!
//! Both bodies share one mesh, so a point keeps its place on the skin when the
//! model changes. `tools/body` builds `body.bin`; its header describes the file.
use std::sync::OnceLock;

pub type V3 = [f32; 3];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sex { Man, Woman }

pub struct Body {
    at: Vec<V3>,
    normals: Vec<V3>,
    /// Distance to the edge of the clothes in mm, or a colour of the eye.
    cloth: Vec<i8>,
    /// Points in the order of the atlas; paired ones on the left side only.
    pub points: Vec<V3>,
    /// Which way the skin faces at each of them.
    facing: Vec<V3>,
    /// Meridian number and the course of one stretch of it.
    pub lines: Vec<(u8, Vec<V3>)>,
}

pub struct Bodies {
    triangles: Vec<[u16; 3]>,
    man: Body,
    woman: Body,
}

const EYE_WHITE: i8 = -128;
const EYE_IRIS: i8 = -127;
pub const POINTS: usize = 361;

struct Reader(&'static [u8]);

impl Reader {
    fn take(&mut self, n: usize) -> &'static [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    fn u16(&mut self) -> usize { let b = self.take(2); u16::from_le_bytes([b[0], b[1]]) as usize }
    /// Tenths of a millimetre.
    fn v3(&mut self) -> V3 { std::array::from_fn(|_| self.u16() as u16 as i16 as f32 / 10.0) }
    fn v3s(&mut self, n: usize) -> Vec<V3> { (0..n).map(|_| self.v3()).collect() }
}

pub fn bodies() -> &'static Bodies {
    static BODIES: OnceLock<Bodies> = OnceLock::new();
    BODIES.get_or_init(|| {
        let mut r = Reader(include_bytes!("../assets/body.bin"));
        let (vertices, count) = (r.u16(), r.u16());
        let triangles: Vec<[u16; 3]> = (0..count).map(|_| std::array::from_fn(|_| r.u16() as u16)).collect();
        let at = [r.v3s(vertices), r.v3s(vertices)];
        let cloth = [r.take(vertices), r.take(vertices)].map(|c| c.iter().map(|b| *b as i8).collect::<Vec<_>>());
        let (mut p, mut l) = ([vec![], vec![]], [vec![], vec![]]);
        for _ in 0..POINTS {
            p.iter_mut().for_each(|p| p.push(r.v3()));
        }
        let facing = [0, 1].map(|_| (0..POINTS).map(|_| { let b = r.take(3); unit(std::array::from_fn(|i| b[i] as i8 as f32)) }).collect());
        for _ in 0..r.u16() {
            let head = r.take(2);
            l.iter_mut().for_each(|l| l.push((head[0], r.v3s(head[1] as usize))));
        }
        let mut parts = at.into_iter().zip(cloth).zip(p).zip(facing).zip(l);
        let mut next = || {
            let ((((at, cloth), points), facing), lines) = parts.next().expect("two bodies");
            Body { normals: normals(&at, &triangles), at, cloth, points, facing, lines }
        };
        let (man, woman) = (next(), next());
        Bodies { triangles, man, woman }
    })
}

impl Bodies {
    pub fn of(&self, sex: Sex) -> &Body { match sex { Sex::Man => &self.man, Sex::Woman => &self.woman } }
}

fn sub(a: V3, b: V3) -> V3 { std::array::from_fn(|i| a[i] - b[i]) }
fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn unit(a: V3) -> V3 { let l = dot(a, a).sqrt().max(1e-6); a.map(|x| x / l) }

fn normals(at: &[V3], triangles: &[[u16; 3]]) -> Vec<V3> {
    let mut out = vec![[0.0; 3]; at.len()];
    for t in triangles {
        let [a, b, c] = t.map(|i| at[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        for i in t {
            out[*i as usize].iter_mut().zip(n).for_each(|(o, n)| *o += n);
        }
    }
    out.into_iter().map(unit).collect()
}

pub fn mirrored(p: V3) -> V3 { [-p[0], p[1], p[2]] }

impl Body {
    pub fn vertex(&self, i: usize) -> V3 { self.at[i.min(self.at.len() - 1)] }

    /// Which way the skin faces at a place: known for the points, elsewhere
    /// taken from the mesh.
    pub fn facing(&self, p: V3) -> V3 {
        let far = |q: &V3| { let d = sub(*q, p); dot(d, d) };
        let closest = |all: &[V3], normals: &[V3]| all.iter().zip(normals)
            .min_by(|a, b| far(a.0).total_cmp(&far(b.0))).map_or((0.0, [0.0, 0.0, 1.0]), |(q, n)| (far(q), *n));
        match closest(&self.points, &self.facing) {
            (d, n) if d < 1.0 => n,
            _ => closest(&self.at, &self.normals).1,
        }
    }
}

/// Looks at `centre` from the front when both angles are zero. No perspective.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    /// Pixels in one millimetre.
    pub scale: f32,
    pub centre: V3,
    /// Leaves out the right leg, which hides the inner side of the left one.
    pub one_leg: bool,
}

pub const WIDTH: usize = 640;
pub const HEIGHT: usize = 960;
pub const WHOLE: Camera = Camera { yaw: 0.0, pitch: 0.0, scale: 0.54, centre: [0.0, 855.0, 0.0], one_leg: false };

/// Below this height, in mm, the legs are apart in both models.
const KNEES_APART: f32 = 700.0;

impl Camera {
    /// Whether this camera leaves a place out.
    pub fn hides(&self, p: V3) -> bool { self.one_leg && p[0] < 0.0 && p[1] < KNEES_APART }

    /// Turns the skin at `p` towards the viewer.
    pub fn facing(p: V3, normal: V3, scale: f32) -> Camera {
        let flat = normal[0].hypot(normal[2]);
        Camera { yaw: -normal[0].atan2(normal[2]), pitch: normal[1].atan2(flat), scale, centre: p, one_leg: scale > WHOLE.scale && p[0] > 25.0 && p[1] < KNEES_APART }
    }

    fn turn(&self, v: V3) -> V3 {
        let ((sy, cy), (sp, cp)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        let (x, z) = (cy * v[0] + sy * v[2], cy * v[2] - sy * v[0]);
        [x, cp * v[1] - sp * z, sp * v[1] + cp * z]
    }

    /// Pixel and depth; a larger depth is closer to the viewer.
    pub fn project(&self, p: V3) -> V3 {
        let v = self.turn(sub(p, self.centre));
        [WIDTH as f32 / 2.0 + v[0] * self.scale, HEIGHT as f32 / 2.0 - v[1] * self.scale, v[2]]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    Disc,
    /// Not to be stimulated.
    Cross,
    Ring,
}

type Rgb = [u8; 3];
const SKIN: V3 = [240.0, 178.0, 156.0];
const CLOTH: V3 = [106.0, 78.0, 116.0];
pub const INK: Rgb = [36, 16, 41];
pub const PAPER: Rgb = [255, 255, 255];
pub const RED: Rgb = [192, 31, 58];
pub const BLUE: Rgb = [58, 54, 224];

pub struct Picture {
    pub rgba: Vec<u8>,
    depth: Vec<f32>,
}

impl Picture {
    pub fn new() -> Picture {
        Picture { rgba: vec![0; WIDTH * HEIGHT * 4], depth: vec![f32::MIN; WIDTH * HEIGHT] }
    }

    pub fn body(&mut self, b: &Body, triangles: &Bodies, c: &Camera) {
        self.rgba.fill(0);
        self.depth.fill(f32::MIN);
        let light = unit([-0.4, 0.45, 0.8]);
        let seen: Vec<(V3, f32)> = b.at.iter().zip(&b.normals)
            .map(|(p, n)| (c.project(*p), 0.52 + 0.5 * dot(c.turn(*n), light).max(-0.35))).collect();
        for t in &triangles.triangles {
            let [i, j, k] = t.map(|i| i as usize);
            if t.iter().all(|i| c.hides(b.at[*i as usize])) {
                continue;
            }
            let (p, q, r) = (seen[i].0, seen[j].0, seen[k].0);
            // Seen from behind or edge-on.
            let area = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
            if area >= 0.0 {
                continue;
            }
            let span = |a: f32, b: f32, c: f32, max: usize| {
                let (lo, hi) = (a.min(b).min(c).ceil().max(0.0), a.max(b).max(c).floor().min(max as f32 - 1.0));
                (lo <= hi).then_some((lo as usize, hi as usize))
            };
            let (Some(xs), Some(ys)) = (span(p[0], q[0], r[0], WIDTH), span(p[1], q[1], r[1], HEIGHT)) else { continue };
            for y in ys.0..=ys.1 {
                for x in xs.0..=xs.1 {
                    let (fx, fy) = (x as f32, y as f32);
                    let u = ((q[0] - fx) * (r[1] - fy) - (q[1] - fy) * (r[0] - fx)) / area;
                    let v = ((r[0] - fx) * (p[1] - fy) - (r[1] - fy) * (p[0] - fx)) / area;
                    let w = 1.0 - u - v;
                    if u < 0.0 || v < 0.0 || w < 0.0 {
                        continue;
                    }
                    let (z, at) = (u * p[2] + v * q[2] + w * r[2], y * WIDTH + x);
                    if z <= self.depth[at] {
                        continue;
                    }
                    self.depth[at] = z;
                    let shade = u * seen[i].1 + v * seen[j].1 + w * seen[k].1;
                    let edge = u * b.cloth[i] as f32 + v * b.cloth[j] as f32 + w * b.cloth[k] as f32;
                    let paint = match (b.cloth[i], b.cloth[j], b.cloth[k]) {
                        (EYE_IRIS, EYE_IRIS, EYE_IRIS) => [70.0, 50.0, 60.0],
                        (EYE_WHITE | EYE_IRIS, ..) => [250.0, 244.0, 240.0],
                        _ if edge > 0.0 => CLOTH,
                        _ => SKIN,
                    };
                    let rgb = paint.map(|v| (v * shade).clamp(0.0, 255.0) as u8);
                    self.rgba[at * 4..at * 4 + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                }
            }
        }
    }

    /// A camera from which a place can be seen: straight on, or from the side if
    /// an arm or the other leg is in the way. Leaves the body drawn from there.
    pub fn view_of(&mut self, b: &Body, all: &Bodies, p: V3, scale: f32, tilt: bool) -> Camera {
        let mut straight = Camera::facing(p, b.facing(p), scale);
        if !tilt {
            straight.pitch = 0.0;
        }
        for aside in [0.0, 0.4, -0.4, 0.8, -0.8, 1.2, -1.2, 1.5, -1.5] {
            let c = Camera { yaw: straight.yaw + aside, ..straight };
            self.body(b, all, &c);
            if self.visible(&c, p).is_some() {
                return c;
            }
        }
        straight
    }

    /// The vertex seen closest to a pixel, if there is skin under it.
    pub fn touched(&self, b: &Body, c: &Camera, x: f32, y: f32) -> Option<usize> {
        let at = (y >= 0.0 && x >= 0.0 && y < HEIGHT as f32 && x < WIDTH as f32).then_some(y as usize * WIDTH + x as usize)?;
        if self.depth[at] == f32::MIN {
            return None;
        }
        (0..b.at.len()).filter_map(|i| self.visible(c, b.at[i]).map(|(px, py)| (i, (px - x).hypot(py - y))))
            .min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }

    /// The pixel of a place on the skin, unless something is in front of it.
    pub fn visible(&self, c: &Camera, p: V3) -> Option<(f32, f32)> {
        let [x, y, z] = c.project(p);
        let inside = !c.hides(p) && x >= 0.0 && y >= 0.0 && x < WIDTH as f32 && y < HEIGHT as f32;
        // The point may lie a little under the smooth skin.
        (inside && z + 7.0 >= self.depth[y as usize * WIDTH + x as usize]).then_some((x, y))
    }

    fn blend(&mut self, x: i32, y: i32, c: Rgb, share: f32) {
        if share <= 0.0 || x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            return;
        }
        let (i, share) = ((y as usize * WIDTH + x as usize) * 4, share.min(1.0));
        let below = self.rgba[i + 3] as f32 / 255.0;
        for k in 0..3 {
            let old = self.rgba[i + k] as f32 * below + c[k] as f32 * (1.0 - below);
            self.rgba[i + k] = (old + (c[k] as f32 - old) * share) as u8;
        }
        self.rgba[i + 3] = ((below + (1.0 - below) * share) * 255.0) as u8;
    }

    pub fn sign(&mut self, (x, y): (f32, f32), r: f32, sign: Sign, fill: Rgb, edge: Rgb) {
        let reach = r.ceil() as i32 + 2;
        for py in y as i32 - reach..=y as i32 + reach {
            for px in x as i32 - reach..=x as i32 + reach {
                let (dx, dy) = (px as f32 - x, py as f32 - y);
                let d = dx.hypot(dy);
                match sign {
                    Sign::Disc => {
                        self.blend(px, py, edge, r + 1.5 - d);
                        self.blend(px, py, fill, r - 0.5 - d);
                    }
                    Sign::Ring => self.blend(px, py, edge, 1.8 - (d - r).abs()),
                    Sign::Cross => {
                        let arm = (dx - dy).abs().min((dx + dy).abs()) * 0.707;
                        let thick = 0.6 + r * 0.22;
                        if d <= r + 2.0 {
                            self.blend(px, py, PAPER, (thick + 1.6 - arm).min(r + 1.6 - d) * 0.8);
                            self.blend(px, py, fill, (thick + 0.5 - arm).min(r + 0.5 - d));
                        }
                    }
                }
            }
        }
    }

    pub fn line(&mut self, c: &Camera, course: &[V3], colour: Rgb) {
        for pair in course.windows(2) {
            let (a, b) = (c.project(pair[0]), c.project(pair[1]));
            let steps = (a[0] - b[0]).abs().max((a[1] - b[1]).abs()).ceil().clamp(1.0, 2000.0) as usize;
            for s in 0..steps {
                let t = s as f32 / steps as f32;
                let p = std::array::from_fn(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * t);
                if let Some((x, y)) = self.visible(c, p) {
                    for (ox, oy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        self.blend(x as i32 + ox, y as i32 + oy, colour, 0.75);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_bodies_are_whole_and_points_lie_on_the_skin() {
        let all = bodies();
        for (sex, tall) in [(Sex::Man, 1600.0..1800.0), (Sex::Woman, 1500.0..1700.0)] {
            let b = all.of(sex);
            let top = b.at.iter().map(|p| p[1]).fold(0.0, f32::max);
            assert!(tall.contains(&top), "{top}");
            assert_eq!(b.points.len(), POINTS);
            for (i, p) in b.points.iter().enumerate() {
                let near = b.at.iter().map(|v| dot(sub(*v, *p), sub(*v, *p))).fold(f32::MAX, f32::min).sqrt();
                assert!(near < 35.0, "{sex:?} {i} {near}");
            }
        }
    }

    #[test]
    fn the_camera_finds_a_view_of_every_point() {
        let (all, mut picture) = (bodies(), Picture::new());
        for sex in [Sex::Man, Sex::Woman] {
            // All of them take a while without optimisation.
            for i in (0..POINTS).step_by(if cfg!(debug_assertions) { 40 } else { 1 }) {
                let p = all.of(sex).points[i];
                let c = picture.view_of(all.of(sex), all, p, 3.0, true);
                // The perineum is the one place that cannot be seen on a standing body.
                assert!(picture.visible(&c, p).is_some() || i == 337, "{sex:?} {i}");
            }
        }
    }
}
