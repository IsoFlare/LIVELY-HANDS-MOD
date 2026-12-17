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
    pub const MIRROR: usize = 24;
    pub const EQUIP_SPEED: usize = 25;
    pub const UNEQUIP_SPEED: usize = 26;
    pub const BOB: usize = 27;
    pub const MAIN_AMOUNT: usize = 28;
    pub const OFF_AMOUNT: usize = 29;
    pub const MAIN_SPEED: usize = 30;
    pub const OFF_SPEED: usize = 31;
}

/// Order matches [`g`].
pub const GLOBAL: [Field; 32] = [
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
    slider("look", "Camera response", 0.0, 2.0, 0.05, 1.0),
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
    toggle("mirror", "Mirror both hands", false),
    slider("equip_speed", "Raise speed", 0.4, 3.0, 0.05, 1.0),
    slider("unequip_speed", "Lower speed", 1.0, 3.0, 0.05, 1.0),
    slider("bob", "Hand bobbing", 0.0, 2.0, 0.05, 1.0),
    slider("main_amount", "Main hand amount", 0.0, 2.0, 0.05, 1.0),
    slider("off_amount", "Off hand amount", 0.0, 2.0, 0.05, 1.0),
    slider("main_speed", "Main hand tempo", 0.5, 1.5, 0.05, 1.0),
    slider("off_speed", "Off hand tempo", 0.5, 1.5, 0.05, 1.0),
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
    pub const TEMPO: usize = 11;
    pub const IDLE: usize = 12;
    pub const WALK: usize = 13;
    pub const SPRINT: usize = 14;
    pub const SMOOTH: usize = 15;
}

/// Per category: [`PLACE`] then animation values.
pub const PROFILE: [Field; 16] = [
    PLACE[0], PLACE[1], PLACE[2], PLACE[3], PLACE[4], PLACE[5],
    slider("scale", "Item scale", 0.3, 2.0, 0.05, 1.0),
    slider("intensity", "Intensity", 0.0, 2.0, 0.05, 1.0),
    slider("swing_speed", "Swing speed", 0.4, 2.0, 0.05, 1.0),
    slider("swing_angle", "Swing angle", 0.0, 2.0, 0.05, 1.0),
    choice("style", "Swing style", STYLES, 0),
    slider("tempo", "Idle tempo", 0.5, 1.5, 0.05, 1.0),
    slider("idle", "Idle motion", 0.0, 2.0, 0.05, 1.0),
    slider("walk", "Walk motion", 0.0, 2.0, 0.05, 1.0),
    slider("sprint", "Sprint motion", 0.0, 2.0, 0.05, 1.0),
    slider("smooth", "Smoothness", 0.0, 2.0, 0.05, 1.0),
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
    Spear,
    Rod,
}

pub const CATEGORIES: [(Category, &str, &str, usize); 15] = [
    (Category::Sword, "sword", "Swords", 1),
    (Category::Axe, "axe", "Axes", 2),
    (Category::Pickaxe, "pickaxe", "Pickaxes", 3),
    (Category::Shovel, "shovel", "Shovels", 4),
    (Category::Hoe, "hoe", "Hoes", 5),
    (Category::Bow, "bow", "Bows", 0),
    (Category::Crossbow, "crossbow", "Crossbows", 0),
    (Category::Shield, "shield", "Shields", 0),
    (Category::Trident, "trident", "Tridents", 6),
    (Category::Food, "food", "Food", 0),
    (Category::Potion, "potion", "Potions", 0),
    (Category::Block, "block", "Blocks", 7),
    (Category::Other, "other", "Other items", 6),
    (Category::Spear, "spear", "Spears", 6),
    (Category::Rod, "rod", "Fishing rods", 0),
];

/// How much each kind of item settles on its spring by default: a trident carries weight, a spear is quick.
fn default_smooth(c: Category) -> f32 {
    match c {
        Category::Trident => 1.3,
        Category::Shield => 1.15,
        Category::Spear => 0.7,
        _ => 1.0,
    }
}

/// How fast each kind of item idles by default: a trident is slow and heavy, a spear quick and light.
fn default_tempo(c: Category) -> f32 {
    match c {
        Category::Trident => 0.8,
        Category::Shield => 0.9,
        Category::Spear => 1.25,
        _ => 1.0,
    }
}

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
            "fishing_rod" => Category::Rod,
            _ if ends("_spear") => Category::Spear,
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

pub const PRESETS: [&str; 7] = ["Default", "Smooth", "Cinematic", "Dynamic", "Combat", "Lightweight", "Items only"];

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub global: [f32; 32],
    /// Main, off.
    pub hands: [[f32; 7]; 2],
    /// The arm alone, to line it up with the item.
    pub arms: [[f32; 7]; 2],
    pub profiles: [[f32; 16]; 15],
    /// The off hand and off arm as they were before "Mirror both hands" was switched on,
    /// so switching it off gives them back.
    pub stash: [[f32; 7]; 2],
}

/// A hand's placement as seen from the other side of the body: left/right swaps,
/// as do two of the three turns. (Up/down, near/far, tilt and scale are the same
/// on both sides.) Applying it twice gives the original back.
pub fn mirrored(v: &[f32; 7]) -> [f32; 7] {
    // Written without negating zero, so a saved file does not fill up with "-0".
    let flip = |x: f32| if x == 0.0 { 0.0 } else { -x };
    [flip(v[0]), v[1], v[2], v[3], flip(v[4]), flip(v[5]), v[6]]
}

impl Default for Config {
    fn default() -> Self {
        let mut profiles = [PROFILE.map(|f| f.default); 15];
        for (i, c) in CATEGORIES.iter().enumerate() {
            profiles[i][p::STYLE] = c.3 as f32;
            profiles[i][p::TEMPO] = default_tempo(c.0);
            profiles[i][p::SMOOTH] = default_smooth(c.0);
        }
        let place = PLACE.map(|f| f.default);
        Config { global: GLOBAL.map(|f| f.default), hands: [place; 2], arms: [place; 2], profiles, stash: [place; 2] }
    }
}

impl Config {
    pub fn preset(index: usize) -> Config {
        let mut c = Config::default();
        let gl = &mut c.global;
        let motion = [g::IDLE, g::WALK, g::SPRINT, g::LOOK, g::JUMP, g::SNEAK, g::SWIM, g::CLIMB];
        match index {
            // Soft and floaty: everything a little quieter, settling slowly.
            1 => {
                for i in motion {
                    gl[i] = 0.7;
                }
                gl[g::SWING_ANGLE] = 0.85;
                gl[g::SMOOTH] = 0.85;
                gl[g::LOOK] = 1.2;
            }
            // Slow and large, with a lot of weight.
            2 => {
                gl[g::SPEED] = 0.8;
                gl[g::SMOOTH] = 0.8;
                gl[g::LOOK] = 1.6;
                gl[g::SWITCH] = 1.5;
                gl[g::SWING_SPEED] = 0.85;
                gl[g::SWING_ANGLE] = 1.25;
            }
            // Big, lively movement.
            3 => {
                for i in motion {
                    gl[i] = 1.5;
                }
                gl[g::SWING_ANGLE] = 1.2;
                gl[g::SWING_SPEED] = 1.1;
            }
            // Quick and sharp: fast swings and switching, little idling.
            4 => {
                gl[g::SWING_SPEED] = 1.2;
                gl[g::SWING_ANGLE] = 1.15;
                gl[g::IDLE] = 0.6;
                gl[g::SMOOTH] = 0.3;
                gl[g::EQUIP_SPEED] = 1.6;
                gl[g::UNEQUIP_SPEED] = 1.6;
                gl[g::COMBO] = 1.0;
            }
            // The least work for the phone: no spring, no pack lookups, small hands, little idling.
            5 => {
                gl[g::SMOOTH] = 0.0;
                gl[g::PACKS] = 0.0;
                gl[g::HAND_SCALE] = 0.85;
                gl[g::IDLE] = 0.5;
                gl[g::WALK] = 0.6;
                gl[g::LOOK] = 0.5;
            }
            6 => {
                gl[g::ARMS] = 0.0;
            }
            _ => {}
        }
        c
    }

    pub fn mirroring(&self) -> bool {
        self.global[g::MIRROR] > 0.5
    }

    /// Switches "Mirror both hands". Turning it on makes the off hand and arm the
    /// reflection of the main ones (keeping what they were); turning it off gives
    /// the old off hand and arm back.
    pub fn set_mirror(&mut self, on: bool) {
        if on == self.mirroring() {
            return;
        }
        self.global[g::MIRROR] = on as u8 as f32;
        if on {
            self.stash = [self.hands[1], self.arms[1]];
            self.sync_mirror();
        } else {
            self.hands[1] = self.stash[0];
            self.arms[1] = self.stash[1];
        }
    }

    /// The off hand and arm become the reflection of the main ones.
    pub fn sync_mirror(&mut self) {
        self.hands[1] = mirrored(&self.hands[0]);
        self.arms[1] = mirrored(&self.arms[0]);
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
        for (name, values) in ["stash_hand", "stash_arm"].iter().zip(self.stash) {
            for (f, v) in PLACE.iter().zip(values) {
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
        let (mut saw_spear, mut saw_rod) = (false, false);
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
                "stash_hand" => (&PLACE, &mut c.stash[0]),
                "stash_arm" => (&PLACE, &mut c.stash[1]),
                _ => match CATEGORIES.iter().position(|x| x.1 == section) {
                    Some(i) => {
                        saw_spear |= CATEGORIES[i].0 == Category::Spear;
                        saw_rod |= CATEGORIES[i].0 == Category::Rod;
                        (&PROFILE, &mut c.profiles[i])
                    }
                    None => continue,
                },
            };
            if let Some(i) = fields.iter().position(|f| f.key == name) {
                values[i] = fields[i].clamp(v);
            }
        }
        // Before 0.9.0 spears shared the trident's settings and fishing rods the "other" ones:
        // a file without their own starts from those (position, scale and swing, not the new motion fields).
        let own = |c: Category| CATEGORIES.iter().position(|x| x.0 == c).unwrap_or(0);
        for (new, old, seen) in [(Category::Spear, Category::Trident, saw_spear), (Category::Rod, Category::Other, saw_rod)] {
            if !seen {
                let from = c.profiles[own(old)];
                c.profiles[own(new)][..=p::STYLE].copy_from_slice(&from[..=p::STYLE]);
            }
        }
        // A file written by hand or by an older version cannot leave the hands out of step.
        if c.mirroring() {
            c.sync_mirror();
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
    fn mirroring_swaps_sides_and_undoes_itself() {
        let v = [0.2, -0.1, 0.3, 15.0, 40.0, -25.0, 1.2];
        assert_eq!(mirrored(&v), [-0.2, -0.1, 0.3, 15.0, -40.0, 25.0, 1.2]);
        assert_eq!(mirrored(&mirrored(&v)), v);
        // Zero stays zero, not "-0".
        assert_eq!(mirrored(&[0.0; 7])[0].to_bits(), 0.0f32.to_bits());
    }

    #[test]
    fn switching_mirror_on_and_off_gives_the_off_hand_back() {
        let mut c = Config::default();
        c.hands[0] = [0.1, 0.05, -0.2, 10.0, 20.0, 30.0, 1.1];
        c.hands[1] = [0.3, 0.0, 0.1, 0.0, -50.0, 5.0, 0.8];
        c.arms[0][1] = 0.07;
        let (off, arm_off) = (c.hands[1], c.arms[1]);
        c.set_mirror(true);
        assert_eq!(c.hands[1], mirrored(&c.hands[0]));
        assert_eq!(c.arms[1], mirrored(&c.arms[0]));
        // Setting it again changes nothing.
        c.set_mirror(true);
        assert_eq!(c.stash, [off, arm_off]);
        c.set_mirror(false);
        assert_eq!((c.hands[1], c.arms[1]), (off, arm_off));
        assert_eq!(c.hands[0], [0.1, 0.05, -0.2, 10.0, 20.0, 30.0, 1.1]);
    }

    #[test]
    fn the_mirror_setting_survives_a_restart() {
        let mut c = Config::default();
        c.hands[1] = [0.3, 0.0, 0.1, 0.0, -50.0, 5.0, 0.8];
        c.set_mirror(true);
        c.hands[0][0] = -0.25;
        c.sync_mirror();
        let back = Config::load(&c.save());
        assert_eq!(back, c);
        assert!(back.mirroring());
        assert_eq!(back.hands[1][0], 0.25);
    }

    #[test]
    fn a_file_from_before_mirroring_loads_unchanged() {
        // Version 0.6.1 wrote no mirror or stash lines at all.
        let old = "global.speed=1.25\nmain.x=0.1\noff.x=0.4\nsword.ry=12\n";
        let c = Config::load(&old);
        assert!(!c.mirroring());
        assert_eq!((c.global[g::SPEED], c.hands[0][0], c.hands[1][0], c.profiles[0][4]), (1.25, 0.1, 0.4, 12.0));
    }

    #[test]
    fn a_hand_edited_file_cannot_unmirror_a_mirrored_pair() {
        let c = Config::load("global.mirror=1\nmain.x=0.2\noff.x=0.5\n");
        assert_eq!(c.hands[1][0], -0.2);
    }

    #[test]
    fn every_bad_number_falls_back_to_the_default() {
        let c = Config::load("global.speed=inf\nmain.x=-inf\noff.rz=NaN\nsword.scale=1e99\naxe.scale=1e30\nsword.style=9\n");
        assert_eq!(c.global[g::SPEED], GLOBAL[g::SPEED].default);
        assert_eq!(c.hands[0][0], 0.0);
        assert_eq!(c.hands[1][5], 0.0);
        // Too big to be a number at all falls back; big but finite is clamped.
        assert_eq!(c.profiles[0][6], 1.0);
        assert_eq!(c.profiles[1][6], 2.0);
        assert_eq!(c.profiles[0][p::STYLE], (STYLES.len() - 1) as f32);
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

    #[test]
    fn every_default_is_inside_its_own_limits() {
        for f in GLOBAL.iter().chain(PLACE.iter()).chain(PROFILE.iter()) {
            assert!(f.min <= f.default && f.default <= f.max && f.min < f.max, "{}", f.key);
        }
    }

    #[test]
    fn a_file_from_the_last_version_gets_the_new_settings_at_their_defaults() {
        let c = Config::load("global.speed=1.25\nglobal.mirror=0\nsword.style=2\n");
        for i in [g::EQUIP_SPEED, g::UNEQUIP_SPEED, g::BOB, g::MAIN_AMOUNT, g::OFF_AMOUNT, g::MAIN_SPEED, g::OFF_SPEED] {
            assert_eq!(c.global[i], GLOBAL[i].default, "{}", GLOBAL[i].key);
        }
        assert_eq!(c.profiles[0][p::TEMPO], 1.0);
        assert_eq!(c.profiles[0][p::STYLE], 2.0);
    }

    #[test]
    fn new_settings_are_saved_and_kept_within_limits() {
        let mut c = Config::default();
        c.global[g::BOB] = 0.3;
        c.profiles[4][p::TEMPO] = 1.25;
        assert_eq!(Config::load(&c.save()), c);
        let wild = Config::load("global.unequip_speed=0.1\nglobal.equip_speed=50\nshovel.tempo=-4\n");
        assert_eq!(wild.global[g::UNEQUIP_SPEED], 1.0);
        assert_eq!(wild.global[g::EQUIP_SPEED], 3.0);
        assert_eq!(wild.profiles[3][p::TEMPO], 0.5);
    }

    fn at(c: Category) -> usize {
        CATEGORIES.iter().position(|x| x.0 == c).unwrap()
    }

    #[test]
    fn spears_and_rods_have_their_own_categories() {
        assert_eq!(Category::of("minecraft:iron_spear", false, false, false), Category::Spear);
        assert_eq!(Category::of("minecraft:trident", false, false, false), Category::Trident);
        assert_eq!(Category::of("minecraft:fishing_rod", false, false, false), Category::Rod);
        assert_ne!(at(Category::Spear), at(Category::Trident));
        assert_ne!(at(Category::Rod), at(Category::Other));
    }

    #[test]
    fn an_old_file_gives_spears_and_rods_the_settings_they_shared_before() {
        let k = PROFILE[0].key;
        let old = format!("trident.{k}=0.1\ntrident.swing_speed=1.5\nother.{k}=-0.1\n");
        let c = Config::load(&old);
        let f = |k: &str| PROFILE.iter().position(|f| f.key == k).unwrap();
        assert_eq!(c.profiles[at(Category::Spear)][f(k)], 0.1);
        assert_eq!(c.profiles[at(Category::Spear)][f("swing_speed")], 1.5);
        assert_eq!(c.profiles[at(Category::Rod)][f(k)], -0.1);
        // The new motion fields start at their own defaults.
        assert_eq!(c.profiles[at(Category::Spear)][p::IDLE], 1.0);
        assert_eq!(c.profiles[at(Category::Spear)][p::SMOOTH], Config::default().profiles[at(Category::Spear)][p::SMOOTH]);
        // A file that already has a spear section is left as it is.
        let c = Config::load(&format!("trident.{k}=0.1\nspear.{k}=0.2\n"));
        assert_eq!(c.profiles[at(Category::Spear)][f(k)], 0.2);
    }

    #[test]
    fn the_new_motion_fields_round_trip_stay_in_range_and_ignore_bad_values() {
        let mut c = Config::default();
        for cat in [Category::Spear, Category::Trident, Category::Shield] {
            c.profiles[at(cat)][p::IDLE] = 0.4;
            c.profiles[at(cat)][p::WALK] = 1.6;
            c.profiles[at(cat)][p::SPRINT] = 0.2;
            c.profiles[at(cat)][p::SMOOTH] = 1.9;
        }
        assert_eq!(Config::load(&c.save()), c);
        let bad = Config::load("spear.idle=99\nspear.walk=nan\nspear.sprint=-4\n");
        let d = Config::default();
        assert_eq!(bad.profiles[at(Category::Spear)][p::IDLE], PROFILE[p::IDLE].max);
        assert_eq!(bad.profiles[at(Category::Spear)][p::WALK], d.profiles[at(Category::Spear)][p::WALK]);
        assert_eq!(bad.profiles[at(Category::Spear)][p::SPRINT], PROFILE[p::SPRINT].min);
    }

    #[test]
    fn each_built_in_preset_differs_and_items_only_hides_the_arms() {
        let d = Config::preset(0);
        for i in 1..PRESETS.len() {
            assert_ne!(Config::preset(i), d, "{} is the same as Default", PRESETS[i]);
        }
        assert_eq!(Config::preset(6).global[g::ARMS], 0.0);
        assert_eq!(d.global[g::ARMS], 1.0);
    }
}
