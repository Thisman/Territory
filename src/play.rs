use crate::{
    Settings, bot,
    game::{Board, Hex, Mask, Move, Position, Shape, TRAYS},
    sound::{Audio, Effect},
    ui::*,
};
use macroquad::{miniquad::CursorIcon, prelude::*};

pub enum Action {
    None,
    Menu,
    Again,
    Rules,
}
struct Pick {
    slot: usize,
    shape: Shape,
    start: Option<Vec2>,
}

pub struct Match {
    cfg: Settings,
    b: Board,
    pos: Position,
    pick: Option<Pick>,
    end: bool,
    last: Mask,
    placed: f64,
    reply: Option<Move>,
}

struct Layout {
    origin: Vec2,
    r: f32,
}
impl Layout {
    fn new(grid: &[Hex], center: Vec2, size: Vec2) -> Self {
        let (mid, extent) = bounds(grid, 1.);
        let r = (size / extent).min_element();
        Self {
            origin: center - mid * r,
            r,
        }
    }
    fn at(&self, h: Hex) -> Vec2 {
        self.origin + xy(h, self.r)
    }
    fn hit(&self, p: Vec2) -> Hex {
        let d = (p - self.origin) / self.r;
        let y = d.y / 1.5;
        let x = d.x / SQ - y * 0.5;
        let z = -x - y;
        let (mut q, mut r, s) = (x.round(), y.round(), z.round());
        if (q - x).abs() > (r - y).abs() && (q - x).abs() > (s - z).abs() {
            q = -r - s;
        } else if (r - y).abs() > (s - z).abs() {
            r = -q - s;
        }
        Hex(q as i32, r as i32)
    }
}

fn piece(p: Vec2, r: f32, color: Color, edge: Color) {
    hex(p + v(0., r * 0.105), r, edge);
    hex(p, r, color);
}

impl Match {
    pub fn new(cfg: Settings) -> Self {
        let mut b = Board::new();
        // Prefer wide orientations to keep long pieces legible in the tray.
        for shape in &mut b.shapes {
            let mut candidate = shape.clone();
            for _ in 0..2 {
                candidate.iter_mut().for_each(|p| *p = p.rotate());
                if bounds(&candidate, 1.).1.y < bounds(shape, 1.).1.y {
                    shape.clone_from(&candidate);
                }
            }
        }
        Self {
            cfg,
            pos: b.start(),
            b,
            pick: None,
            end: false,
            last: 0,
            placed: 0.,
            reply: None,
        }
    }

    fn name(&self, i: usize) -> &'static str {
        match (i, self.cfg.bot) {
            (0, true) => "Вы",
            (1, true) => "Бот",
            (0, false) => "Игрок 1",
            _ => "Игрок 2",
        }
    }
    fn bot_turn(&self) -> bool {
        self.cfg.bot && self.pos.turn == 1
    }
    fn place(&mut self, m: Move, audio: &mut Audio) {
        if !self.b.valid(self.pos, m) {
            return;
        }
        self.pos = self.pos.after(m);
        self.last = m.cells;
        self.placed = get_time();
        self.pick = None;
        self.end = self.b.finished(self.pos);
        audio.play(Effect::Drop);
        if !self.end && self.bot_turn() {
            self.reply = bot::choose(&self.b, self.pos, self.cfg.level, rand::rand() as u64);
        }
    }

    fn hand(&mut self, ui: &mut Ui, side: usize, audio: &mut Audio) {
        let x = if side == 0 { 44. } else { 1002. };
        let active = side == self.pos.turn;
        let base = v(x, 130.);
        let score = self.b.largest(self.pos.tiles[side]).count_ones();
        piece(base + v(14., 0.), 14., TEAMS[side], DARK[side]);
        ui.label(self.name(side), base + v(41., 0.), 24., INK, false, true);
        ui.middle(&score.to_string(), base + v(209., 0.), 36., INK);
        let y0 = 178.;
        let h = 80.;
        for (slot, &shape_id) in TRAYS[side].iter().enumerate() {
            let rect = Rect::new(
                x + (slot % 2) as f32 * 122.,
                y0 + (slot / 2) as f32 * (h + 10.),
                112.,
                h,
            );
            let held = self
                .pick
                .as_ref()
                .filter(|pick| pick.slot == slot && active);
            let center = center(rect);
            if !self.pos.has(side, slot) {
                disk(center, 3., HAIR);
                continue;
            }
            let blocked = active && !self.b.playable(self.pos, slot);
            let hover = active && !self.bot_turn() && !blocked && ui.over(rect);
            let selected = held.is_some();
            if selected || hover {
                panel(rect, 10., if selected { DARK[side] } else { TEAMS[side] });
            }
            panel(
                Rect::new(rect.x + 2., rect.y + 2., rect.w - 4., rect.h - 4.),
                8.,
                if selected {
                    PALE[side]
                } else if active && !blocked {
                    PAPER
                } else {
                    rgb(0xebebe3)
                },
            );
            let shape = held.map_or(&self.b.shapes[shape_id], |s| &s.shape);
            let layout = Layout::new(shape, center, v(90., h - 22.).min(bounds(shape, 14.).1));
            let (fill, edge) = if blocked {
                (HAIR, MUTED)
            } else if active {
                (TEAMS[side], DARK[side])
            } else {
                (PALE[side], TEAMS[side])
            };
            for &h in shape {
                piece(layout.at(h), layout.r - 0.8, fill, edge);
            }
            if hover && ui.click {
                let pivot = *shape
                    .iter()
                    .min_by_key(|&&h| layout.at(h).distance_squared(ui.mouse) as i32)
                    .unwrap();
                self.pick = Some(Pick {
                    slot,
                    shape: shape.iter().map(|p| p.minus(pivot)).collect(),
                    start: Some(ui.mouse),
                });
                audio.play(Effect::Pick);
            }
        }
    }

    fn board(&self, layout: &Layout, highlight: Option<Mask>) {
        let elapsed = ((get_time() - self.placed) as f32 / 0.21).clamp(0., 1.);
        for (i, &h) in self.b.grid.iter().enumerate() {
            let p = layout.at(h);
            let bit = 1 << i;
            let r = layout.r - 1.6;
            if let Some(side) = self.pos.tiles.iter().position(|&tiles| tiles & bit != 0) {
                let dim = highlight.is_some_and(|group| group & bit == 0);
                let bounce = if self.last & bit != 0 {
                    (elapsed * std::f32::consts::PI).sin()
                } else {
                    0.
                };
                if dim {
                    piece(p, r, PALE[side], HAIR);
                } else {
                    piece(p - v(0., bounce * 4.), r, TEAMS[side], DARK[side]);
                    if highlight.is_some() {
                        let group = highlight.unwrap_or_default();
                        for (n, d) in crate::game::DIR.into_iter().enumerate() {
                            if self.b.bit(h.plus(d)) & group == 0 {
                                let point =
                                    |i: f32| p + Vec2::from_angle((60. * i - 30.).to_radians()) * r;
                                line(point(n as f32), point(n as f32 + 1.), 3., INK);
                            }
                        }
                    } else if self.last & bit != 0 {
                        disk(p, 3.8, PAPER);
                    }
                }
            } else {
                hex(p + v(0., 2.), r, rgb(0xbfc6ba));
                hex(p, r, rgb(0xe4e7db));
            }
        }
    }

    fn results(&self, ui: &mut Ui) -> Action {
        let sectors = self.pos.tiles.map(|t| self.b.largest(t));
        let [a, b] = sectors.map(Mask::count_ones);
        let title = if a == b {
            "Ничья"
        } else if self.cfg.bot {
            if a > b {
                "Вы победили"
            } else {
                "Победил бот"
            }
        } else if a > b {
            "Победил игрок 1"
        } else {
            "Победил игрок 2"
        };
        let mask = if a == b {
            sectors[0] | sectors[1]
        } else {
            sectors[(b > a) as usize]
        };
        let layout = Layout::new(&self.b.grid, v(378., 409.), v(630., 592.));
        self.board(&layout, Some(mask));
        let x = 781.;
        ui.label(title, v(x, 227.), 46., INK, false, true);
        ui.text("Больше нет доступных ходов", v(x, 288.), 20., MUTED);
        for (side, n) in [a, b].into_iter().enumerate() {
            let y = 367. + side as f32 * 76.;
            piece(v(x + 15., y), 15., TEAMS[side], DARK[side]);
            ui.label(self.name(side), v(x + 48., y), 23., INK, false, true);
            ui.middle(&n.to_string(), v(x + 362., y), 36., INK);
            line(v(x, y + 38.), v(x + 390., y + 38.), 1., HAIR);
        }
        if ui.button(
            Rect::new(x, 543., 223., 60.),
            "Ещё партия",
            true,
            Some(Icon::Arrow),
        ) || is_key_pressed(KeyCode::Enter)
        {
            return Action::Again;
        }
        if ui.button(Rect::new(x + 239., 543., 151., 60.), "В меню", false, None)
            || is_key_pressed(KeyCode::Escape)
        {
            return Action::Menu;
        }
        Action::None
    }

    fn controls(&mut self, ui: &mut Ui, audio: &mut Audio) {
        let mut action = None;
        for (i, (icon, text)) in [(Icon::Rotate, "Повернуть  R"), (Icon::Flip, "Отразить  F")]
            .into_iter()
            .enumerate()
        {
            let slot = Rect::new(415. + i as f32 * 228., 716., 221., 50.);
            let enabled = self.pick.is_some();
            let col = if enabled { INK } else { MUTED };
            if enabled && ui.over(slot) {
                panel(slot, 9., rgb(0xe3e5db));
                if ui.click {
                    action = Some(i);
                }
            }
            icon.draw(slot.point() + v(32., 25.), 22., col);
            ui.label(text, slot.point() + v(58., 25.), 18., col, false, true);
        }
        let Some(pick) = &mut self.pick else {
            return;
        };
        let wheel = mouse_wheel().1;
        if action == Some(0)
            || is_key_pressed(KeyCode::R)
            || is_mouse_button_pressed(MouseButton::Right)
            || wheel != 0.
        {
            for _ in 0..if wheel < 0. { 5 } else { 1 } {
                pick.shape.iter_mut().for_each(|p| *p = p.rotate());
            }
            audio.play(Effect::Turn);
        } else if action == Some(1) || is_key_pressed(KeyCode::F) {
            pick.shape.iter_mut().for_each(|p| *p = p.flip());
            audio.play(Effect::Turn);
        }
    }

    fn preview(&mut self, ui: &mut Ui, layout: &Layout, audio: &mut Audio) {
        let Some(pick) = &self.pick else {
            return;
        };
        let anchor = layout.hit(ui.pointer);
        let side = self.pos.turn;
        let near = pick.shape.iter().any(|&p| self.b.bit(anchor.plus(p)) != 0);
        let cells = self.b.fit(&pick.shape, anchor);
        let valid = cells.is_some_and(|mask| mask & self.pos.occupied() == 0);
        if near || pick.start.is_some_and(|p| p.distance(ui.pointer) > 7.) {
            ui.cursor = if near && !valid {
                CursorIcon::NotAllowed
            } else {
                CursorIcon::Move
            };
            for &h in &pick.shape {
                let target = anchor.plus(h);
                let pos = if near {
                    layout.at(target)
                } else {
                    ui.pointer + xy(h, layout.r)
                };
                let mut fill = if valid {
                    TEAMS[side]
                } else if near {
                    rgb(0xb01e35)
                } else {
                    TEAMS[side]
                };
                fill.a = 0.68;
                hex(pos, layout.r - 2., fill);
                draw_poly_lines(
                    pos.x,
                    pos.y,
                    6,
                    layout.r - 3.,
                    30.,
                    3.,
                    if valid {
                        DARK[side]
                    } else if near {
                        rgb(0x9e1628)
                    } else {
                        INK
                    },
                );
                if near
                    && !valid
                    && (self.b.bit(target) == 0 || self.b.bit(target) & self.pos.occupied() != 0)
                {
                    Icon::Close.draw(pos, 24., WHITE);
                }
            }
        }
        let release = pick.start.is_some()
            && (is_mouse_button_released(MouseButton::Left)
                || !is_mouse_button_down(MouseButton::Left));
        if valid && (release || (near && ui.click && pick.start.is_none())) {
            let m = Move {
                slot: pick.slot,
                cells: cells.unwrap(),
            };
            self.place(m, audio);
        } else if release {
            if pick.start.unwrap().distance(ui.pointer) > 7. {
                self.pick = None;
            } else if let Some(p) = &mut self.pick {
                p.start = None;
            }
        }
    }

    pub fn frame(&mut self, ui: &mut Ui, audio: &mut Audio) -> Action {
        if self.end {
            return self.results(ui);
        }
        let return_area = Rect::new(32., 28., 128., 48.);
        if ui.over(return_area) {
            panel(return_area, 9., rgb(0xe6e7de));
        }
        Icon::Back.draw(v(56., 52.), 21., INK);
        ui.middle("В меню", v(109., 52.), 19., INK);
        if ui.click && return_area.contains(ui.mouse) {
            return Action::Menu;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.pick.take().is_none() {
                return Action::Menu;
            }
            audio.play(Effect::Click);
        }
        if ui.over(Rect::new(1065., 28., 112., 48.)) {
            panel(Rect::new(1065., 28., 112., 48.), 9., rgb(0xe6e7de));
            if ui.click {
                self.pick = None;
                return Action::Rules;
            }
        }
        ui.middle("Правила", v(1121., 52.), 19., INK);
        if get_time() - self.placed >= 0.58
            && let Some(m) = self.reply.take()
        {
            self.place(m, audio);
            if self.end {
                return self.results(ui);
            }
        }
        let title = if self.cfg.bot {
            if self.bot_turn() {
                "Ход бота"
            } else {
                "Ваш ход"
            }
        } else if self.pos.turn == 0 {
            "Ход игрока 1"
        } else {
            "Ход игрока 2"
        };
        ui.middle(title, v(640., 52.), 26., DARK[self.pos.turn]);
        let layout = Layout::new(&self.b.grid, v(640., 396.), v(666., 586.));
        self.board(&layout, None);
        for side in 0..2 {
            self.hand(ui, side, audio);
        }
        self.controls(ui, audio);
        self.preview(ui, &layout, audio);
        Action::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snap_to_cell() {
        let b = Board::new();
        let l = Layout::new(&b.grid, v(640., 396.), v(666., 586.));
        for h in b.grid {
            for d in crate::game::DIR {
                let p = l.at(h) + xy(d, l.r) * 0.49;
                assert_eq!(l.hit(p), h);
            }
        }
    }
}
