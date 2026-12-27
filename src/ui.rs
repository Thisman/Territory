use crate::game::Hex;
use macroquad::{
    miniquad::{self, CursorIcon},
    prelude::*,
};

pub const fn rgb(hex: u32) -> Color {
    Color::from_rgba((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}
pub const BG: Color = rgb(0xf6f5ee);
pub const INK: Color = rgb(0x192521);
pub const MUTED: Color = rgb(0x606963);
pub const HAIR: Color = rgb(0xc9cbc1);
pub const PAPER: Color = rgb(0xfffef9);
pub const TEAMS: [Color; 2] = [rgb(0xf56940), rgb(0x209c99)];
pub const DARK: [Color; 2] = [rgb(0x99351c), rgb(0x106561)];
pub const PALE: [Color; 2] = [rgb(0xfde0cf), rgb(0xcbe8e2)];
pub const WIDTH: f32 = 1280.;
pub const HEIGHT: f32 = 800.;
pub const SQ: f32 = 1.7320508;
pub const fn v(x: f32, y: f32) -> Vec2 {
    vec2(x, y)
}
pub fn xy(h: Hex, r: f32) -> Vec2 {
    v(SQ * (h.0 as f32 + 0.5 * h.1 as f32), 1.5 * h.1 as f32) * r
}
pub fn bounds(s: &[Hex], r: f32) -> (Vec2, Vec2) {
    let (a, b) = s.iter().map(|&h| xy(h, r)).fold(
        (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
        |(lo, hi), p| (lo.min(p), hi.max(p)),
    );
    ((a + b) * 0.5, b - a + v(SQ, 2.) * r)
}
pub fn hex(p: Vec2, r: f32, c: Color) {
    draw_poly(p.x, p.y, 6, r, 30., c);
}
pub fn line(a: Vec2, b: Vec2, w: f32, col: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, col);
}
pub fn disk(p: Vec2, r: f32, col: Color) {
    draw_circle(p.x, p.y, r, col);
}
pub fn panel(rect: Rect, r: f32, c: Color) {
    let Rect { x, y, w, h } = rect;
    draw_rectangle(x + r, y, w - 2. * r, h, c);
    for a in [x + r, x + w - r] {
        draw_rectangle(
            if a == x + r { x } else { x + w - r },
            y + r,
            r,
            h - 2. * r,
            c,
        );
        for b in [y + r, y + h - r] {
            disk(v(a, b), r, c);
        }
    }
}
pub fn center(r: Rect) -> Vec2 {
    r.point() + r.size() * 0.5
}

pub struct Fonts {
    pub normal: Font,
    pub bold: Font,
    pub heavy: Font,
}
impl Fonts {
    pub fn load() -> Self {
        let dir =
            std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:/Windows".into()))
                .join("Fonts");
        let load = |name: &str| {
            [name, "segoeui.ttf", "arial.ttf"]
                .iter()
                .find_map(|f| load_ttf_font_from_bytes(&std::fs::read(dir.join(f)).ok()?).ok())
                .expect("Windows fonts")
        };
        Self {
            normal: load("segoeui.ttf"),
            bold: load("seguisb.ttf"),
            heavy: load("seguibl.ttf"),
        }
    }
}

// A fast drag can start and finish between two rendered frames.
#[derive(Default)]
struct Buttons {
    press: Option<Vec2>,
    release: Option<Vec2>,
}

impl miniquad::EventHandler for Buttons {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn mouse_button_down_event(&mut self, btn: MouseButton, x: f32, y: f32) {
        if btn == MouseButton::Left {
            self.press = Some(v(x, y));
        }
    }
    fn mouse_button_up_event(&mut self, btn: MouseButton, x: f32, y: f32) {
        if btn == MouseButton::Left {
            self.release = Some(v(x, y));
        }
    }
}

pub struct Ui<'a> {
    pub fonts: &'a Fonts,
    pub mouse: Vec2,
    pub pointer: Vec2,
    pub click: bool,
    pub scale: f32,
    pub cursor: CursorIcon,
}
impl<'a> Ui<'a> {
    pub fn frame(fonts: &'a Fonts, subscriber: usize) -> Self {
        let screen = v(screen_width(), screen_height()).max(Vec2::ONE);
        let scale = (screen.x / WIDTH).min(screen.y / HEIGHT);
        let offset = (v(WIDTH, HEIGHT) - screen / scale) * 0.5;
        let mut camera = Camera2D::from_display_rect(Rect::new(
            offset.x,
            offset.y,
            screen.x / scale,
            screen.y / scale,
        ));
        // The window transform already inverts Y. Keep the UI origin at top left.
        camera.zoom.y = -camera.zoom.y;
        set_camera(&camera);
        let mut events = Buttons::default();
        macroquad::input::utils::repeat_all_miniquad_input(&mut events, subscriber);
        let translate = |p: Vec2| p / miniquad::window::dpi_scale() / scale + offset;
        let current = Vec2::from(mouse_position()) / scale + offset;
        let mouse = events.press.map(translate).unwrap_or(current);
        let pointer = events.release.map(translate).unwrap_or(current);
        Self {
            fonts,
            mouse,
            pointer,
            click: is_mouse_button_pressed(MouseButton::Left),
            scale,
            cursor: CursorIcon::Default,
        }
    }
    pub fn end(&self) {
        miniquad::window::set_mouse_cursor(self.cursor);
    }
    pub fn over(&mut self, rect: Rect) -> bool {
        if rect.contains(self.mouse) {
            self.cursor = CursorIcon::Pointer;
            true
        } else {
            false
        }
    }
    pub fn label(&self, s: &str, p: Vec2, size: f32, col: Color, centered: bool, bold: bool) {
        let f = if size >= 34. {
            &self.fonts.heavy
        } else if bold {
            &self.fonts.bold
        } else {
            &self.fonts.normal
        };
        let pixels = (size * self.scale).round().max(1.) as u16;
        let k = 1.0 / self.scale;
        // Cache an entire line before emitting its quads. Adding a glyph may
        // resize the atlas, invalidating earlier UVs on the very first frame.
        let advance = measure_text(s, Some(f), pixels, k).width;
        let w = if centered { advance * 0.5 } else { 0. };
        let base = (v(p.x - w, p.y + size * 0.34) * self.scale).round() / self.scale;
        let params = TextParams {
            font: Some(f),
            font_size: pixels,
            font_scale: k,
            color: col,
            ..Default::default()
        };
        if size >= 44. && !centered {
            let mut x = base.x;
            for c in s.chars() {
                let d = draw_text_ex(c.to_string(), x, base.y, params.clone());
                x += d.width - size * 0.023;
            }
        } else {
            draw_text_ex(s, base.x, base.y, params);
        }
    }
    pub fn text(&self, s: &str, p: Vec2, size: f32, col: Color) {
        self.label(s, p, size, col, false, false);
    }
    pub fn middle(&self, s: &str, p: Vec2, size: f32, col: Color) {
        self.label(s, p, size, col, true, true);
    }
    pub fn button(&mut self, rect: Rect, title: &str, primary: bool, icon: Option<Icon>) -> bool {
        let hover = self.over(rect);
        let col = if primary { PAPER } else { INK };
        if primary {
            panel(rect, 10., if hover { rgb(0x35463f) } else { INK });
        } else {
            panel(rect, 10., if hover { INK } else { HAIR });
            panel(
                Rect::new(rect.x + 1.4, rect.y + 1.4, rect.w - 2.8, rect.h - 2.8),
                9.,
                if hover { PAPER } else { BG },
            );
        }
        let mid = center(rect);
        if let Some(i) = icon {
            i.draw(v(rect.x + rect.w - 32., mid.y), 22., col);
            self.label(title, v(rect.x + 24., mid.y), 21., col, false, true);
        } else {
            self.middle(title, mid, 20., col);
        }
        self.click && hover
    }
    pub fn segment(
        &mut self,
        rect: Rect,
        names: &[&str],
        selected: usize,
        enabled: bool,
    ) -> Option<usize> {
        let mut event = None;
        panel(rect, 10., rgb(0xe6e7de));
        let width = (rect.w - 8.) / names.len() as f32;
        for (i, s) in names.iter().enumerate() {
            let slot = Rect::new(
                rect.x + 4. + width * i as f32,
                rect.y + 4.,
                width,
                rect.h - 8.,
            );
            let active = i == selected;
            let hover = enabled && self.over(slot);
            if active && enabled {
                panel(slot.offset(v(0., 1.5)), 7., rgb(0xc7cbc0));
                panel(slot, 7., PAPER);
            } else if hover {
                panel(slot, 7., rgb(0xefefe7));
            }
            self.middle(
                s,
                center(slot),
                19.,
                if !enabled {
                    rgb(0x959b91)
                } else if active || hover {
                    INK
                } else {
                    MUTED
                },
            );
            if hover && self.click && !active {
                event = Some(i);
            }
        }
        event
    }
    pub fn icon_button(&mut self, p: Vec2, icon: Icon) -> bool {
        let hit = self.over(Rect::new(p.x - 25., p.y - 25., 50., 50.));
        if hit {
            disk(p, 24., rgb(0xe4e7de));
        }
        icon.draw(p, 25., INK);
        hit && self.click
    }
}

// One 24-unit stroke grid, rounded terminals and a 2-unit inset.
#[derive(Clone, Copy)]
pub enum Icon {
    Sound(bool),
    Arrow,
    Back,
    Rotate,
    Flip,
    Close,
}
impl Icon {
    pub fn draw(self, p: Vec2, size: f32, c: Color) {
        let k = size / 24.;
        let map = |x: f32, y: f32| p + v(x - 12., y - 12.) * k;
        let stroke = |pts: &[(f32, f32)]| {
            for pair in pts.windows(2) {
                let a = map(pair[0].0, pair[0].1);
                let b = map(pair[1].0, pair[1].1);
                line(a, b, k * 2., c);
                disk(a, k, c);
                disk(b, k, c);
            }
        };
        let arc = |x: f32, r: f32, start: f32, end: f32| {
            let pts: Vec<_> = (0..=24)
                .map(|i| {
                    let a = (start + (end - start) * i as f32 / 24.).to_radians();
                    (x + r * a.cos(), 12. + r * a.sin())
                })
                .collect();
            stroke(&pts);
        };
        match self {
            Self::Arrow => stroke(&[(3., 12.), (21., 12.), (14., 5.), (21., 12.), (14., 19.)]),
            Self::Back => stroke(&[(21., 12.), (3., 12.), (10., 5.), (3., 12.), (10., 19.)]),
            Self::Close => {
                stroke(&[(5., 5.), (19., 19.)]);
                stroke(&[(5., 19.), (19., 5.)]);
            }
            Self::Sound(on) => {
                stroke(&[
                    (2., 9.),
                    (6., 9.),
                    (12., 4.),
                    (12., 20.),
                    (6., 15.),
                    (2., 15.),
                    (2., 9.),
                ]);
                if on {
                    arc(12., 5., -42., 42.);
                    arc(12., 9., -43., 43.);
                } else {
                    stroke(&[(16., 9.), (22., 15.)]);
                    stroke(&[(16., 15.), (22., 9.)]);
                }
            }
            Self::Rotate => {
                arc(12., 9., 10., 334.);
                stroke(&[(20., 3.), (20., 8.), (15., 8.)]);
            }
            Self::Flip => {
                for x in [3., 21.] {
                    stroke(&[(x, 5.), (x, 19.), (12. + (x - 12.) / 3., 19.), (x, 5.)]);
                }
                stroke(&[(12., 3.), (12., 21.)]);
            }
        }
    }
}
