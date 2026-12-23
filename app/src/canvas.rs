//! Draws the device's 320 × 240 screen onto an HTML canvas.
use bioreso_core::screen::{Page, Screen, HEIGHT, WIDTH};
use bioreso_core::Status;
use embedded_graphics::{pixelcolor::Rgb565, prelude::*, primitives::Rectangle};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

pub struct Mirror {
    screen: Screen,
    frame: Frame,
}

struct Frame {
    rgba: Vec<u8>,
    touched: bool,
}

impl Mirror {
    pub fn new() -> Mirror {
        Mirror { screen: Screen::new(), frame: Frame { rgba: vec![255; (WIDTH * HEIGHT * 4) as usize], touched: true } }
    }

    pub fn show(&mut self, canvas: &HtmlCanvasElement, page: Page, status: &Status, now_us: u64) {
        let Ok(()) = self.screen.draw(&mut self.frame, page, status, now_us);
        if !core::mem::take(&mut self.frame.touched) {
            return;
        }
        let context = canvas.get_context("2d").ok().flatten().and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok());
        let image = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&self.frame.rgba), WIDTH, HEIGHT);
        if let (Some(c), Ok(i)) = (context, image) {
            let _ = c.put_image_data(&i, 0.0, 0.0);
        }
    }

    /// The canvas element was replaced: send the whole frame again.
    pub fn refresh(&mut self) {
        self.frame.touched = true;
    }
}

impl OriginDimensions for Frame {
    fn size(&self) -> Size { Size::new(WIDTH, HEIGHT) }
}

impl DrawTarget for Frame {
    type Color = Rgb565;
    type Error = core::convert::Infallible;

    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb565>>>(&mut self, pixels: I) -> Result<(), Self::Error> {
        self.touched = true;
        for Pixel(p, c) in pixels {
            if Rectangle::new(Point::zero(), self.size()).contains(p) {
                let i = (p.y as u32 * WIDTH + p.x as u32) as usize * 4;
                self.rgba[i..i + 3].copy_from_slice(&[c.r() << 3 | c.r() >> 2, c.g() << 2 | c.g() >> 4, c.b() << 3 | c.b() >> 2]);
            }
        }
        Ok(())
    }
}
