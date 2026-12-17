//! The settings screen as data: what is on it, where, and what a tap does.
use crate::config::{g, mirrored, Category, Config, Field, Kind, CATEGORIES, GLOBAL, PLACE, PRESETS, PROFILE};
use crate::studio;

pub const TABS: [&str; 7] = ["Overview", "Hands", "Items", "Movement", "Studio", "Presets", "Advanced"];
/// The heading of each page.
pub const TITLES: [&str; 7] = ["Overview", "Hand Editor", "Item Animations", "Movement", "Animation Studio", "Presets", "Advanced Settings"];
const HOME: usize = 0;
const HANDS: usize = 1;
const ITEMS: usize = 2;
const MOVE: usize = 3;
pub const STUDIO: usize = 4;
const PRESET_TAB: usize = 5;
const ADVANCED: usize = 6;
/// The sidebar's width.
const SIDE: f32 = 46.0;
/// The item groups of the Items page.
const GROUPS: [(&str, &[Category]); 4] = [
    ("Combat", &[Category::Sword, Category::Axe, Category::Spear, Category::Trident, Category::Shield]),
    ("Tools", &[Category::Pickaxe, Category::Shovel, Category::Hoe]),
    ("Utility", &[Category::Bow, Category::Crossbow, Category::Rod, Category::Block, Category::Other]),
    ("Consumables", &[Category::Food, Category::Potion]),
];
/// The file Export writes and Import reads, in the mod's config folder.
pub const EXPORT_FILE: &str = "lively_hands-export.txt";

/// How many custom presets can be kept.
pub const SLOTS: usize = 8;
/// The longest name a custom preset can have.
pub const NAME_LENGTH: usize = 18;

/// The quick settings of the Overview.
const HOME_ROWS: [usize; 4] = [g::ENABLED, g::SPEED, g::INTENSITY, g::SMOOTH];
/// What each kind of movement does, then how all of it is blended and timed.
const MOVE_ROWS: [usize; 20] = [g::IDLE, g::WALK, g::SPRINT, g::JUMP, g::SNEAK, g::SWIM, g::CLIMB,
    g::SWING_SPEED, g::SWING_ANGLE, g::ACTIONS, g::COMBO,
    g::SPEED, g::INTENSITY, g::SMOOTH, g::TRANSITION, g::LOOK, g::BOB,
    g::EQUIP_SPEED, g::UNEQUIP_SPEED, g::SWITCH];
const ADVANCED_ROWS: [usize; 6] = [g::ARMS, g::PACKS, g::HAND_SCALE, g::ARM_X, g::ARM_Y, g::ARM_Z];

/// The global rows of a tab that has only those.
fn global_rows(tab: usize) -> &'static [usize] {
    match tab {
        HOME => &HOME_ROWS,
        MOVE => &MOVE_ROWS,
        ADVANCED => &ADVANCED_ROWS,
        _ => &[],
    }
}

/// Amount and tempo of one side's hand, shown under its placement.
fn side_rows(side: usize) -> [usize; 2] {
    if side == 0 { [g::MAIN_AMOUNT, g::MAIN_SPEED] } else { [g::OFF_AMOUNT, g::OFF_SPEED] }
}

/// The same setting for the other hand.
fn partner(i: usize) -> Option<usize> {
    match i {
        g::MAIN_AMOUNT => Some(g::OFF_AMOUNT),
        g::OFF_AMOUNT => Some(g::MAIN_AMOUNT),
        g::MAIN_SPEED => Some(g::OFF_SPEED),
        g::OFF_SPEED => Some(g::MAIN_SPEED),
        _ => None,
    }
}

/// One adjustable value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Global(usize),
    Hand(usize, usize),
    Profile(usize, usize),
}

impl Setting {
    pub fn field(self) -> Field {
        match self {
            Setting::Global(i) => GLOBAL[i],
            Setting::Hand(_, i) => PLACE[i],
            Setting::Profile(_, i) => PROFILE[i],
        }
    }
    pub fn get(self, c: &Config) -> f32 {
        match self {
            Setting::Global(i) => c.global[i],
            Setting::Hand(h, i) => if h < 2 { c.hands[h][i] } else { c.arms[h - 2][i] },
            Setting::Profile(p, i) => c.profiles[p][i],
        }
    }
    pub fn set(self, c: &mut Config, v: f32) {
        let f = self.field();
        // Snap to the step so the shown number is the stored one.
        let v = f.clamp(((f.clamp(v) / f.step).round()) * f.step);
        match self {
            Setting::Global(g::MIRROR) => c.set_mirror(v > 0.5),
            Setting::Global(i) => {
                c.global[i] = v;
                // How much and how fast a hand moves is not a position: the other hand takes the same.
                if c.mirroring() {
                    if let Some(j) = partner(i) {
                        c.global[j] = v;
                    }
                }
            }
            Setting::Hand(h, i) => {
                let arm = h >= 2;
                let side = h % 2;
                let table = if arm { &mut c.arms } else { &mut c.hands };
                table[side][i] = v;
                // The other hand takes the reflected value: sides swap on left/right and two turns.
                if c.global[g::MIRROR] > 0.5 {
                    let mut one = [0.0; 7];
                    one[i] = v;
                    let table = if arm { &mut c.arms } else { &mut c.hands };
                    table[1 - side][i] = mirrored(&one)[i];
                }
            }
            Setting::Profile(p, i) => c.profiles[p][i] = v,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preview {
    Swing,
    Switch,
    Walk,
    Sprint,
    Jump,
    Eat,
    Block,
}

impl Preview {
    pub fn label(self) -> &'static str {
        match self {
            Preview::Swing => "Swing",
            Preview::Switch => "Switch",
            Preview::Walk => "Walk",
            Preview::Sprint => "Sprint",
            Preview::Jump => "Jump",
            Preview::Eat => "Eat",
            Preview::Block => "Block",
        }
    }
}

/// The preview buttons each page offers.
fn previews(tab: usize) -> &'static [Preview] {
    use Preview::*;
    match tab {
        ITEMS => &[Swing, Switch, Eat, Block],
        MOVE => &[Walk, Sprint, Jump, Switch],
        HANDS => &[Swing, Switch, Walk, Sprint],
        _ => &[],
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Tab(usize),
    Hand(usize),
    /// Copy the main hand (or arm) to the off one, or the other way, reflected.
    CopyHand(bool),
    Page(i32),
    Toggle(Setting),
    Cycle(Setting, i32),
    Step(Setting, i32),
    Slide(Setting),
    Edit(Setting),
    OpenCategories,
    OpenCopy,
    Pick(usize),
    CloseList,
    UseHeld,
    Preview(Preview),
    Preset(usize),
    Slot(usize),
    SaveSlot(usize),
    LoadSlot(usize),
    RenameSlot(usize),
    DuplicateSlot(usize),
    DeleteSlot(usize),
    /// One setting back to its default.
    ResetOne(Setting),
    /// Reset the main hand, the off hand, or both (0, 1, 2).
    ResetHands(usize),
    StudioItem(usize),
    StudioClip(usize),
    StudioHand(usize),
    StudioPlay,
    StudioRestart,
    StudioSpeed(i32),
    StudioPower(i32),
    /// Open the settings of the item the Studio is showing.
    StudioEdit,
    Export,
    Import,
    ResetSection,
    ResetAll,
    Revert,
    Apply,
    Done,
}

/// What the caller has to do after a tap, beyond changing the settings.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    None,
    Save,
    Close,
    SaveSlot(usize),
    LoadSlot(usize),
    RenameSlot(usize, String),
    DuplicateSlot(usize),
    DeleteSlot(usize),
    Preview(Preview),
    /// Start the Studio's clip from its beginning.
    StudioRestart,
    Export,
    Import,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Categories,
    CopyTo,
}

/// What the Animation Studio is playing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Studio {
    pub item: usize,
    pub clip: usize,
    /// 0 main hand, 1 off hand, 2 both.
    pub hand: usize,
    pub playing: bool,
    /// A clip has been picked, so the hands are being driven.
    pub on: bool,
    pub speed: f32,
    pub power: f32,
}

impl Default for Studio {
    fn default() -> Self {
        Studio { item: 0, clip: 0, hand: 2, playing: true, on: false, speed: 1.0, power: 1.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Ui {
    pub studio: Studio,
    /// When the page last changed, for the fade.
    pub tab_at: f32,
    /// The last tap on "Import": it needs a second one.
    pub confirm_import: bool,
    pub tab: usize,
    pub hand: usize,
    pub category: usize,
    pub page: usize,
    pub list: Option<List>,
    /// A value being typed.
    pub editing: Option<(Setting, String)>,
    /// The last tap on "Reset all": it needs a second one.
    pub armed: bool,
    pub message: String,
    /// The settings when the screen opened, for Revert.
    pub opened: Option<Config>,
    /// The item category in the main hand.
    pub held: Option<Category>,
    /// The custom preset picked, and the names of the ones that exist.
    pub slot: usize,
    pub slots: [Option<String>; SLOTS],
    /// A name being typed for a custom preset.
    pub naming: Option<(usize, String)>,
    /// The last tap on "Delete": it needs a second one.
    pub confirm_delete: bool,
    /// The custom preset last loaded, for the Home page.
    pub preset: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    Button { on: bool },
    Tab { on: bool },
    /// The name in the sidebar, and a page heading.
    Brand,
    Title,
    /// Small text in the sidebar.
    Side,
    Status { changed: bool },
    /// The line that explains what the pointer is over.
    Tip,
    Bar { fill: f32 },
    Value { editing: bool },
    Text,
}

#[derive(Clone, Debug)]
pub struct El {
    pub rect: [f32; 4],
    pub text: String,
    pub look: Look,
    pub action: Option<Action>,
}

pub const ROW: f32 = 16.0;

/// The sidebar's rectangle inside the panel.
pub fn sidebar(panel: [f32; 4]) -> [f32; 4] {
    [panel[0] + 3.0, panel[1] + 3.0, SIDE, panel[3] - 6.0]
}

/// The panel's rectangle: a column beside the hand being edited.
pub fn panel(screen: [f32; 2], ui: &Ui, left_handed: bool) -> [f32; 4] {
    let w = (screen[0] * 0.66).clamp(210.0, 300.0).min(screen[0] - 8.0);
    let editing_left = left_handed != (ui.tab == HANDS && ui.hand % 2 == 1);
    let x = if editing_left { screen[0] - w - 4.0 } else { 4.0 };
    [x, 4.0, w, screen[1] - 8.0]
}

pub fn show(v: f32, f: &Field) -> String {
    match f.kind {
        Kind::Toggle => if v > 0.5 { "On" } else { "Off" }.to_owned(),
        Kind::Choice(names) => names[(v.round() as usize).min(names.len() - 1)].to_owned(),
        Kind::Slider if f.step >= 1.0 => format!("{v:.0}"),
        Kind::Slider => format!("{v:.2}"),
    }
}

fn button(rect: [f32; 4], text: impl Into<String>, on: bool, action: Action) -> El {
    El { rect, text: text.into(), look: Look::Button { on }, action: Some(action) }
}
fn text(rect: [f32; 4], t: impl Into<String>) -> El {
    El { rect, text: t.into(), look: Look::Text, action: None }
}

/// A row of buttons, wider where their names are longer.
fn strip_weighted(out: &mut Vec<El>, rect: [f32; 4], items: &[(&str, bool, Action)], weights: &[f32]) {
    let gap = 2.0;
    let room = rect[2] - gap * (items.len() as f32 - 1.0);
    let total: f32 = weights.iter().sum();
    let mut x = rect[0];
    for ((label, on, action), weight) in items.iter().zip(weights) {
        let w = room * weight / total;
        out.push(button([x, rect[1], w, rect[3]], *label, *on, *action));
        x += w + gap;
    }
}

/// A row of equal buttons.
fn strip(out: &mut Vec<El>, rect: [f32; 4], items: &[(&str, bool, Action)]) {
    let gap = 2.0;
    let w = (rect[2] - gap * (items.len() as f32 - 1.0)) / items.len() as f32;
    for (i, (label, on, action)) in items.iter().enumerate() {
        out.push(button([rect[0] + i as f32 * (w + gap), rect[1], w, rect[3]], *label, *on, *action));
    }
}

fn row(out: &mut Vec<El>, rect: [f32; 4], setting: Setting, c: &Config, ui: &Ui) {
    let [x, y, w, h] = rect;
    let f = setting.field();
    let v = setting.get(c);
    let label = (w * 0.34).floor();
    // Tapping the name puts the setting back to its default.
    out.push(El { rect: [x, y, label, h], text: f.label.to_owned(), look: Look::Text, action: Some(Action::ResetOne(setting)) });
    let cx = x + label + 2.0;
    let cw = w - label - 2.0;
    match f.kind {
        Kind::Toggle => out.push(button([cx, y, cw, h], show(v, &f), v > 0.5, Action::Toggle(setting))),
        Kind::Choice(_) => {
            out.push(button([cx, y, 12.0, h], "<", false, Action::Cycle(setting, -1)));
            out.push(button([cx + 14.0, y, cw - 28.0, h], show(v, &f), true, Action::Cycle(setting, 1)));
            out.push(button([cx + cw - 12.0, y, 12.0, h], ">", false, Action::Cycle(setting, 1)));
        }
        Kind::Slider => {
            let value = 28.0;
            let bar = cw - 12.0 * 2.0 - value - 6.0;
            out.push(button([cx, y, 12.0, h], "-", false, Action::Step(setting, -1)));
            out.push(El {
                rect: [cx + 14.0, y, bar, h],
                text: String::new(),
                look: Look::Bar { fill: (v - f.min) / (f.max - f.min) },
                action: Some(Action::Slide(setting)),
            });
            out.push(button([cx + 16.0 + bar, y, 12.0, h], "+", false, Action::Step(setting, 1)));
            let typing = ui.editing.as_ref().filter(|e| e.0 == setting);
            out.push(El {
                rect: [x + w - value, y, value, h],
                text: typing.map_or_else(|| show(v, &f), |e| format!("{}_", e.1)),
                look: Look::Value { editing: typing.is_some() },
                action: Some(Action::Edit(setting)),
            });
        }
    }
}

/// A label with "-", a shown value and "+" for something that is not a saved setting.
fn stepper(out: &mut Vec<El>, rect: [f32; 4], label: &str, value: String, down: Action, up: Action) {
    let [x, y, w, h] = rect;
    let label_w = (w * 0.34).floor();
    out.push(text([x, y, label_w, h], label));
    let cx = x + label_w + 2.0;
    let cw = w - label_w - 2.0;
    out.push(button([cx, y, 14.0, h], "-", false, down));
    out.push(El { rect: [cx + 16.0, y, cw - 32.0, h], text: value, look: Look::Value { editing: false }, action: None });
    out.push(button([cx + cw - 14.0, y, 14.0, h], "+", false, up));
}

fn settings_of(ui: &Ui) -> Vec<Setting> {
    match ui.tab {
        HANDS => {
            let mut rows: Vec<Setting> = (0..PLACE.len()).map(|i| Setting::Hand(ui.hand, i)).collect();
            rows.extend(side_rows(ui.hand % 2).iter().map(|&i| Setting::Global(i)));
            rows
        }
        ITEMS => (0..PROFILE.len()).map(|i| Setting::Profile(ui.category, i)).collect(),
        tab => global_rows(tab).iter().map(|&i| Setting::Global(i)).collect(),
    }
}

/// How many setting rows fit on one page.
fn per_page(area: f32) -> usize {
    ((area / (ROW + 1.0)).floor() as usize).max(1)
}

/// The name of the built-in preset these settings are, or what they are otherwise.
pub fn current_preset(c: &Config, ui: &Ui) -> String {
    for (i, name) in PRESETS.iter().enumerate() {
        let mut p = Config::preset(i);
        if c.mirroring() {
            p.set_mirror(true);
        }
        if p.global == c.global && p.hands == c.hands && p.arms == c.arms && p.profiles == c.profiles {
            return (*name).to_owned();
        }
    }
    ui.preset.clone().map_or_else(|| "Custom".to_owned(), |n| format!("{n} (changed)"))
}

/// A name that is safe to keep in a file and show on a button.
pub fn clean_name(typed: &str) -> String {
    let kept: String = typed
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(NAME_LENGTH)
        .collect();
    kept.trim().to_owned()
}

pub fn default_name(slot: usize) -> String {
    format!("My setup {}", slot + 1)
}

pub fn layout(screen: [f32; 2], ui: &Ui, c: &Config, left_handed: bool) -> Vec<El> {
    let [px, py, pw, ph] = panel(screen, ui, left_handed);
    let side = sidebar([px, py, pw, ph]);
    let x = px + SIDE + 7.0;
    let w = px + pw - 4.0 - x;
    let mut out = Vec::new();

    // The sidebar: the name, the version, the pages and whether anything was changed.
    out.push(El { rect: [side[0] + 2.0, side[1] + 1.0, SIDE - 4.0, 8.0], text: "LIVELY".into(), look: Look::Brand, action: None });
    out.push(El { rect: [side[0] + 2.0, side[1] + 9.0, SIDE - 4.0, 8.0], text: "HANDS".into(), look: Look::Brand, action: None });
    out.push(El { rect: [side[0] + 2.0, side[1] + 18.0, SIDE - 4.0, 8.0], text: format!("v{}", env!("CARGO_PKG_VERSION")), look: Look::Side, action: None });
    let tabs_top = side[1] + 29.0;
    let status_h = 10.0;
    let th = ((side[3] - 29.0 - status_h - 2.0) / TABS.len() as f32 - 1.0).min(18.0);
    for (i, name) in TABS.iter().enumerate() {
        out.push(El {
            rect: [side[0] + 1.0, tabs_top + i as f32 * (th + 1.0), SIDE - 2.0, th],
            text: (*name).to_owned(),
            look: Look::Tab { on: ui.tab == i },
            action: Some(Action::Tab(i)),
        });
    }
    let changed = ui.opened.as_ref().is_some_and(|o| o != c);
    out.push(El {
        rect: [side[0] + 1.0, side[1] + side[3] - status_h, SIDE - 2.0, status_h],
        text: if changed { "Edited" } else { "Unchanged" }.into(),
        look: Look::Status { changed },
        action: None,
    });

    // The footer: save and reset controls, and the line that explains what is under the pointer.
    let foot = py + ph - 17.0;
    let tip_y = foot - 11.0;
    strip_weighted(&mut out, [x, foot, w, 14.0], &[
        ("Reset", false, Action::ResetSection),
        (if ui.armed { "Sure?" } else { "Reset all" }, ui.armed, Action::ResetAll),
        ("Revert", false, Action::Revert),
        ("Apply", false, Action::Apply),
        ("Done", false, Action::Done),
    ], &[1.0, 1.55, 1.15, 1.0, 1.0]);
    out.push(El { rect: [x, tip_y, w, 9.0], text: ui.message.clone(), look: Look::Tip, action: None });

    let heading = py + 4.0;
    let mut top = py + 18.0;
    let title = |out: &mut Vec<El>, label: &str, room: f32| {
        out.push(El { rect: [x, heading, w - room, 11.0], text: label.to_owned(), look: Look::Title, action: None });
    };

    if let Some(list) = ui.list {
        title(&mut out, if list == List::CopyTo { "Copy these settings to:" } else { "Choose a category:" }, 40.0);
        out.push(button([x + w - 38.0, heading, 38.0, 11.0], "Back", false, Action::CloseList));
        let all = list == List::CopyTo;
        let lines: usize = GROUPS.iter().map(|g| g.1.len().div_ceil(3)).sum::<usize>() + usize::from(all);
        let heads = GROUPS.len() as f32 * 8.0 + if all { 8.0 } else { 0.0 };
        let h = ((tip_y - 2.0 - top - heads) / lines as f32).clamp(9.0, ROW + 1.0);
        for (name, members) in GROUPS {
            out.push(text([x, top, w, 8.0], name));
            top += 8.0;
            for (n, cat) in members.iter().enumerate() {
                let Some(i) = CATEGORIES.iter().position(|e| e.0 == *cat) else { continue };
                let cw = (w - 4.0) / 3.0;
                let rect = [x + (n % 3) as f32 * (cw + 2.0), top + (n / 3) as f32 * h, cw, h - 1.0];
                out.push(button(rect, CATEGORIES[i].2, i == ui.category, Action::Pick(i)));
            }
            top += members.len().div_ceil(3) as f32 * h;
        }
        if all {
            out.push(text([x, top, w, 8.0], "Everything"));
            out.push(button([x, top + 8.0, w, h - 1.0], "All of them", false, Action::Pick(CATEGORIES.len())));
        }
        return out;
    }
    title(&mut out, TITLES[ui.tab.min(TITLES.len() - 1)], 68.0);

    match ui.tab {
        HANDS => {
            strip(&mut out, [x, top, w, 14.0], &[
                // "Hand" moves the hand and its item together; "arm" moves the arm alone.
                ("Main hand", ui.hand == 0, Action::Hand(0)),
                ("Off hand", ui.hand == 1, Action::Hand(1)),
                ("Main arm", ui.hand == 2, Action::Hand(2)),
                ("Off arm", ui.hand == 3, Action::Hand(3)),
            ]);
            top += 16.0;
            let mirror = c.mirroring();
            strip(&mut out, [x, top, w, 14.0], &[
                (if mirror { "Mirror: On" } else { "Mirror: Off" }, mirror, Action::Toggle(Setting::Global(g::MIRROR))),
                ("Main > Off", false, Action::CopyHand(true)),
                ("Off > Main", false, Action::CopyHand(false)),
            ]);
            top += 16.0;
            strip(&mut out, [x, top, w, 14.0], &[
                ("Reset main", false, Action::ResetHands(0)),
                ("Reset off", false, Action::ResetHands(1)),
                ("Reset both hands", false, Action::ResetHands(2)),
            ]);
            top += 16.0;
        }
        ITEMS => {
            let held = ui.held.map_or("Held: -".to_owned(), |h| format!("Held: {}", CATEGORIES.iter().find(|e| e.0 == h).map_or("?", |e| e.2)));
            out.push(button([x, top, w * 0.5 - 1.0, 14.0], format!("{} v", CATEGORIES[ui.category].2), true, Action::OpenCategories));
            out.push(button([x + w * 0.5 + 1.0, top, w * 0.5 - 1.0, 14.0], held, false, Action::UseHeld));
            top += 15.0;
            out.push(button([x, top, w, 13.0], "Copy to another category...", false, Action::OpenCopy));
            top += 16.0;
        }
        _ => {}
    }

    if ui.tab == HOME {
        let on = c.global[g::ENABLED] > 0.5;
        out.push(button([x, top, w, 14.0], if on { "Lively Hands: On" } else { "Lively Hands: Off" }, on, Action::Toggle(Setting::Global(g::ENABLED))));
        top += 16.0;
        out.push(text([x, top, w, 10.0], format!("Preset: {}", current_preset(c, ui))));
        top += 11.0;
        let saved = ui.slots.iter().flatten().count();
        out.push(text([x, top, w, 10.0], format!("{saved} of {SLOTS} custom presets saved")));
        top += 12.0;
        for i in &HOME_ROWS[1..] {
            row(&mut out, [x, top, w, ROW], Setting::Global(*i), c, ui);
            top += ROW + 1.0;
        }
        strip(&mut out, [x, top, w, 14.0], &[
            ("Hands", false, Action::Tab(HANDS)),
            ("Items", false, Action::Tab(ITEMS)),
            ("Studio", false, Action::Tab(STUDIO)),
            ("Presets", false, Action::Tab(PRESET_TAB)),
        ]);
        top += 16.0;
        let mirror = c.mirroring();
        strip(&mut out, [x, top, w, 14.0], &[
            (if mirror { "Mirror: On" } else { "Mirror: Off" }, mirror, Action::Toggle(Setting::Global(g::MIRROR))),
            ("Reset both hands", false, Action::ResetHands(2)),
        ]);
        return out;
    }

    if ui.tab == STUDIO {
        let s = &ui.studio;
        let items: Vec<_> = studio::ITEMS.iter().enumerate().map(|(i, n)| (*n, s.item == i, Action::StudioItem(i))).collect();
        strip(&mut out, [x, top, w, 14.0], &items);
        top += 16.0;
        let list = studio::clips(s.item);
        let clips: Vec<_> = list.iter().enumerate().map(|(i, k)| (k.label(), s.on && s.clip == i, Action::StudioClip(i))).collect();
        strip(&mut out, [x, top, w, 14.0], &clips);
        top += 16.0;
        strip(&mut out, [x, top, w, 14.0], &[
            ("Main hand", s.hand == 0, Action::StudioHand(0)),
            ("Off hand", s.hand == 1, Action::StudioHand(1)),
            ("Both", s.hand == 2, Action::StudioHand(2)),
        ]);
        top += 16.0;
        let running = s.on && s.playing;
        strip(&mut out, [x, top, w, 14.0], &[
            (if running { "Pause" } else { "Play" }, running, Action::StudioPlay),
            ("Restart", false, Action::StudioRestart),
            ("Edit item", false, Action::StudioEdit),
        ]);
        top += 16.0;
        stepper(&mut out, [x, top, w, 14.0], "Speed", format!("{:.2}x", s.speed), Action::StudioSpeed(-1), Action::StudioSpeed(1));
        top += 16.0;
        stepper(&mut out, [x, top, w, 14.0], "Intensity", format!("{:.2}x", s.power), Action::StudioPower(-1), Action::StudioPower(1));
        top += 16.0;
        let wants = match s.item {
            0 => Some((Category::Spear, "spear")),
            1 => Some((Category::Trident, "trident")),
            2 => Some((Category::Shield, "shield")),
            _ => None,
        };
        let note = match wants {
            _ if !s.on => "Pick a clip to start.".to_owned(),
            Some((cat, name)) if ui.held != Some(cat) => format!("Hold a {name} to see this clip."),
            _ => "Looping on the item in your hand.".to_owned(),
        };
        out.push(text([x, top, w, 10.0], note));
        return out;
    }

    // Preview buttons sit above the footer where they help.
    let mut bottom = tip_y - 2.0;
    for chunk in previews(ui.tab).chunks(4).rev() {
        bottom -= 15.0;
        let items: Vec<_> = chunk.iter().map(|p| (p.label(), false, Action::Preview(*p))).collect();
        strip(&mut out, [x, bottom, w, 13.0], &items);
    }

    if ui.tab == PRESET_TAB {
        let room = bottom - top;
        // Seven built-in presets in four rows, then the custom ones, then export and import.
        let h = (room / 9.2).min(ROW);
        for (i, pair) in PRESETS.chunks(2).enumerate() {
            let y = top + i as f32 * h;
            let items: Vec<_> = pair.iter().enumerate().map(|(j, n)| (*n, false, Action::Preset(i * 2 + j))).collect();
            strip(&mut out, [x, y, w, h - 2.0], &items);
        }
        top += h * 4.0 + 1.0;
        out.push(text([x, top, w, h - 2.0], "My presets"));
        top += h - 1.0;
        let tags: Vec<String> = (0..SLOTS).map(|i| if ui.slots[i].is_some() { format!("{}*", i + 1) } else { format!("{}", i + 1) }).collect();
        let picks: Vec<_> = tags.iter().enumerate().map(|(i, t)| (t.as_str(), ui.slot == i, Action::Slot(i))).collect();
        strip(&mut out, [x, top, w, h - 2.0], &picks);
        top += h;
        let i = ui.slot.min(SLOTS - 1);
        if let Some((_, typed)) = ui.naming.as_ref().filter(|n| n.0 == i) {
            out.push(El { rect: [x, top, w, h - 2.0], text: format!("Name: {typed}_"), look: Look::Value { editing: true }, action: None });
        } else {
            let name = ui.slots[i].clone().map_or_else(|| format!("{}: empty", i + 1), |n| format!("{}: {n}", i + 1));
            out.push(text([x, top, w, h - 2.0], name));
        }
        top += h;
        strip(&mut out, [x, top, w, h - 2.0], &[
            ("Save", false, Action::SaveSlot(i)),
            ("Load", false, Action::LoadSlot(i)),
            ("Name", ui.naming.is_some(), Action::RenameSlot(i)),
            ("Copy", false, Action::DuplicateSlot(i)),
            (if ui.confirm_delete { "Sure?" } else { "Delete" }, ui.confirm_delete, Action::DeleteSlot(i)),
        ]);
        top += h;
        strip(&mut out, [x, top, w, h - 2.0], &[
            ("Export settings", false, Action::Export),
            (if ui.confirm_import { "Sure?" } else { "Import settings" }, ui.confirm_import, Action::Import),
        ]);
        return out;
    }

    let rows = settings_of(ui);
    let size = per_page(bottom - 1.0 - top);
    let pages = rows.len().div_ceil(size).max(1);
    let page = ui.page.min(pages - 1);
    for (i, setting) in rows.iter().skip(page * size).take(size).enumerate() {
        row(&mut out, [x, top + i as f32 * (ROW + 1.0), w, ROW], *setting, c, ui);
    }
    if pages > 1 {
        out.push(button([x + w - 66.0, heading, 20.0, 11.0], "<", false, Action::Page(-1)));
        out.push(text([x + w - 44.0, heading + 1.0, 24.0, 10.0], format!("{}/{pages}", page + 1)));
        out.push(button([x + w - 20.0, heading, 20.0, 11.0], ">", false, Action::Page(1)));
    }
    out
}

fn page_count(screen: [f32; 2], ui: &Ui, c: &Config) -> usize {
    let mut probe = ui.clone();
    probe.page = usize::MAX;
    layout(screen, &probe, c, false)
        .iter()
        .filter(|e| e.look == Look::Text && e.action.is_none())
        .find_map(|e| {
            let (a, b) = e.text.split_once('/')?;
            a.parse::<usize>().ok()?;
            b.parse().ok()
        })
        .unwrap_or(1)
}

/// Finishes a typed value. A value that is not a number is dropped.
pub fn commit(ui: &mut Ui, c: &mut Config) {
    if let Some((setting, typed)) = ui.editing.take() {
        if let Ok(v) = typed.parse::<f32>() {
            setting.set(c, v);
        }
    }
}

/// Finishes a typed preset name; an empty one is dropped.
pub fn finish_name(ui: &mut Ui) -> Option<(usize, String)> {
    let (slot, typed) = ui.naming.take()?;
    let name = clean_name(&typed);
    (!name.is_empty()).then_some((slot, name))
}

/// Typing into the preset name.
pub fn type_name(ui: &mut Ui, ch: char) {
    if let Some((_, typed)) = &mut ui.naming {
        if typed.chars().count() < NAME_LENGTH && (ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_')) {
            typed.push(ch);
        }
    }
}

pub fn type_char(ui: &mut Ui, ch: char) {
    if let Some((_, typed)) = &mut ui.editing {
        if typed.len() < 7 && (ch.is_ascii_digit() || (ch == '.' && !typed.contains('.')) || (ch == '-' && typed.is_empty())) {
            typed.push(ch);
        } else if ch == ',' && !typed.contains('.') {
            typed.push('.');
        }
    }
}

/// Where along a bar the pointer is, as a value.
pub fn slide(setting: Setting, c: &mut Config, rect: [f32; 4], x: f32) {
    let f = setting.field();
    let at = ((x - rect[0]) / rect[2]).clamp(0.0, 1.0);
    setting.set(c, f.min + at * (f.max - f.min));
}

pub fn act(action: Action, screen: [f32; 2], ui: &mut Ui, c: &mut Config) -> Effect {
    if !matches!(action, Action::Edit(_)) {
        commit(ui, c);
    }
    if action != Action::ResetAll {
        ui.armed = false;
    }
    if !matches!(action, Action::DeleteSlot(_)) {
        ui.confirm_delete = false;
    }
    if action != Action::Import {
        ui.confirm_import = false;
    }
    if !matches!(action, Action::RenameSlot(_)) {
        ui.naming = None;
    }
    ui.message.clear();
    match action {
        Action::Tab(t) => (ui.tab, ui.page, ui.list) = (t, 0, None),
        Action::Hand(h) => (ui.hand, ui.page) = (h, 0),
        Action::CopyHand(to_off) => {
            let (from, to) = if to_off { (0, 1) } else { (1, 0) };
            let table = if ui.hand < 2 { &mut c.hands } else { &mut c.arms };
            table[to] = mirrored(&table[from]);
            // How much and how fast carries over as it is.
            let (a, b) = (side_rows(from), side_rows(to));
            for k in 0..2 {
                c.global[b[k]] = c.global[a[k]];
            }
            ui.message = format!("Copied {} to {}", ["main", "off"][from], ["main", "off"][to]);
        }
        Action::Page(by) => {
            let pages = page_count(screen, ui, c) as i32;
            ui.page = (ui.page as i32 + by).rem_euclid(pages) as usize;
        }
        Action::Toggle(s) => s.set(c, 1.0 - s.get(c).round()),
        Action::Cycle(s, by) => {
            let n = s.field().max as i32 + 1;
            s.set(c, (s.get(c).round() as i32 + by).rem_euclid(n) as f32);
        }
        Action::Step(s, by) => s.set(c, s.get(c) + s.field().step * by as f32),
        Action::Slide(_) => {}
        Action::Edit(s) => {
            if ui.editing.as_ref().map(|e| e.0) != Some(s) {
                commit(ui, c);
                ui.editing = Some((s, String::new()));
            }
        }
        Action::OpenCategories => ui.list = Some(List::Categories),
        Action::OpenCopy => ui.list = Some(List::CopyTo),
        Action::CloseList => ui.list = None,
        Action::Pick(i) => {
            match ui.list {
                Some(List::CopyTo) => {
                    let from = c.profiles[ui.category];
                    if i < CATEGORIES.len() {
                        c.profiles[i] = from;
                    } else {
                        c.profiles = [from; CATEGORIES.len()];
                    }
                }
                _ if i < CATEGORIES.len() => (ui.category, ui.page) = (i, 0),
                _ => {}
            }
            ui.list = None;
        }
        Action::UseHeld => {
            if let Some(h) = ui.held {
                (ui.category, ui.page) = (h as usize, 0);
            }
        }
        Action::Preview(p) => return Effect::Preview(p),
        Action::ResetOne(s) => s.set(c, s.field().default),
        Action::ResetHands(which) => {
            let fresh = Config::default();
            // A mirrored pair is reset together, or it would fall out of step.
            let sides: &[usize] = if which >= 2 || c.mirroring() { &[0, 1] } else if which == 0 { &[0] } else { &[1] };
            for &side in sides {
                c.hands[side] = fresh.hands[side];
                c.arms[side] = fresh.arms[side];
                for i in side_rows(side) {
                    c.global[i] = fresh.global[i];
                }
            }
            ui.message = match (which, sides.len()) {
                (0, 1) => "Main hand reset",
                (1, 1) => "Off hand reset",
                _ => "Both hands reset",
            }
            .into();
        }
        Action::StudioItem(i) => {
            ui.studio.item = i.min(studio::ITEMS.len() - 1);
            ui.studio.clip = 0;
            (ui.studio.on, ui.studio.playing) = (true, true);
            return Effect::StudioRestart;
        }
        Action::StudioClip(i) => {
            ui.studio.clip = i.min(3);
            (ui.studio.on, ui.studio.playing) = (true, true);
            return Effect::StudioRestart;
        }
        Action::StudioHand(h) => ui.studio.hand = h.min(2),
        Action::StudioPlay => {
            if ui.studio.on {
                ui.studio.playing = !ui.studio.playing;
            } else {
                (ui.studio.on, ui.studio.playing) = (true, true);
                return Effect::StudioRestart;
            }
        }
        Action::StudioRestart => {
            (ui.studio.on, ui.studio.playing) = (true, true);
            return Effect::StudioRestart;
        }
        Action::StudioSpeed(by) => ui.studio.speed = stepped(ui.studio.speed, by, studio::SPEEDS),
        Action::StudioPower(by) => ui.studio.power = stepped(ui.studio.power, by, studio::POWERS),
        Action::StudioEdit => {
            let category = match ui.studio.item {
                0 => Some(Category::Spear),
                1 => Some(Category::Trident),
                2 => Some(Category::Shield),
                _ => None,
            };
            match category.and_then(|k| CATEGORIES.iter().position(|e| e.0 == k)) {
                Some(i) => (ui.tab, ui.category, ui.page, ui.list) = (ITEMS, i, 0, None),
                None => (ui.tab, ui.page, ui.list) = (MOVE, 0, None),
            }
        }
        Action::Export => return Effect::Export,
        Action::Import => {
            if ui.confirm_import {
                ui.confirm_import = false;
                return Effect::Import;
            }
            ui.confirm_import = true;
            ui.message = "Tap again to replace your settings".into();
        }
        Action::Preset(i) => {
            let mirror = c.mirroring();
            *c = Config::preset(i);
            if mirror {
                c.set_mirror(true);
            }
            ui.message = format!("{} preset applied", PRESETS[i]);
        }
        Action::Slot(i) => ui.slot = i.min(SLOTS - 1),
        Action::SaveSlot(i) => {
            ui.slot = i;
            return Effect::SaveSlot(i);
        }
        Action::LoadSlot(i) => {
            ui.slot = i;
            return Effect::LoadSlot(i);
        }
        Action::RenameSlot(i) => {
            ui.slot = i;
            match &ui.slots[i] {
                Some(name) => ui.naming = Some((i, name.clone())),
                None => ui.message = "Save it first".into(),
            }
        }
        Action::DuplicateSlot(i) => {
            ui.slot = i;
            if ui.slots[i].is_none() {
                ui.message = "Nothing saved here".into();
            } else if ui.slots.iter().all(Option::is_some) {
                ui.message = "All slots are used".into();
            } else {
                return Effect::DuplicateSlot(i);
            }
        }
        Action::DeleteSlot(i) => {
            ui.slot = i;
            if ui.slots[i].is_none() {
                ui.message = "Nothing saved here".into();
            } else if ui.confirm_delete {
                ui.confirm_delete = false;
                return Effect::DeleteSlot(i);
            } else {
                ui.confirm_delete = true;
            }
        }
        Action::ResetSection => {
            let fresh = Config::default();
            match ui.tab {
                HOME | MOVE | ADVANCED => global_rows(ui.tab).iter().for_each(|&i| c.global[i] = fresh.global[i]),
                // Mirrored hands are reset together, or the pair would fall out of step.
                HANDS => {
                    let side = ui.hand % 2;
                    let both = c.mirroring();
                    let table = if ui.hand < 2 { (&mut c.hands, &fresh.hands) } else { (&mut c.arms, &fresh.arms) };
                    table.0[side] = table.1[side];
                    if both {
                        table.0[1 - side] = table.1[1 - side];
                    }
                    for i in side_rows(side) {
                        c.global[i] = fresh.global[i];
                        if let Some(j) = partner(i).filter(|_| c.mirroring()) {
                            c.global[j] = fresh.global[j];
                        }
                    }
                }
                ITEMS => c.profiles[ui.category] = fresh.profiles[ui.category],
                STUDIO => (ui.studio.speed, ui.studio.power) = (1.0, 1.0),
                _ => {}
            }
        }
        Action::ResetAll => {
            if ui.armed {
                *c = Config::default();
            }
            ui.armed = !ui.armed;
        }
        Action::Revert => {
            if let Some(opened) = &ui.opened {
                *c = opened.clone();
            }
        }
        Action::Apply => return Effect::Save,
        Action::Done => return Effect::Close,
    }
    Effect::None
}

/// A value moved by whole steps and kept in range.
fn stepped(v: f32, by: i32, (lo, hi): (f32, f32)) -> f32 {
    (((v + by as f32 * studio::STEP) / studio::STEP).round() * studio::STEP).clamp(lo, hi)
}

/// What the pointer is over, in a few words.
pub fn tip(action: Action) -> &'static str {
    match action {
        Action::Tab(_) => "Open this page",
        Action::Toggle(Setting::Global(g::ENABLED)) => "Turn every Lively Hands animation on or off",
        Action::Toggle(Setting::Global(g::MIRROR)) => "Edits to one hand are reflected on the other",
        Action::Toggle(_) | Action::Cycle(..) => "Tap to change",
        Action::Slide(_) => "Drag to set the value",
        Action::Step(..) => "Nudge the value one step",
        Action::Edit(_) => "Tap, then type a number",
        Action::ResetOne(_) => "Tap the name to reset this setting",
        Action::Hand(_) => "Choose the hand or arm to edit",
        Action::CopyHand(true) => "Copy the main hand to the off hand, reflected",
        Action::CopyHand(false) => "Copy the off hand to the main hand, reflected",
        Action::ResetHands(0) => "Reset the main hand and arm",
        Action::ResetHands(1) => "Reset the off hand and arm",
        Action::ResetHands(_) => "Reset both hands and both arms",
        Action::OpenCategories => "Pick the kind of item to edit",
        Action::OpenCopy => "Copy this item's settings to others",
        Action::UseHeld => "Edit the item you are holding",
        Action::Preview(_) => "Play this on your hands",
        Action::StudioItem(_) => "Choose what to preview",
        Action::StudioClip(_) => "Play this clip on your held item",
        Action::StudioHand(_) => "Which hand plays the clip",
        Action::StudioPlay => "Play or pause the clip",
        Action::StudioRestart => "Start the clip again",
        Action::StudioSpeed(_) => "How fast the clip plays",
        Action::StudioPower(_) => "How strong the motion is",
        Action::StudioEdit => "Open this item's settings",
        Action::Preset(_) => "Apply this built-in preset",
        Action::Slot(_) => "Choose a custom preset slot",
        Action::SaveSlot(_) => "Save the settings into this slot",
        Action::LoadSlot(_) => "Load this slot's settings",
        Action::RenameSlot(_) => "Type a name for this slot",
        Action::DuplicateSlot(_) => "Copy this slot to a free one",
        Action::DeleteSlot(_) => "Delete this slot (tap twice)",
        Action::Export => "Write every setting to a file",
        Action::Import => "Read settings back from that file",
        Action::ResetSection => "Reset this page",
        Action::ResetAll => "Reset everything (tap twice)",
        Action::Revert => "Go back to how it was when opened",
        Action::Apply => "Save now",
        Action::Done => "Save and close",
        _ => "",
    }
}

/// The few drawing calls the screen needs.
pub trait Canvas {
    fn fill(&mut self, rect: [f32; 4], argb: u32);
    fn text(&mut self, text: &str, at: [f32; 2], scale: f32, argb: u32);
    fn width(&self, text: &str) -> f32;
}

const BACK: u32 = 0xF00E_0E10;
const SIDEBG: u32 = 0xFF16_1719;
const EDGE: u32 = 0xFF2E_3036;
const ACCENT: u32 = 0xFFF2_A12B;
const ACCENT_SOFT: u32 = 0xFFFF_C874;
const IDLE: u32 = 0xFF25_272C;
const OVER: u32 = 0xFF37_3A41;
const WELL: u32 = 0xFF0A_0A0C;
const WHITE: u32 = 0xFFF1_F2F4;
const SOFT: u32 = 0xFFA3_A7B0;
const DARK: u32 = 0xFF17_130A;

/// The colour with its opacity scaled.
fn faded(argb: u32, by: f32) -> u32 {
    let a = ((argb >> 24) as f32 * by.clamp(0.0, 1.0)).round() as u32;
    (a << 24) | (argb & 0x00FF_FFFF)
}

/// Draws the panel. `fade` runs from 0 to 1 after the page changes: the content slides and fades in.
pub fn paint(out: &mut dyn Canvas, panel: [f32; 4], els: &[El], mouse: [f32; 2], shift: f32, fade: f32) {
    let [px, py, pw, ph] = panel;
    out.fill([px + shift - 1.0, py - 1.0, pw + 2.0, ph + 2.0], EDGE);
    out.fill([px + shift, py, pw, ph], BACK);
    out.fill([px + shift, py, pw, 2.0], ACCENT);
    let side = sidebar(panel);
    out.fill([side[0] + shift, side[1] + 1.0, side[2], side[3] - 1.0], SIDEBG);
    out.fill([side[0] + side[2] + 1.0 + shift, side[1] + 1.0, 1.0, side[3] - 1.0], EDGE);
    let ease = 1.0 - (1.0 - fade.clamp(0.0, 1.0)).powi(3);
    let hovered = els.iter().find(|e| e.action.is_some() && inside(e.rect, mouse)).and_then(|e| e.action);
    for el in els {
        let [x, y, w, h] = el.rect;
        let in_side = matches!(el.look, Look::Tab { .. } | Look::Brand | Look::Side | Look::Status { .. });
        let (amount, slide) = if in_side { (1.0, 0.0) } else { (ease, ((1.0 - ease) * 5.0).round()) };
        let x = x + shift + slide;
        let over = el.action.is_some() && inside(el.rect, mouse);
        let mut centred = true;
        let mut colour = WHITE;
        match &el.look {
            Look::Button { on } => {
                out.fill([x, y, w, h], faded(if *on { ACCENT } else if over { OVER } else { IDLE }, amount));
                if *on {
                    colour = DARK;
                }
            }
            Look::Tab { on } => {
                if *on {
                    out.fill([x, y, w, h], 0xFF2A_2C32);
                    out.fill([x, y + 1.0, 2.0, h - 2.0], ACCENT);
                } else if over {
                    out.fill([x, y, w, h], IDLE);
                }
                colour = if *on { ACCENT_SOFT } else if over { WHITE } else { SOFT };
            }
            Look::Bar { fill } => {
                let f = fill.clamp(0.0, 1.0);
                let line = y + h / 2.0 - 2.0;
                out.fill([x, line, w, 4.0], faded(WELL, amount));
                out.fill([x, line, w * f, 4.0], faded(ACCENT, amount));
                out.fill([x + (w - 3.0) * f, y + 2.0, 3.0, h - 4.0], faded(if over { ACCENT_SOFT } else { WHITE }, amount));
            }
            Look::Value { editing } => {
                out.fill([x, y, w, h], faded(if *editing { ACCENT } else if over { OVER } else { WELL }, amount));
                if *editing {
                    colour = DARK;
                }
            }
            Look::Text => {
                centred = false;
                colour = if over { WHITE } else { SOFT };
            }
            Look::Title | Look::Brand => {
                centred = matches!(el.look, Look::Brand);
                colour = ACCENT;
            }
            Look::Side => colour = SOFT,
            Look::Status { changed } => colour = if *changed { ACCENT_SOFT } else { SOFT },
            Look::Tip => {
                centred = false;
                colour = if el.text.is_empty() { SOFT } else { ACCENT_SOFT };
            }
        }
        let shown = match el.look {
            Look::Tip if el.text.is_empty() => hovered.map_or("", tip),
            _ => el.text.as_str(),
        };
        if shown.is_empty() {
            continue;
        }
        // Long labels shrink to fit.
        let full = out.width(shown).max(1.0);
        let scale = ((w - 3.0) / full).min(1.0);
        let at = if centred { x + (w - full * scale) / 2.0 } else { x + 1.0 };
        out.text(shown, [at.floor(), (y + (h - 8.0 * scale) / 2.0).floor()], scale, faded(colour, amount));
    }
}

pub fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREENS: [[f32; 2]; 4] = [[320.0, 180.0], [427.0, 192.0], [480.0, 270.0], [640.0, 360.0]];

    fn every_view() -> Vec<Ui> {
        let mut all = Vec::new();
        let named: [Option<String>; SLOTS] = std::array::from_fn(|i| (i % 2 == 0).then(|| format!("Preset number {i} long")));
        for tab in 0..TABS.len() {
            for page in 0..8 {
                all.push(Ui { tab, page, ..Ui::default() });
            }
            for hand in 0..4 {
                all.push(Ui { tab, hand, ..Ui::default() });
            }
            all.push(Ui { tab, slots: named.clone(), slot: 2, confirm_delete: true, message: "Copied to 3".into(), ..Ui::default() });
            all.push(Ui { tab, slots: named.clone(), slot: 7, naming: Some((7, "A name being typed".into())), ..Ui::default() });
        }
        for list in [List::Categories, List::CopyTo] {
            all.push(Ui { tab: ITEMS, list: Some(list), ..Ui::default() });
        }
        for item in 0..studio::ITEMS.len() {
            for (on, playing) in [(false, true), (true, true), (true, false)] {
                all.push(Ui { tab: STUDIO, studio: Studio { item, clip: 3, on, playing, hand: item % 3, ..Studio::default() }, held: Some(Category::Trident), ..Ui::default() });
            }
        }
        all.push(Ui { tab: PRESET_TAB, confirm_import: true, message: "Exported to lively_hands-export.txt".into(), ..Ui::default() });
        all
    }

    #[test]
    fn nothing_overlaps_or_leaves_the_panel() {
        let c = Config::default();
        for screen in SCREENS {
            for ui in every_view() {
                let [px, py, pw, ph] = panel(screen, &ui, false);
                let els = layout(screen, &ui, &c, false);
                for (i, a) in els.iter().enumerate() {
                    let [x, y, w, h] = a.rect;
                    assert!(w > 0.0 && h > 0.0, "{screen:?} {} {:?}", ui.tab, a.text);
                    assert!(x >= px && y >= py && x + w <= px + pw + 0.1 && y + h <= py + ph + 0.1, "{screen:?} tab {} {:?} {:?}", ui.tab, a.text, a.rect);
                    for b in &els[i + 1..] {
                        let [bx, by, bw, bh] = b.rect;
                        let cross = x < bx + bw - 0.1 && bx < x + w - 0.1 && y < by + bh - 0.1 && by < y + h - 0.1;
                        assert!(!cross, "{screen:?} tab {}: {:?} over {:?}", ui.tab, a.text, b.text);
                    }
                }
            }
        }
    }

    #[test]
    fn every_setting_is_on_some_page() {
        let c = Config::default();
        for screen in SCREENS {
            for tab in [HOME, HANDS, ITEMS, MOVE, ADVANCED] {
                let mut ui = Ui { tab, ..Ui::default() };
                let want = settings_of(&ui);
                let pages = page_count(screen, &ui, &c);
                let mut seen = Vec::new();
                for page in 0..pages {
                    ui.page = page;
                    for e in layout(screen, &ui, &c, false) {
                        match e.action {
                            // The mirror switch is a button of its own, not a row.
                            Some(Action::Toggle(Setting::Global(g::MIRROR))) => {}
                            Some(Action::Toggle(s) | Action::Slide(s) | Action::Cycle(s, 1)) if !seen.contains(&s) => seen.push(s),
                            _ => {}
                        }
                    }
                }
                assert_eq!(seen, want, "{screen:?} tab {tab}");
            }
        }
    }

    #[test]
    fn typing_a_number_sets_it_within_limits() {
        let mut c = Config::default();
        let mut ui = Ui::default();
        let s = Setting::Hand(0, 3);
        act(Action::Edit(s), SCREENS[0], &mut ui, &mut c);
        "-500".chars().for_each(|ch| type_char(&mut ui, ch));
        commit(&mut ui, &mut c);
        assert_eq!(s.get(&c), -180.0);
    }

    #[test]
    fn mirror_both_hands_edits_the_other_side_reflected() {
        // Values snap to the slider's step, so compare to within a rounding error.
        let near = |a: [f32; 7], b: [f32; 7]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
        let mut c = Config::default();
        let mut ui = Ui { tab: HANDS, ..Ui::default() };
        // Off: the hands are independent.
        Setting::Hand(0, 0).set(&mut c, 0.2);
        assert_eq!(c.hands[1][0], 0.0);
        // On: the off hand follows, mirrored where it must be.
        act(Action::Toggle(Setting::Global(g::MIRROR)), SCREENS[0], &mut ui, &mut c);
        assert!(c.mirroring());
        assert!((c.hands[1][0] + 0.2).abs() < 1e-4);
        Setting::Hand(0, 1).set(&mut c, 0.1);
        Setting::Hand(0, 3).set(&mut c, 20.0);
        Setting::Hand(0, 4).set(&mut c, 30.0);
        Setting::Hand(0, 5).set(&mut c, -10.0);
        Setting::Hand(0, 6).set(&mut c, 1.3);
        assert!(near(c.hands[1], [-0.2, 0.1, 0.0, 20.0, -30.0, 10.0, 1.3]), "{:?}", c.hands[1]);
        // The arms follow too.
        Setting::Hand(2, 2).set(&mut c, 0.15);
        Setting::Hand(2, 4).set(&mut c, 12.0);
        assert!((c.arms[1][2] - 0.15).abs() < 1e-4 && c.arms[1][4] == -12.0);
        // And an edit on the off side goes back to the main one.
        Setting::Hand(1, 0).set(&mut c, 0.3);
        assert!((c.hands[0][0] + 0.3).abs() < 1e-4);
        // Reset takes both back together.
        ui.hand = 0;
        act(Action::ResetSection, SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.hands[0], c.hands[1]), (Config::default().hands[0], Config::default().hands[1]));
        // Presets keep the switch.
        act(Action::Preset(1), SCREENS[0], &mut ui, &mut c);
        assert!(c.mirroring());
        // Off again: the earlier off hand returns.
        act(Action::Toggle(Setting::Global(g::MIRROR)), SCREENS[0], &mut ui, &mut c);
        assert!(!c.mirroring());
        Setting::Hand(0, 0).set(&mut c, 0.4);
        assert_ne!(c.hands[1][0], -0.4);
    }

    #[test]
    fn the_copy_buttons_reflect_and_only_touch_the_chosen_pair() {
        let mut c = Config::default();
        let mut ui = Ui { tab: HANDS, ..Ui::default() };
        c.hands[0] = [0.2, 0.1, 0.0, 5.0, 40.0, -15.0, 1.1];
        c.arms[0][0] = 0.1;
        act(Action::CopyHand(true), SCREENS[0], &mut ui, &mut c);
        assert_eq!(c.hands[1], [-0.2, 0.1, 0.0, 5.0, -40.0, 15.0, 1.1]);
        assert_eq!(c.arms[1][0], 0.0, "arms are copied from their own tab");
        ui.hand = 3;
        c.arms[1][4] = 25.0;
        act(Action::CopyHand(false), SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.arms[0][4], c.hands[0][4]), (-25.0, 40.0));
    }

    #[test]
    fn copy_reset_and_revert() {
        let mut c = Config::default();
        let mut ui = Ui { tab: ITEMS, opened: Some(Config::default()), ..Ui::default() };
        c.profiles[0][0] = 0.3;
        act(Action::OpenCopy, SCREENS[0], &mut ui, &mut c);
        act(Action::Pick(1), SCREENS[0], &mut ui, &mut c);
        assert_eq!(c.profiles[1][0], 0.3);
        act(Action::ResetSection, SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.profiles[0][0], c.profiles[1][0]), (0.0, 0.3));
        act(Action::ResetAll, SCREENS[0], &mut ui, &mut c);
        assert_eq!(c.profiles[1][0], 0.3, "one tap only asks");
        act(Action::ResetAll, SCREENS[0], &mut ui, &mut c);
        assert_eq!(c, Config::default());
        c.global[g::SPEED] = 2.0;
        act(Action::Revert, SCREENS[0], &mut ui, &mut c);
        assert_eq!(c, Config::default());
    }

    #[test]
    fn every_setting_has_a_place_in_the_menu() {
        let mut found = [false; 32];
        for tab in 0..TABS.len() {
            for hand in 0..4 {
                let ui = Ui { tab, hand, ..Ui::default() };
                for s in settings_of(&ui) {
                    if let Setting::Global(i) = s {
                        found[i] = true;
                    }
                }
            }
        }
        // The mirror switch is a button on the Home and Hands pages.
        found[g::MIRROR] = true;
        let missing: Vec<_> = (0..GLOBAL.len()).filter(|&i| !found[i]).map(|i| GLOBAL[i].key).collect();
        assert!(missing.is_empty(), "not on any page: {missing:?}");
        assert_eq!(GLOBAL.len(), found.len());
    }

    #[test]
    fn each_hand_has_its_own_amount_and_tempo_and_mirror_shares_them() {
        let mut c = Config::default();
        Setting::Global(g::OFF_AMOUNT).set(&mut c, 0.5);
        assert_eq!((c.global[g::MAIN_AMOUNT], c.global[g::OFF_AMOUNT]), (1.0, 0.5));
        c.set_mirror(true);
        Setting::Global(g::MAIN_SPEED).set(&mut c, 1.25);
        assert_eq!(c.global[g::OFF_SPEED], 1.25);
        Setting::Global(g::OFF_AMOUNT).set(&mut c, 1.5);
        assert_eq!(c.global[g::MAIN_AMOUNT], 1.5);
        // The hands page shows the amount and tempo of the side being edited.
        let main = settings_of(&Ui { tab: HANDS, hand: 0, ..Ui::default() });
        let off_arm = settings_of(&Ui { tab: HANDS, hand: 3, ..Ui::default() });
        assert!(main.contains(&Setting::Global(g::MAIN_AMOUNT)) && !main.contains(&Setting::Global(g::OFF_AMOUNT)));
        assert!(off_arm.contains(&Setting::Global(g::OFF_SPEED)));
        // Copying a hand over carries its amount and tempo.
        let mut c = Config::default();
        c.global[g::MAIN_AMOUNT] = 0.4;
        let mut ui = Ui { tab: HANDS, ..Ui::default() };
        act(Action::CopyHand(true), SCREENS[0], &mut ui, &mut c);
        assert_eq!(c.global[g::OFF_AMOUNT], 0.4);
    }

    #[test]
    fn the_home_page_names_the_preset() {
        let ui = Ui::default();
        let mut c = Config::default();
        assert_eq!(current_preset(&c, &ui), "Default");
        c = Config::preset(2);
        assert_eq!(current_preset(&c, &ui), "Cinematic");
        c.global[g::SPEED] = 1.9;
        assert_eq!(current_preset(&c, &ui), "Custom");
        let ui = Ui { preset: Some("Mine".into()), ..Ui::default() };
        assert_eq!(current_preset(&c, &ui), "Mine (changed)");
        // Mirroring does not hide which preset it is.
        let mut c = Config::preset(1);
        c.set_mirror(true);
        assert_eq!(current_preset(&c, &Ui::default()), "Smooth");
    }

    #[test]
    fn preset_slots_save_name_copy_and_delete() {
        let mut c = Config::default();
        let mut ui = Ui { tab: PRESET_TAB, ..Ui::default() };
        assert_eq!(act(Action::SaveSlot(2), SCREENS[0], &mut ui, &mut c), Effect::SaveSlot(2));
        assert_eq!(ui.slot, 2);
        // An empty slot cannot be named, copied or deleted.
        for a in [Action::RenameSlot(4), Action::DuplicateSlot(4), Action::DeleteSlot(4)] {
            assert_eq!(act(a, SCREENS[0], &mut ui, &mut c), Effect::None);
            assert!(!ui.message.is_empty() && ui.naming.is_none() && !ui.confirm_delete, "{a:?}");
        }
        ui.slots[2] = Some("Mine".into());
        // Naming: type, finish.
        act(Action::RenameSlot(2), SCREENS[0], &mut ui, &mut c);
        assert_eq!(ui.naming, Some((2, "Mine".into())));
        "!x y".chars().for_each(|ch| type_name(&mut ui, ch));
        assert_eq!(ui.naming.as_ref().unwrap().1, "Minex y");
        assert_eq!(finish_name(&mut ui), Some((2, "Minex y".into())));
        assert!(ui.naming.is_none());
        // Any other tap abandons a name being typed; an empty name is dropped.
        act(Action::RenameSlot(2), SCREENS[0], &mut ui, &mut c);
        act(Action::Tab(0), SCREENS[0], &mut ui, &mut c);
        assert!(ui.naming.is_none());
        ui.naming = Some((2, "  ".into()));
        assert_eq!(finish_name(&mut ui), None);
        // Delete asks twice, and any other tap withdraws the question.
        assert_eq!(act(Action::DeleteSlot(2), SCREENS[0], &mut ui, &mut c), Effect::None);
        assert!(ui.confirm_delete);
        act(Action::Slot(3), SCREENS[0], &mut ui, &mut c);
        assert!(!ui.confirm_delete);
        act(Action::DeleteSlot(2), SCREENS[0], &mut ui, &mut c);
        assert_eq!(act(Action::DeleteSlot(2), SCREENS[0], &mut ui, &mut c), Effect::DeleteSlot(2));
        // Copy needs a free slot.
        assert_eq!(act(Action::DuplicateSlot(2), SCREENS[0], &mut ui, &mut c), Effect::DuplicateSlot(2));
        ui.slots = std::array::from_fn(|i| Some(format!("p{i}")));
        assert_eq!(act(Action::DuplicateSlot(2), SCREENS[0], &mut ui, &mut c), Effect::None);
        assert_eq!(ui.message, "All slots are used");
    }

    #[test]
    fn each_page_resets_only_its_own_settings() {
        let mut c = Config::default();
        c.global[g::SPEED] = 1.8;
        c.global[g::IDLE] = 0.2;
        c.global[g::ARM_X] = 1.2;
        let mut ui = Ui { tab: MOVE, ..Ui::default() };
        act(Action::ResetSection, SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.global[g::SPEED], c.global[g::IDLE], c.global[g::ARM_X]), (1.0, 1.0, 1.2));
        ui.tab = ADVANCED;
        act(Action::ResetSection, SCREENS[0], &mut ui, &mut c);
        assert_eq!(c.global[g::ARM_X], Config::default().global[g::ARM_X]);
        // The hands page also takes back its amount and tempo.
        c.global[g::OFF_AMOUNT] = 0.3;
        c.hands[1][0] = 0.2;
        ui = Ui { tab: HANDS, hand: 1, ..Ui::default() };
        act(Action::ResetSection, SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.global[g::OFF_AMOUNT], c.hands[1][0]), (1.0, 0.0));
    }

    #[test]
    fn every_preview_button_is_offered_somewhere_and_each_page_has_few() {
        let mut all = Vec::new();
        for tab in 0..TABS.len() {
            let list = previews(tab);
            assert!(list.len() <= 7);
            all.extend_from_slice(list);
        }
        for p in [Preview::Swing, Preview::Switch, Preview::Walk, Preview::Sprint, Preview::Jump, Preview::Eat, Preview::Block] {
            assert!(all.contains(&p), "{p:?}");
        }
    }

    #[test]
    fn the_sidebar_lists_every_page_and_each_tab_opens_its_page() {
        let c = Config::default();
        for screen in SCREENS {
            let els = layout(screen, &Ui::default(), &c, false);
            for (i, name) in TABS.iter().enumerate() {
                let tab = els.iter().find(|e| e.action == Some(Action::Tab(i)) && matches!(e.look, Look::Tab { .. })).expect(name);
                assert_eq!(&tab.text, name);
                // The sidebar sits left of the content.
                assert!(tab.rect[0] + tab.rect[2] <= panel(screen, &Ui::default(), false)[0] + SIDE + 4.0);
            }
        }
        assert_eq!(TABS.len(), TITLES.len());
    }

    #[test]
    fn every_item_category_is_in_exactly_one_group() {
        for (i, cat) in CATEGORIES.iter().enumerate() {
            let n = GROUPS.iter().filter(|g| g.1.contains(&cat.0)).count();
            assert_eq!(n, 1, "{} (#{i}) is in {n} groups", cat.2);
        }
    }

    #[test]
    fn reset_both_hands_and_reset_one_setting() {
        let mut c = Config::default();
        let mut ui = Ui { tab: HANDS, ..Ui::default() };
        c.hands[0][0] = 0.2;
        c.hands[1][1] = 0.1;
        c.arms[1][2] = 0.1;
        c.global[g::MAIN_AMOUNT] = 0.5;
        c.global[g::OFF_SPEED] = 1.4;
        c.global[g::SPEED] = 1.7;
        act(Action::ResetHands(1), SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.hands[1][1], c.arms[1][2], c.global[g::OFF_SPEED]), (0.0, 0.0, 1.0));
        assert_eq!((c.hands[0][0], c.global[g::MAIN_AMOUNT]), (0.2, 0.5), "the main hand is left alone");
        act(Action::ResetHands(2), SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.hands[0][0], c.global[g::MAIN_AMOUNT]), (0.0, 1.0));
        assert_eq!(c.global[g::SPEED], 1.7, "only the hands are reset");
        act(Action::ResetOne(Setting::Global(g::SPEED)), SCREENS[0], &mut ui, &mut c);
        assert_eq!(c.global[g::SPEED], 1.0);
        // Mirrored hands are reset as a pair.
        c.set_mirror(true);
        Setting::Hand(0, 0).set(&mut c, 0.3);
        act(Action::ResetHands(0), SCREENS[0], &mut ui, &mut c);
        assert_eq!((c.hands[0][0], c.hands[1][0]), (0.0, 0.0));
    }

    #[test]
    fn the_studio_picks_plays_pauses_and_stays_in_range() {
        let mut c = Config::default();
        let mut ui = Ui { tab: STUDIO, ..Ui::default() };
        assert!(!ui.studio.on, "nothing plays until a clip is picked");
        assert_eq!(act(Action::StudioClip(2), SCREENS[0], &mut ui, &mut c), Effect::StudioRestart);
        assert!(ui.studio.on && ui.studio.playing && ui.studio.clip == 2);
        assert_eq!(act(Action::StudioPlay, SCREENS[0], &mut ui, &mut c), Effect::None);
        assert!(!ui.studio.playing, "play pauses a running clip");
        assert_eq!(act(Action::StudioPlay, SCREENS[0], &mut ui, &mut c), Effect::None);
        assert!(ui.studio.playing);
        assert_eq!(act(Action::StudioRestart, SCREENS[0], &mut ui, &mut c), Effect::StudioRestart);
        // A new item starts at its first clip.
        act(Action::StudioItem(1), SCREENS[0], &mut ui, &mut c);
        assert_eq!((ui.studio.item, ui.studio.clip), (1, 0));
        for _ in 0..20 {
            act(Action::StudioSpeed(1), SCREENS[0], &mut ui, &mut c);
            act(Action::StudioPower(-1), SCREENS[0], &mut ui, &mut c);
        }
        assert_eq!((ui.studio.speed, ui.studio.power), (studio::SPEEDS.1, studio::POWERS.0));
        act(Action::ResetSection, SCREENS[0], &mut ui, &mut c);
        assert_eq!((ui.studio.speed, ui.studio.power), (1.0, 1.0));
        // Edit item opens the page of what is being previewed.
        for (item, cat) in [(0, Category::Spear), (1, Category::Trident), (2, Category::Shield)] {
            ui.tab = STUDIO;
            ui.studio.item = item;
            act(Action::StudioEdit, SCREENS[0], &mut ui, &mut c);
            assert_eq!((ui.tab, CATEGORIES[ui.category].0), (ITEMS, cat));
        }
        ui.tab = STUDIO;
        ui.studio.item = 3;
        act(Action::StudioEdit, SCREENS[0], &mut ui, &mut c);
        assert_eq!(ui.tab, MOVE);
    }

    #[test]
    fn import_needs_a_second_tap_and_export_goes_straight_out() {
        let mut c = Config::default();
        let mut ui = Ui { tab: PRESET_TAB, ..Ui::default() };
        assert_eq!(act(Action::Export, SCREENS[0], &mut ui, &mut c), Effect::Export);
        assert_eq!(act(Action::Import, SCREENS[0], &mut ui, &mut c), Effect::None);
        assert!(ui.confirm_import);
        assert_eq!(act(Action::Import, SCREENS[0], &mut ui, &mut c), Effect::Import);
        assert!(!ui.confirm_import);
        // Any other tap cancels it.
        act(Action::Import, SCREENS[0], &mut ui, &mut c);
        act(Action::Tab(0), SCREENS[0], &mut ui, &mut c);
        assert!(!ui.confirm_import);
    }

    #[test]
    fn every_button_explains_itself_and_every_row_can_be_reset_from_its_name() {
        let c = Config::default();
        for ui in every_view() {
            for e in layout(SCREENS[2], &ui, &c, false) {
                let Some(action) = e.action else { continue };
                if matches!(action, Action::Pick(_) | Action::Slot(_) | Action::Page(_) | Action::CloseList) {
                    continue;
                }
                assert!(!tip(action).is_empty(), "{action:?} ({:?}) has no tip", e.text);
            }
        }
        for tab in [HANDS, ITEMS, MOVE, ADVANCED] {
            let rows = layout(SCREENS[2], &Ui { tab, ..Ui::default() }, &c, false);
            assert!(rows.iter().any(|e| matches!(e.action, Some(Action::ResetOne(_)))), "tab {tab}");
        }
    }

    #[test]
    fn fading_only_changes_opacity() {
        assert_eq!(faded(0xFF11_2233, 0.0), 0x0011_2233);
        assert_eq!(faded(0xFF11_2233, 1.0), 0xFF11_2233);
        assert_eq!(faded(0x8011_2233, 0.5) >> 24, 0x40);
    }
}
