use alloc::{vec, vec::Vec};
use bootloader_api::info::{FrameBufferInfo, PixelFormat};
use core::fmt;
use noto_sans_mono_bitmap::{get_raster, get_raster_width, FontWeight, RasterHeight};
use spin::Mutex;

const LINE_H: usize = 16;
const PAD: usize = 6;
const FONT_H: RasterHeight = RasterHeight::Size16;

#[derive(Clone, Copy, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8);

pub const BLACK: Color = Color(10, 10, 16);
pub const WHITE: Color = Color(235, 235, 235);
pub const RED: Color = Color(255, 85, 85);
pub const GREEN: Color = Color(80, 250, 123);
pub const YELLOW: Color = Color(241, 250, 140);
pub const BLUE: Color = Color(98, 114, 255);
pub const MAGENTA: Color = Color(255, 121, 198);
pub const CYAN: Color = Color(139, 233, 253);
pub const ORANGE: Color = Color(255, 184, 108);
pub const PURPLE: Color = Color(189, 147, 249);
pub const GRAY: Color = Color(140, 140, 160);

pub struct Console {
    fb: &'static mut [u8],
    back: Vec<u8>,
    info: FrameBufferInfo,
    cw: usize,
    cols: usize,
    rows: usize,
    x: usize,
    y: usize,
    fg: Color,
    bg: Color,
    def_fg: Color,
    dmin: usize,
    dmax: usize,
}

fn blend(fg: Color, bg: Color, i: u8) -> Color {
    let m = |f: u8, b: u8| ((f as u16 * i as u16 + b as u16 * (255 - i as u16)) / 255) as u8;
    Color(m(fg.0, bg.0), m(fg.1, bg.1), m(fg.2, bg.2))
}

impl Console {
    fn new(fb: &'static mut [u8], info: FrameBufferInfo) -> Self {
        let cw = get_raster_width(FontWeight::Regular, FONT_H);
        let cols = info.width.saturating_sub(2 * PAD) / cw;
        let rows = info.height.saturating_sub(2 * PAD) / LINE_H;
        let back = vec![0u8; fb.len()];
        let mut c = Console {
            fb,
            back,
            info,
            cw,
            cols,
            rows,
            x: 0,
            y: 0,
            fg: WHITE,
            bg: BLACK,
            def_fg: WHITE,
            dmin: usize::MAX,
            dmax: 0,
        };
        c.clear();
        c
    }

    fn mark(&mut self, y0: usize, y1: usize) {
        let y1 = y1.min(self.info.height.saturating_sub(1));
        self.dmin = self.dmin.min(y0);
        self.dmax = self.dmax.max(y1);
    }

    fn put_px(&mut self, x: usize, y: usize, c: Color) {
        let bpp = self.info.bytes_per_pixel;
        let off = (y * self.info.stride + x) * bpp;
        if off + bpp > self.back.len() {
            return;
        }
        let b = &mut self.back[off..off + bpp];
        match self.info.pixel_format {
            PixelFormat::Rgb => {
                b[0] = c.0;
                b[1] = c.1;
                b[2] = c.2;
            }
            PixelFormat::Bgr => {
                b[0] = c.2;
                b[1] = c.1;
                b[2] = c.0;
            }
            PixelFormat::U8 => {
                b[0] = ((c.0 as u16 + c.1 as u16 + c.2 as u16) / 3) as u8;
            }
            _ => {
                b[0] = c.0;
                if bpp > 1 {
                    b[1] = c.1;
                }
                if bpp > 2 {
                    b[2] = c.2;
                }
            }
        }
    }

    fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, c: Color) {
        let xe = (x + w).min(self.info.width);
        let ye = (y + h).min(self.info.height);
        for yy in y..ye {
            for xx in x..xe {
                self.put_px(xx, yy, c);
            }
        }
        if ye > y {
            self.mark(y, ye - 1);
        }
    }

    fn clear(&mut self) {
        let (w, h, bg) = (self.info.width, self.info.height, self.bg);
        self.fill_rect(0, 0, w, h, bg);
        self.x = 0;
        self.y = 0;
    }

    fn cell_bg(&mut self, cx: usize, cy: usize) {
        let (px, py, cw, bg) = (PAD + cx * self.cw, PAD + cy * LINE_H, self.cw, self.bg);
        self.fill_rect(px, py, cw, LINE_H, bg);
    }

    fn draw_cell(&mut self, cx: usize, cy: usize, ch: char) {
        self.cell_bg(cx, cy);
        let (px, py) = (PAD + cx * self.cw, PAD + cy * LINE_H);
        let r = get_raster(ch, FontWeight::Regular, FONT_H)
            .or_else(|| get_raster('?', FontWeight::Regular, FONT_H));
        if let Some(r) = r {
            let (fg, bg) = (self.fg, self.bg);
            for (ry, row) in r.raster().iter().enumerate() {
                for (rx, &i) in row.iter().enumerate() {
                    if i > 0 {
                        self.put_px(px + rx, py + ry, blend(fg, bg, i));
                    }
                }
            }
        }
    }

    fn show_cursor(&mut self) {
        if self.x < self.cols {
            let (px, py, cw, c) = (PAD + self.x * self.cw, PAD + self.y * LINE_H, self.cw, self.def_fg);
            self.fill_rect(px, py + 2, cw, LINE_H - 4, c);
        }
    }

    fn hide_cursor(&mut self) {
        if self.x < self.cols {
            let (x, y) = (self.x, self.y);
            self.cell_bg(x, y);
        }
    }

    fn scroll(&mut self) {
        let rb = self.info.stride * self.info.bytes_per_pixel;
        let top = PAD * rb;
        let src = (PAD + LINE_H) * rb;
        let end = (PAD + self.rows * LINE_H) * rb;
        if end <= self.back.len() {
            self.back.copy_within(src..end, top);
        }
        let y = PAD + (self.rows - 1) * LINE_H;
        let (w, bg) = (self.info.width, self.bg);
        self.fill_rect(0, y, w, LINE_H, bg);
        let h = self.info.height;
        self.mark(0, h - 1);
    }

    fn newline(&mut self) {
        self.x = 0;
        self.y += 1;
        if self.y >= self.rows {
            self.scroll();
            self.y = self.rows - 1;
        }
    }

    fn put(&mut self, ch: char) {
        match ch {
            '\n' => self.newline(),
            '\r' => self.x = 0,
            '\x08' => {
                if self.x > 0 {
                    self.x -= 1;
                    let (x, y) = (self.x, self.y);
                    self.cell_bg(x, y);
                }
            }
            '\t' => {
                let n = 4 - self.x % 4;
                for _ in 0..n {
                    self.put(' ');
                }
            }
            c => {
                if self.x >= self.cols {
                    self.newline();
                }
                let (x, y) = (self.x, self.y);
                self.draw_cell(x, y, c);
                self.x += 1;
            }
        }
    }

    fn flush(&mut self) {
        if self.dmin > self.dmax {
            return;
        }
        let rb = self.info.stride * self.info.bytes_per_pixel;
        let a = self.dmin * rb;
        let b = ((self.dmax + 1) * rb).min(self.back.len()).min(self.fb.len());
        if a < b {
            self.fb[a..b].copy_from_slice(&self.back[a..b]);
        }
        self.dmin = usize::MAX;
        self.dmax = 0;
    }
}

impl fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.hide_cursor();
        for ch in s.chars() {
            self.put(ch);
        }
        self.show_cursor();
        self.flush();
        Ok(())
    }
}

pub static CONSOLE: Mutex<Option<Console>> = Mutex::new(None);

pub fn init(fb: &'static mut [u8], info: FrameBufferInfo) {
    let mut c = Console::new(fb, info);
    c.show_cursor();
    c.flush();
    *CONSOLE.lock() = Some(c);
}

pub fn with<R>(f: impl FnOnce(&mut Console) -> R) -> Option<R> {
    CONSOLE.lock().as_mut().map(f)
}

pub fn set_fg(c: Color) {
    with(|k| k.fg = c);
}
pub fn reset_fg() {
    with(|k| k.fg = k.def_fg);
}
pub fn set_default_fg(c: Color) {
    with(|k| {
        k.def_fg = c;
        k.fg = c;
    });
}
pub fn clear() {
    with(|k| {
        k.clear();
        k.show_cursor();
        k.flush();
    });
}

pub fn _print(args: fmt::Arguments) {
    use fmt::Write;
    if let Some(c) = CONSOLE.lock().as_mut() {
        let _ = c.write_fmt(args);
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => { $crate::console::_print(format_args!($($arg)*)) };
}
#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => { $crate::print!("{}\n", format_args!($($arg)*)) };
}
#[macro_export]
macro_rules! cprint {
    ($c:expr, $($arg:tt)*) => {{
        $crate::console::set_fg($c);
        $crate::print!($($arg)*);
        $crate::console::reset_fg();
    }};
}
#[macro_export]
macro_rules! cprintln {
    ($c:expr, $($arg:tt)*) => {{
        $crate::console::set_fg($c);
        $crate::println!($($arg)*);
        $crate::console::reset_fg();
    }};
}
