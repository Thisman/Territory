use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};

#[derive(Clone, Copy)]
pub enum Effect {
    Click,
    Pick,
    Turn,
    Drop,
}
pub struct Audio {
    pub enabled: bool,
    clips: Vec<Option<Sound>>,
    last: [usize; 4],
}
impl Audio {
    pub async fn new() -> Self {
        macro_rules! samples {
            ($name:literal) => {
                [
                    include_bytes!(concat!("../assets/", $name, "-1.wav")).as_slice(),
                    include_bytes!(concat!("../assets/", $name, "-2.wav")).as_slice(),
                    include_bytes!(concat!("../assets/", $name, "-3.wav")).as_slice(),
                ]
            };
        }
        let mut clips = vec![];
        for data in [
            samples!("uhk-soft"),
            samples!("ps5-dull"),
            samples!("hi75-knob"),
            samples!("hi75-space"),
        ]
        .into_iter()
        .flatten()
        {
            clips.push(load_sound_from_bytes(data).await.ok());
        }
        Self {
            enabled: true,
            clips,
            last: [0; 4],
        }
    }
    pub fn play(&mut self, fx: Effect) {
        if !self.enabled {
            return;
        }
        let group = fx as usize;
        let i = (self.last[group] + macroquad::rand::gen_range(1, 3)) % 3;
        self.last[group] = i;
        if let Some(s) = &self.clips[group * 3 + i] {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: 0.36,
                },
            );
        }
    }
}
