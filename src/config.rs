//! Every adjustable value, as tables, so the screen and the save file share one list.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Slider,
    Toggle,
    /// Index into the names.
    Choice(&'static [&'static str]),
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub default: f32,
    pub kind: Kind,
}

impl Field {
    pub fn clamp(&self, v: f32) -> f32 {
        if v.is_finite() { v.clamp(self.min, self.max) } else { self.default }
    }
}

const fn slider(key: &'static str, label: &'static str, min: f32, max: f32, step: f32, default: f32) -> Field {
    Field { key, label, min, max, step, default, kind: Kind::Slider }
}
const fn toggle(key: &'static str, label: &'static str, default: bool) -> Field {
    Field { key, label, min: 0.0, max: 1.0, step: 1.0, default: default as u8 as f32, kind: Kind::Toggle }
}
const fn choice(key: &'static str, label: &'static str, names: &'static [&'static str], default: usize) -> Field {
    Field { key, label, min: 0.0, max: (names.len() - 1) as f32, step: 1.0, default: default as f32, kind: Kind::Choice(names) }
}

pub const STYLES: &[&str] = &["Game", "Slash", "Chop", "Pick", "Dig", "Till", "Thrust", "Place"];

pub mod g {
    pub const ENABLED: usize = 0;
    pub const ARMS: usize = 1;
    pub const HAND_SCALE: usize = 2;
    pub const ARM_X: usize = 3;
    pub const ARM_Y: usize = 4;
    pub const ARM_Z: usize = 5;
    pub const SPEED: usize = 6;
    pub const INTENSITY: usize = 7;
    pub const SMOOTH: usize = 8;
    pub const TRANSITION: usize = 9;
    pub const IDLE: usize = 10;
    pub const WALK: usize = 11;
    pub const SPRINT: usize = 12;
    pub const LOOK: usize = 13;
    pub const JUMP: usize = 14;
    pub const SNEAK: usize = 15;
    pub const SWIM: usize = 16;
    pub const CLIMB: usize = 17;
    pub const SWING_SPEED: usize = 18;
    pub const SWING_ANGLE: usize = 19;
    pub const SWITCH: usize = 20;
    pub const ACTIONS: usize = 21;
    pub const COMBO: usize = 22;
    pub const PACKS: usize = 23;
}

/// Order matches [`g`].
pub const GLOBAL: [Field; 24] = [
    toggle("enabled", "Lively Hands", true),
    toggle("arms", "Show arms", true),
    slider("hand_scale", "Hand scale", 0.5, 1.5, 0.05, 1.0),
    slider("arm_x", "Arm width", 0.5, 1.5, 0.05, 0.8),
    slider("arm_y", "Arm length", 0.5, 1.5, 0.05, 1.0),
    slider("arm_z", "Arm depth", 0.5, 1.5, 0.05, 0.8),
    slider("speed", "Animation speed", 0.25, 2.0, 0.05, 1.0),
    slider("intensity", "Intensity", 0.0, 2.0, 0.05, 1.0),
    slider("smooth", "Smoothness", 0.0, 1.0, 0.05, 0.5),
    slider("transition", "Transition speed", 0.25, 3.0, 0.05, 1.0),
    slider("idle", "Idle", 0.0, 2.0, 0.05, 1.0),
    slider("walk", "Walking", 0.0, 2.0, 0.05, 1.0),
    slider("sprint", "Sprinting", 0.0, 2.0, 0.05, 1.0),
    slider("look", "Turn lag", 0.0, 2.0, 0.05, 1.0),
    slider("jump", "Jump and fall", 0.0, 2.0, 0.05, 1.0),
    slider("sneak", "Sneaking", 0.0, 2.0, 0.05, 1.0),
    slider("swim", "Swim and crawl", 0.0, 2.0, 0.05, 1.0),
    slider("climb", "Climbing", 0.0, 2.0, 0.05, 1.0),
    slider("swing_speed", "Swing speed", 0.4, 2.0, 0.05, 1.0),
    slider("swing_angle", "Swing angle", 0.0, 2.0, 0.05, 1.0),
    slider("switch", "Item switching", 0.0, 2.0, 0.05, 1.0),
    slider("actions", "Action effects", 0.0, 2.0, 0.05, 1.0),
    toggle("combo", "Combo swings", true),
    toggle("packs", "Fit 3D packs", true),
];

/// Position, rotation and scale: for each hand, and the start of each profile.
pub const PLACE: [Field; 7] = [
    slider("x", "Left / right", -0.6, 0.6, 0.01, 0.0),
    slider("y", "Down / up", -0.6, 0.6, 0.01, 0.0),
    slider("z", "Near / far", -0.6, 0.6, 0.01, 0.0),
    slider("rx", "Rotate X", -180.0, 180.0, 1.0, 0.0),
    slider("ry", "Rotate Y", -180.0, 180.0, 1.0, 0.0),
    slider("rz", "Rotate Z", -180.0, 180.0, 1.0, 0.0),
    slider("scale", "Scale", 0.3, 2.0, 0.05, 1.0),
];

pub mod p {
    pub const INTENSITY: usize = 7;
    pub const SPEED: usize = 8;
    pub const ANGLE: usize = 9;
    pub const STYLE: usize = 10;
}

/// Per category: [`PLACE`] then animation values.
pub const PROFILE: [Field; 11] = [
    PLACE[0], PLACE[1], PLACE[2], PLACE[3], PLACE[4], PLACE[5],
    slider("scale", "Item scale", 0.3, 2.0, 0.05, 1.0),
    slider("intensity", "Intensity", 0.0, 2.0, 0.05, 1.0),
    slider("swing_speed", "Swing speed", 0.4, 2.0, 0.05, 1.0),
    slider("swing_angle", "Swing angle", 0.0, 2.0, 0.05, 1.0),
    choice("style", "Swing style", STYLES, 0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Sword,
    Axe,
    Pickaxe,
    Shovel,
    Hoe,
    Bow,
    Crossbow,
    Shield,
    Trident,
    Food,
    Potion,
    Block,
    Other,
}

pub const CATEGORIES: [(Category, &str, &str, usize); 13] = [
    (Category::Sword, "sword", "Swords", 1),
    (Category::Axe, "axe", "Axes", 2),
    (Category::Pickaxe, "pickaxe", "Pickaxes", 3),
    (Category::Shovel, "shovel", "Shovels", 4),
    (Category::Hoe, "hoe", "Hoes", 5),
    (Category::Bow, "bow", "Bows", 0),
    (Category::Crossbow, "crossbow", "Crossbows", 0),
    (Category::Shield, "shield", "Shields", 0),
    (Category::Trident, "trident", "Tridents/Spears", 6),
    (Category::Food, "food", "Food", 0),
    (Category::Potion, "potion", "Potions", 0),
    (Category::Block, "block", "Blocks", 7),
    (Category::Other, "other", "Other items", 6),
];

impl Category {
    /// From the item id, what using it does ("eat", "drink", ...) and whether it places a block.
    pub fn of(id: &str, eats: bool, drinks: bool, block: bool) -> Category {
        let name = id.rsplit(':').next().unwrap_or(id);
        let ends = |s: &str| name.ends_with(s);
        match name {
            "bow" => Category::Bow,
            "crossbow" => Category::Crossbow,
            "shield" => Category::Shield,
            "trident" => Category::Trident,
            _ if ends("_spear") => Category::Trident,
            "mace" => Category::Sword,
            _ if ends("_sword") => Category::Sword,
            _ if ends("_pickaxe") => Category::Pickaxe,
            _ if ends("_axe") => Category::Axe,
            _ if ends("_shovel") => Category::Shovel,
            _ if ends("_hoe") => Category::Hoe,
            _ if drinks || ends("potion") => Category::Potion,
            _ if eats => Category::Food,
            _ if block => Category::Block,
            _ => Category::Other,
        }
    }
}

pub const PRESETS: [&str; 6] = ["Default", "Calm", "Lively", "Cinematic", "Compact", "Items only"];

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub global: [f32; 24],
    /// Main, off.
    pub hands: [[f32; 7]; 2],
    /// The arm alone, to line it up with the item.
    pub arms: [[f32; 7]; 2],
    pub profiles: [[f32; 11]; 13],
}

impl Default for Config {
    fn default() -> Self {
        let mut profiles = [PROFILE.map(|f| f.default); 13];
        for (i, c) in CATEGORIES.iter().enumerate() {
            profiles[i][p::STYLE] = c.3 as f32;
        }
        Config { global: GLOBAL.map(|f| f.default), hands: [PLACE.map(|f| f.default); 2], arms: [PLACE.map(|f| f.default); 2], profiles }
    }
}

impl Config {
    pub fn preset(index: usize) -> Config {
        let mut c = Config::default();
        let gl = &mut c.global;
        let motion = [g::IDLE, g::WALK, g::SPRINT, g::LOOK, g::JUMP, g::SNEAK, g::SWIM, g::CLIMB];
        match index {
            1 => {
                for i in motion {
                    gl[i] = 0.5;
                }
                gl[g::SWING_ANGLE] = 0.7;
                gl[g::SMOOTH] = 0.7;
            }
            2 => {
                for i in motion {
                    gl[i] = 1.5;
                }
                gl[g::SWING_ANGLE] = 1.2;
            }
            3 => {
                gl[g::SPEED] = 0.8;
                gl[g::SMOOTH] = 0.8;
                gl[g::LOOK] = 1.6;
                gl[g::SWITCH] = 1.5;
                gl[g::SWING_SPEED] = 0.85;
                gl[g::SWING_ANGLE] = 1.25;
            }
            4 => {
                gl[g::HAND_SCALE] = 0.75;
                for hand in &mut c.hands {
                    hand[1] = -0.05;
                }
            }
            5 => {
                gl[g::ARMS] = 0.0;
            }
            _ => {}
        }
        c
    }

    pub fn save(&self) -> String {
        use std::fmt::Write;
        let mut out = String::from("# Lively Hands settings\n");
        for (f, v) in GLOBAL.iter().zip(self.global) {
            let _ = writeln!(out, "global.{}={v}", f.key);
        }
        for (name, hand) in ["main", "off", "arm_main", "arm_off"].iter().zip(self.hands.into_iter().chain(self.arms)) {
            for (f, v) in PLACE.iter().zip(hand) {
                let _ = writeln!(out, "{name}.{}={v}", f.key);
            }
        }
        for (c, profile) in CATEGORIES.iter().zip(self.profiles) {
            for (f, v) in PROFILE.iter().zip(profile) {
                let _ = writeln!(out, "{}.{}={v}", c.1, f.key);
            }
        }
        out
    }

    /// Unknown lines are skipped and values are clamped, so an old or edited file still loads.
    pub fn load(text: &str) -> Config {
        let mut c = Config::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let Some((section, name)) = key.trim().split_once('.') else { continue };
            let Ok(v) = value.trim().parse::<f32>() else { continue };
            let (fields, values): (&[Field], &mut [f32]) = match section {
                "global" => (&GLOBAL, &mut c.global),
                "main" => (&PLACE, &mut c.hands[0]),
                "off" => (&PLACE, &mut c.hands[1]),
                "arm_main" => (&PLACE, &mut c.arms[0]),
                "arm_off" => (&PLACE, &mut c.arms[1]),
                _ => match CATEGORIES.iter().position(|x| x.1 == section) {
                    Some(i) => (&PROFILE, &mut c.profiles[i]),
                    None => continue,
                },
            };
            if let Some(i) = fields.iter().position(|f| f.key == name) {
                values[i] = fields[i].clamp(v);
            }
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_and_loading_keeps_every_value() {
        let mut c = Config::preset(3);
        c.hands[1][4] = -37.0;
        c.arms[0][1] = 0.12;
        c.profiles[2][p::STYLE] = 4.0;
        assert_eq!(Config::load(&c.save()), c);
    }

    #[test]
    fn a_broken_file_is_harmless() {
        let c = Config::load("junk\nglobal.speed=999\nsword.x=nan\nnope.x=1\n");
        assert_eq!(c.global[g::SPEED], 2.0);
        assert_eq!(c.profiles[0][0], 0.0);
    }

    #[test]
    fn tables_and_indices_agree() {
        assert_eq!(GLOBAL[g::ACTIONS].key, "actions");
        assert_eq!(GLOBAL[g::SWING_SPEED].key, "swing_speed");
        assert_eq!(PROFILE[p::STYLE].key, "style");
    }

    #[test]
    fn items_find_their_category() {
        assert_eq!(Category::of("minecraft:iron_pickaxe", false, false, false), Category::Pickaxe);
        assert_eq!(Category::of("minecraft:iron_axe", false, false, false), Category::Axe);
        assert_eq!(Category::of("minecraft:honey_bottle", false, true, false), Category::Potion);
        assert_eq!(Category::of("minecraft:bread", true, false, false), Category::Food);
        assert_eq!(Category::of("minecraft:stone", false, false, true), Category::Block);
    }
}
