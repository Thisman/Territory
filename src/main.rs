#![windows_subsystem = "windows"]
mod art;
mod bot;
mod game;
mod play;
mod sound;
mod ui;
use bot::Level;
use macroquad::prelude::*;
use play::Match;
use sound::{Audio, Effect};
use ui::*;

#[derive(Clone, Copy)]
struct Settings {
    bot: bool,
    level: Level,
}

fn menu(ui: &mut Ui, settings: &mut Settings, audio: &mut Audio, rules: &mut bool) -> bool {
    art::island(get_time() as f32);
    let x = 92.;
    let w = 416.;
    ui.label("Территория", v(x - 4., 204.), 70., INK, false, true);
    let mut label = |title: &str, y: f32, names: &[&str], selected: usize, on: bool| {
        ui.label(
            title,
            v(x, y),
            19.,
            if on { INK } else { MUTED },
            false,
            true,
        );
        let change = ui.segment(Rect::new(x, y + 21., w, 56.), names, selected, on);
        if change.is_some() {
            audio.play(Effect::Click);
        }
        change
    };
    if let Some(i) = label(
        "Режим игры",
        302.,
        &["Вдвоём", "С ботом"],
        settings.bot as usize,
        true,
    ) {
        settings.bot = i == 1;
    }
    if let Some(i) = label(
        "Сложность",
        416.,
        &["Лёгкая", "Средняя", "Сложная"],
        settings.level as usize,
        settings.bot,
    ) {
        settings.level = [Level::Easy, Level::Medium, Level::Hard][i];
    }
    let start = ui.button(
        Rect::new(x, 551., 249., 64.),
        "Начать игру",
        true,
        Some(Icon::Arrow),
    ) || is_key_pressed(KeyCode::Enter);
    if ui.button(
        Rect::new(x + 265., 551., w - 265., 64.),
        "Правила",
        false,
        None,
    ) {
        audio.play(Effect::Click);
        *rules = true;
    }
    start
}

fn rules(ui: &mut Ui) -> bool {
    let x = 232.;
    ui.label("Правила", v(x, 118.), 56., INK, false, true);
    for (i, (title, lines)) in [
        (
            "Ход",
            [
                "У первого игрока 12 фигур на 39 клеток, у второго — 12 фигур на 41 клетку.",
                "Ходите по очереди. Перетащите одну фигуру на свободные клетки.",
            ],
        ),
        (
            "Размещение",
            [
                "Фигуры можно вращать и отражать. Нельзя выходить за край поля",
                "и занимать чужие или свои клетки. Касаться своих фигур необязательно.",
            ],
        ),
        (
            "Сектор",
            [
                "Клетки одного цвета с общей стороной образуют сектор.",
                "В счёт идёт только самый большой сектор каждого игрока.",
            ],
        ),
        (
            "Конец партии",
            [
                "Когда игроку нечем ходить, партия заканчивается. Побеждает тот,",
                "у кого больше клеток в крупнейшем секторе. При равенстве — ничья.",
            ],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 216. + i as f32 * 115.;
        ui.label(title, v(x, y), 23., INK, false, true);
        for (j, s) in lines.iter().enumerate() {
            ui.text(s, v(x, y + 34. + j as f32 * 29.), 20., MUTED);
        }
    }
    ui.button(Rect::new(x, 683., 188., 56.), "Вернуться", true, None)
        || ui.icon_button(v(1024., 119.), Icon::Close)
        || is_key_pressed(KeyCode::Escape)
        || is_key_pressed(KeyCode::Enter)
}

fn conf() -> Conf {
    Conf {
        window_title: "Территория".into(),
        window_width: 1152,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        window_resizable: true,
        icon: Some(miniquad::conf::Icon {
            small: *include_bytes!(concat!(env!("OUT_DIR"), "/icon16.rgba")),
            medium: *include_bytes!(concat!(env!("OUT_DIR"), "/icon32.rgba")),
            big: *include_bytes!(concat!(env!("OUT_DIR"), "/icon64.rgba")),
        }),
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    let fonts = Fonts::load();
    let mut audio = Audio::new().await;
    rand::srand((miniquad::date::now() * 1e6) as u64);
    let mut settings = Settings {
        bot: true,
        level: Level::Medium,
    };
    let mut game: Option<Match> = None;
    let mut reading = false;
    let subscriber = macroquad::input::utils::register_input_subscriber();
    loop {
        clear_background(BG);
        let mut ui = Ui::frame(&fonts, subscriber);
        if ui.icon_button(v(1218., 52.), Icon::Sound(audio.enabled)) || is_key_pressed(KeyCode::M) {
            audio.enabled = !audio.enabled;
            audio.play(Effect::Click);
        }
        if reading {
            if rules(&mut ui) {
                reading = false;
                audio.play(Effect::Click);
            }
        } else if let Some(m) = &mut game {
            match m.frame(&mut ui, &mut audio) {
                play::Action::Menu => {
                    audio.play(Effect::Click);
                    game = None;
                }
                play::Action::Again => {
                    audio.play(Effect::Click);
                    game = Some(Match::new(settings));
                }
                play::Action::Rules => {
                    audio.play(Effect::Click);
                    reading = true;
                }
                play::Action::None => {}
            }
        } else if menu(&mut ui, &mut settings, &mut audio, &mut reading) {
            audio.play(Effect::Click);
            game = Some(Match::new(settings));
        }
        ui.end();
        next_frame().await;
    }
}
