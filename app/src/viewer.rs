//! The turning body on the point map: drawing, dragging and tapping.
use crate::{
    atlas::{points, Closed, Rule, CENTRES, MERIDIANS},
    body::{bodies, mirrored, Body, Camera, Picture, Sex, Sign, BLUE, HEIGHT, INK, PAPER, RED, V3, WHOLE, WIDTH},
    App,
};
use leptos::{ev::PointerEvent, html::Canvas, prelude::*};
use std::{cell::RefCell, f32::consts::PI};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, ImageData};

/// What is looked at: a point of the standard or a centre of tradition.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pick {
    Point(usize),
    Centre(usize),
    /// A vertex of the shared mesh: the person's own place, on one side only.
    Own(usize),
}

#[derive(Clone, Copy)]
pub struct Scene {
    pub sex: RwSignal<Sex>,
    pub camera: RwSignal<Camera>,
    pub pick: RwSignal<Pick>,
    /// What the filters leave on the body.
    pub shown: Memo<Vec<Pick>>,
    /// Whether a tap on bare skin chooses that place.
    pub free: bool,
}

const CLOSEST: f32 = 6.0;
/// Shows about a third of the body.
const CLEAR: f32 = 1.5;
/// Codes are written beside the points from this scale on.
const CODES_FROM: f32 = 2.2;

impl Pick {
    pub fn at(self, b: &Body) -> V3 {
        match self {
            Pick::Point(i) => b.points[i],
            Pick::Centre(i) => CENTRES[i].at(b),
            Pick::Own(i) => b.vertex(i),
        }
    }

    fn paired(self) -> bool { matches!(self, Pick::Point(i) if points()[i].paired()) }

    pub fn code(self, english: bool) -> String {
        match self {
            Pick::Point(i) => points()[i].code.into(),
            Pick::Centre(i) => CENTRES[i].code(english),
            Pick::Own(_) => if english { "mine".into() } else { "моє".into() },
        }
    }
}

/// The standard point closest to a place, on either side, and the way to it in mm.
pub fn closest(b: &Body, at: V3) -> (usize, f32) {
    let left = [at[0].abs(), at[1], at[2]];
    let far = |p: &V3| p.iter().zip(left).map(|(a, b)| (a - b) * (a - b)).sum::<f32>();
    let i = (0..b.points.len()).min_by(|i, j| far(&b.points[*i]).total_cmp(&far(&b.points[*j]))).unwrap_or(0);
    (i, far(&b.points[i]).sqrt())
}

/// Not shown from close by.
fn private(r: Rule) -> bool { matches!(r, Rule::Closed(Closed::Groin | Closed::Perineum)) }

impl Scene {
    /// Turns the body so that the chosen place faces the viewer.
    pub fn choose(self, pick: Pick) {
        self.pick.set(pick);
        self.look();
    }

    /// Chooses a place and brings it close enough to make out.
    pub fn focus(self, pick: Pick) {
        self.camera.update(|c| c.scale = c.scale.max(CLEAR));
        self.choose(pick);
    }

    pub fn look(self) {
        let (b, pick) = (bodies().of(self.sex.get_untracked()), self.pick.get_untracked());
        let groin = match pick {
            Pick::Point(i) => private(points()[i].rule),
            Pick::Own(_) => private(points()[closest(b, pick.at(b)).0].rule),
            Pick::Centre(_) => false,
        };
        let scale = self.camera.with_untracked(|c| c.scale);
        let near = scale > WHOLE.scale;
        let c = STUDIO.with_borrow_mut(|s| s.picture.view_of(b, bodies(), pick.at(b), scale, near && !groin));
        // At full height only turn; closer in, tilt too and centre on the place.
        self.camera.set(if near { c } else { Camera { yaw: c.yaw, ..WHOLE } });
    }

    pub fn turn_to(self, yaw: f32) {
        self.camera.update(|c| { c.yaw = yaw; c.pitch = 0.0 });
    }

    pub fn zoom(self, by: f32) {
        let from = self.camera.with_untracked(|c| c.scale);
        let to = (from * by).clamp(WHOLE.scale, CLOSEST);
        if to <= WHOLE.scale {
            self.camera.update(|c| *c = Camera { yaw: c.yaw, ..WHOLE });
        } else {
            self.camera.update(|c| c.scale = to);
            if from <= WHOLE.scale {
                self.look();
            }
        }
    }

    fn drag(self, dx: f32, dy: f32) {
        self.camera.update(|c| {
            c.yaw = (c.yaw + dx * 0.008 + PI).rem_euclid(2.0 * PI) - PI;
            if c.scale > WHOLE.scale {
                c.centre[1] = (c.centre[1] + dy / c.scale).clamp(0.0, 1700.0);
            }
        });
    }
}

struct Studio {
    picture: Picture,
    /// Where the visible points are, for tapping.
    spots: Vec<(Pick, f32, f32)>,
    /// Fingers on the picture, and how far the first one has moved.
    fingers: Vec<(i32, f32, f32)>,
    moved: f32,
}

thread_local! {
    static STUDIO: RefCell<Studio> = RefCell::new(Studio { picture: Picture::new(), spots: vec![], fingers: vec![], moved: 0.0 });
}

fn sign(pick: Pick, clinician: bool) -> (Sign, [u8; 3], [u8; 3]) {
    match pick {
        Pick::Centre(_) | Pick::Own(_) => (Sign::Disc, [255, 196, 60], INK),
        Pick::Point(i) => match points()[i].rule {
            Rule::Allowed(_) => (Sign::Disc, PAPER, INK),
            _ if clinician && crate::care::care(&points()[i]).is_some() => (Sign::Disc, [255, 196, 60], RED),
            Rule::Closed(_) => (Sign::Cross, RED, RED),
            Rule::TooSmall => (Sign::Ring, INK, INK),
        },
    }
}

impl Studio {
    fn draw(&mut self, sex: Sex, c: &Camera, chosen: Pick, shown: &[Pick], clinician: bool) {
        let b = bodies().of(sex);
        self.picture.body(b, bodies(), c);
        if let Pick::Point(i) = chosen {
            let m = points()[i].meridian;
            for (_, course) in b.lines.iter().filter(|(k, _)| *k as usize == m) {
                self.picture.line(c, course, MERIDIANS[m].colour);
            }
        }
        self.spots.clear();
        let r = (2.6 * (c.scale / WHOLE.scale).sqrt()).clamp(3.0, 8.0) * if shown.len() < 60 { 1.6 } else { 1.0 };
        let sides = |p: Pick| { let at = p.at(b); [Some(at), p.paired().then(|| mirrored(at))].into_iter().flatten() };
        for pick in shown.iter().filter(|p| **p != chosen) {
            for at in sides(*pick) {
                if let Some(xy) = self.picture.visible(c, at) {
                    let (sign, fill, edge) = sign(*pick, clinician);
                    self.picture.sign(xy, r, sign, fill, edge);
                    self.spots.push((*pick, xy.0, xy.1));
                }
            }
        }
        for at in sides(chosen) {
            if let Some(xy) = self.picture.visible(c, at) {
                self.picture.sign(xy, r + 5.0, Sign::Disc, BLUE, PAPER);
                self.spots.push((chosen, xy.0, xy.1));
            }
        }
    }

    fn nearest(&self, x: f32, y: f32, reach: f32) -> Option<Pick> {
        self.spots.iter().map(|(p, sx, sy)| (p, (sx - x).hypot(sy - y)))
            .filter(|(_, d)| *d <= reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(p, _)| *p)
    }

    /// Codes beside the points, without piling them up.
    fn label(&self, context: &CanvasRenderingContext2d, chosen: Pick, all: bool, english: bool) {
        context.set_font("600 19px Golos, system-ui, sans-serif");
        let mut taken: Vec<(f32, f32)> = vec![];
        for (pick, x, y) in self.spots.iter().rev() {
            if *pick != chosen && (!all || taken.iter().any(|(tx, ty)| (tx - x).abs() < 66.0 && (ty - y).abs() < 24.0)) {
                continue;
            }
            taken.push((*x, *y));
            let code = pick.code(english);
            let wide = code.chars().count() as f64 * 12.0 + 10.0;
            let (x, y) = (*x as f64 + 14.0, *y as f64 - 13.0);
            let x = if x + wide > WIDTH as f64 { x - wide - 28.0 } else { x };
            context.set_fill_style_str(if *pick == chosen { "#3a36e0" } else { "rgba(255,255,255,.88)" });
            context.fill_rect(x, y, wide, 26.0);
            context.set_fill_style_str(if *pick == chosen { "#fff" } else { "#241029" });
            let _ = context.fill_text(&code, x + 5.0, y + 20.0);
        }
    }
}

#[component]
pub fn Viewer(app: App, scene: Scene) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    Effect::new(move |_| {
        let (camera, chosen, en) = (scene.camera.get(), scene.pick.get(), app.english());
        let clinician = app.clinician.get();
        let Some(context) = canvas.get().and_then(|c| c.get_context("2d").ok().flatten()).and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok()) else { return };
        STUDIO.with_borrow_mut(|s| {
            scene.shown.with(|shown| s.draw(scene.sex.get(), &camera, chosen, shown, clinician));
            if let Ok(image) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&s.picture.rgba), WIDTH as u32, HEIGHT as u32) {
                let _ = context.put_image_data(&image, 0.0, 0.0);
            }
            s.label(&context, chosen, camera.scale >= CODES_FROM, en);
        });
    });
    // Canvas pixels in one pixel of the page.
    let ratio = move || canvas.get_untracked().map_or(1.0, |c| WIDTH as f32 / c.client_width().max(1) as f32);
    let down = move |e: PointerEvent| {
        if let Some(c) = canvas.get_untracked() {
            let _ = c.set_pointer_capture(e.pointer_id());
        }
        STUDIO.with_borrow_mut(|s| {
            if e.is_primary() {
                s.fingers.clear();
                s.moved = 0.0;
            }
            s.fingers.push((e.pointer_id(), e.offset_x() as f32, e.offset_y() as f32));
        });
    };
    let drag = move |e: PointerEvent| {
        let (x, y) = (e.offset_x() as f32, e.offset_y() as f32);
        let step = STUDIO.with_borrow_mut(|s| {
            let spread = |f: &[(i32, f32, f32)]| if let [a, b] = f { (a.1 - b.1).hypot(a.2 - b.2) } else { 0.0 };
            let before = spread(&s.fingers);
            let f = s.fingers.iter_mut().find(|f| f.0 == e.pointer_id())?;
            let (dx, dy) = (x - f.1, y - f.2);
            (f.1, f.2) = (x, y);
            s.moved += dx.abs() + dy.abs();
            let after = spread(&s.fingers);
            Some((dx, dy, (before > 20.0 && after > 20.0).then(|| after / before), s.moved))
        });
        match step {
            Some((_, _, Some(by), _)) => scene.zoom(by),
            // A tap is never perfectly still.
            Some((dx, dy, None, moved)) if moved > 6.0 => scene.drag(dx * ratio(), dy * ratio()),
            _ => {}
        }
    };
    let up = move |e: PointerEvent| {
        let k = ratio();
        let tapped = STUDIO.with_borrow_mut(|s| {
            let single = s.fingers.len() == 1 && s.moved <= 6.0;
            s.fingers.retain(|f| f.0 != e.pointer_id());
            let (x, y) = (e.offset_x() as f32 * k, e.offset_y() as f32 * k);
            single.then(|| s.nearest(x, y, 20.0 * k).or_else(|| {
                let b = bodies().of(scene.sex.get_untracked());
                scene.free.then(|| s.picture.touched(b, &scene.camera.get_untracked(), x, y)).flatten().map(Pick::Own)
            })).flatten()
        });
        match tapped {
            // On a whole body the points are too small to be sure of the tap.
            Some(p) if scene.camera.with_untracked(|c| c.scale <= WHOLE.scale) => scene.focus(p),
            Some(p) => scene.pick.set(p),
            None => {}
        }
    };
    let lost = move |e: PointerEvent| STUDIO.with_borrow_mut(|s| s.fingers.retain(|f| f.0 != e.pointer_id()));
    let whole = Memo::new(move |_| scene.camera.with(|c| c.scale <= WHOLE.scale));
    view! {
        <div class="viewer">
            <canvas node_ref=canvas width=WIDTH height=HEIGHT class:near=move || !whole.get() role="img"
                aria-label=move || app.t("Модель тіла з точками. Проведіть убік, щоб повернути.", "Body model with points. Drag sideways to turn it.")
                on:pointerdown=down on:pointermove=drag on:pointerup=up on:pointercancel=lost></canvas>
            <div class="lens">
                <button aria-label=move || app.t("Наблизити", "Zoom in") on:click=move |_| scene.zoom(1.7)>"+"</button>
                <button aria-label=move || app.t("Віддалити", "Zoom out") disabled=move || whole.get() on:click=move |_| scene.zoom(1.0 / 1.7)>"−"</button>
            </div>
            <div class="pick">
                {[(0.0, "Спереду", "Front"), (PI, "Ззаду", "Back")].map(|(yaw, uk, en)| view! {
                    <button on:click=move |_| scene.turn_to(yaw)>{move || app.t(uk, en)}</button>
                })}
                <button disabled=move || whole.get() on:click=move |_| scene.zoom(0.0)>{move || app.t("Усе тіло", "Whole body")}</button>
            </div>
            <p class="small">{move || app.t("Проведіть убік, щоб повернути. Торкніться точки, щоб дізнатися про неї.", "Drag sideways to turn. Tap a point to learn about it.")}</p>
        </div>
    }
}
