//! The settings screen as data: what is on it, where, and what a tap does.
use crate::config::{g, Category, Config, Field, Kind, CATEGORIES, GLOBAL, PLACE, PRESETS, PROFILE};

pub const TABS: [&str; 5] = ["General", "Hands", "Items", "Motion", "Presets"];
const GENERAL: usize = 0;
const HANDS: usize = 1;
const ITEMS: usize = 2;
const MOTION: usize = 3;
const PRESET_TAB: usize = 4;

const GENERAL_ROWS: [usize; 12] = [g::ENABLED, g::ARMS, g::PACKS, g::HAND_SCALE, g::ARM_X, g::ARM_Y, g::ARM_Z,
    g::SPEED, g::INTENSITY, g::SMOOTH, g::TRANSITION, g::ACTIONS];
const MOTION_ROWS: [usize; 12] = [g::COMBO, g::SWING_SPEED, g::SWING_ANGLE, g::SWITCH, g::IDLE, g::WALK, g::SPRINT,
    g::LOOK, g::JUMP, g::SNEAK, g::SWIM, g::CLIMB];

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
            Setting::Global(i) => c.global[i] = v,
            Setting::Hand(h, i) if h < 2 => c.hands[h][i] = v,
            Setting::Hand(h, i) => c.arms[h - 2][i] = v,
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
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Tab(usize),
    Hand(usize),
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
    SaveSlot(usize),
    LoadSlot(usize),
    ResetSection,
    ResetAll,
    Revert,
    Apply,
    Done,
}

/// What the caller has to do after a tap, beyond changing the settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    None,
    Save,
    Close,
    SaveSlot(usize),
    LoadSlot(usize),
    Preview(Preview),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Categories,
    CopyTo,
}

#[derive(Clone, Debug, Default)]
pub struct Ui {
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
}

#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    Button { on: bool },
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

/// The panel's rectangle: a column beside the hand being edited.
pub fn panel(screen: [f32; 2], ui: &Ui, left_handed: bool) -> [f32; 4] {
    let w = (screen[0] * 0.48).clamp(170.0, 240.0).min(screen[0] - 8.0);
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
    let label = (w * 0.38).floor();
    out.push(text([x, y, label, h], f.label));
    let cx = x + label + 2.0;
    let cw = w - label - 2.0;
    match f.kind {
        Kind::Toggle => out.push(button([cx, y, cw, h], show(v, &f), v > 0.5, Action::Toggle(setting))),
        Kind::Choice(_) => {
            out.push(button([cx, y, 14.0, h], "<", false, Action::Cycle(setting, -1)));
            out.push(button([cx + 16.0, y, cw - 32.0, h], show(v, &f), true, Action::Cycle(setting, 1)));
            out.push(button([cx + cw - 14.0, y, 14.0, h], ">", false, Action::Cycle(setting, 1)));
        }
        Kind::Slider => {
            let value = 32.0;
            let bar = cw - 14.0 * 2.0 - value - 6.0;
            out.push(button([cx, y, 14.0, h], "-", false, Action::Step(setting, -1)));
            out.push(El {
                rect: [cx + 16.0, y, bar, h],
                text: String::new(),
                look: Look::Bar { fill: (v - f.min) / (f.max - f.min) },
                action: Some(Action::Slide(setting)),
            });
            out.push(button([cx + 18.0 + bar, y, 14.0, h], "+", false, Action::Step(setting, 1)));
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

fn settings_of(ui: &Ui) -> Vec<Setting> {
    match ui.tab {
        GENERAL => GENERAL_ROWS.iter().map(|&i| Setting::Global(i)).collect(),
        HANDS => (0..PLACE.len()).map(|i| Setting::Hand(ui.hand, i)).collect(),
        ITEMS => (0..PROFILE.len()).map(|i| Setting::Profile(ui.category, i)).collect(),
        MOTION => MOTION_ROWS.iter().map(|&i| Setting::Global(i)).collect(),
        _ => Vec::new(),
    }
}

/// How many setting rows fit on one page.
fn per_page(area: f32) -> usize {
    ((area / (ROW + 1.0)).floor() as usize).max(1)
}

pub fn layout(screen: [f32; 2], ui: &Ui, c: &Config, left_handed: bool) -> Vec<El> {
    let [px, py, pw, ph] = panel(screen, ui, left_handed);
    let x = px + 4.0;
    let w = pw - 8.0;
    let mut out = Vec::new();
    let tabs: Vec<_> = TABS.iter().enumerate().map(|(i, t)| (*t, ui.tab == i, Action::Tab(i))).collect();
    strip(&mut out, [x, py + 3.0, w, 14.0], &tabs);

    let mut top = py + 20.0;
    let foot = py + ph - 17.0;
    let pager = foot - 16.0;
    strip(&mut out, [x, foot, w, 14.0], &[
        ("Reset", false, Action::ResetSection),
        (if ui.armed { "Sure?" } else { "Reset all" }, ui.armed, Action::ResetAll),
        ("Revert", false, Action::Revert),
        ("Apply", false, Action::Apply),
        ("Done", false, Action::Done),
    ]);

    if let Some(list) = ui.list {
        let title = if list == List::CopyTo { "Copy these settings to:" } else { "Choose a category:" };
        out.push(text([x, top, w - 40.0, 14.0], title));
        out.push(button([x + w - 38.0, top, 38.0, 14.0], "Back", false, Action::CloseList));
        top += 17.0;
        let count = CATEGORIES.len() + usize::from(list == List::CopyTo);
        let lines = count.div_ceil(2);
        let h = ((foot - 3.0 - top) / lines as f32).min(ROW + 1.0);
        for i in 0..count {
            let label = CATEGORIES.get(i).map_or("All of them", |c| c.2);
            let rect = [x + (i % 2) as f32 * (w / 2.0 + 1.0), top + (i / 2) as f32 * h, w / 2.0 - 1.0, h - 1.0];
            out.push(button(rect, label, i == ui.category, Action::Pick(i)));
        }
        return out;
    }

    match ui.tab {
        HANDS => {
            strip(&mut out, [x, top, w, 14.0], &[
                ("Main", ui.hand == 0, Action::Hand(0)),
                ("Off", ui.hand == 1, Action::Hand(1)),
                ("Main arm", ui.hand == 2, Action::Hand(2)),
                ("Off arm", ui.hand == 3, Action::Hand(3)),
            ]);
            top += 16.0;
            let moves = if ui.hand < 2 { "Moves hand and item together" } else { "Moves the arm only" };
            out.push(text([x, top, w, 10.0], moves));
            top += 12.0;
        }
        ITEMS => {
            let held = ui.held.map_or("Held: -".to_owned(), |h| format!("Held: {}", CATEGORIES[h as usize].2));
            out.push(button([x, top, w * 0.5 - 1.0, 14.0], format!("{} v", CATEGORIES[ui.category].2), true, Action::OpenCategories));
            out.push(button([x + w * 0.5 + 1.0, top, w * 0.5 - 1.0, 14.0], held, false, Action::UseHeld));
            top += 15.0;
            out.push(text([x, top, w, 10.0], "Position and scale move the item only"));
            top += 11.0;
            out.push(button([x, top, w, 13.0], "Copy to another category...", false, Action::OpenCopy));
            top += 16.0;
        }
        _ => {}
    }

    // Preview buttons sit above the pager where they help.
    let mut bottom = pager - 2.0;
    if ui.tab != PRESET_TAB {
        bottom -= 16.0;
        strip(&mut out, [x, bottom + 1.0, w, 13.0], &[
            ("Swing", false, Action::Preview(Preview::Swing)),
            ("Switch", false, Action::Preview(Preview::Switch)),
            ("Walk", false, Action::Preview(Preview::Walk)),
            ("Sprint", false, Action::Preview(Preview::Sprint)),
        ]);
    }

    if ui.tab == PRESET_TAB {
        let h = ((foot - 4.0 - top) / 8.0).min(ROW);
        for (i, pair) in PRESETS.chunks(2).enumerate() {
            let y = top + i as f32 * h;
            let items: Vec<_> = pair.iter().enumerate().map(|(j, n)| (*n, false, Action::Preset(i * 2 + j))).collect();
            strip(&mut out, [x, y, w, h - 2.0], &items);
        }
        top += h * 3.0 + 3.0;
        for slot in 0..3 {
            let y = top + slot as f32 * h;
            out.push(text([x, y, w * 0.34, h - 2.0], format!("My setup {}", slot + 1)));
            strip(&mut out, [x + w * 0.36, y, w * 0.64, h - 2.0], &[
                ("Save", false, Action::SaveSlot(slot)),
                ("Load", false, Action::LoadSlot(slot)),
            ]);
        }
        out.push(text([x, top + 3.0 * h, w, h - 2.0], ui.message.clone()));
        return out;
    }

    let rows = settings_of(ui);
    let size = per_page(bottom - top);
    let pages = rows.len().div_ceil(size).max(1);
    let page = ui.page.min(pages - 1);
    for (i, setting) in rows.iter().skip(page * size).take(size).enumerate() {
        row(&mut out, [x, top + i as f32 * (ROW + 1.0), w, ROW], *setting, c, ui);
    }
    if pages > 1 {
        out.push(button([x, pager, 40.0, 14.0], "< Prev", false, Action::Page(-1)));
        out.push(text([x + 44.0, pager, w - 88.0, 14.0], format!("Page {} of {pages}", page + 1)));
        out.push(button([x + w - 40.0, pager, 40.0, 14.0], "Next >", false, Action::Page(1)));
    }
    out
}

fn page_count(screen: [f32; 2], ui: &Ui, c: &Config) -> usize {
    let mut probe = ui.clone();
    probe.page = usize::MAX;
    layout(screen, &probe, c, false)
        .iter()
        .find_map(|e| e.text.strip_prefix("Page ").and_then(|t| t.rsplit(' ').next()?.parse().ok()))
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
    ui.message.clear();
    match action {
        Action::Tab(t) => (ui.tab, ui.page, ui.list) = (t, 0, None),
        Action::Hand(h) => (ui.hand, ui.page) = (h, 0),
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
                        c.profiles = [from; 13];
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
        Action::Preset(i) => {
            *c = Config::preset(i);
            ui.message = format!("{} preset applied", PRESETS[i]);
        }
        Action::SaveSlot(i) => return Effect::SaveSlot(i),
        Action::LoadSlot(i) => return Effect::LoadSlot(i),
        Action::ResetSection => {
            let fresh = Config::default();
            match ui.tab {
                GENERAL => GENERAL_ROWS.iter().for_each(|&i| c.global[i] = fresh.global[i]),
                HANDS if ui.hand < 2 => c.hands[ui.hand] = fresh.hands[ui.hand],
                HANDS => c.arms[ui.hand - 2] = fresh.arms[ui.hand - 2],
                ITEMS => c.profiles[ui.category] = fresh.profiles[ui.category],
                MOTION => MOTION_ROWS.iter().for_each(|&i| c.global[i] = fresh.global[i]),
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

/// The few drawing calls the screen needs.
pub trait Canvas {
    fn fill(&mut self, rect: [f32; 4], argb: u32);
    fn text(&mut self, text: &str, at: [f32; 2], scale: f32, argb: u32);
    fn width(&self, text: &str) -> f32;
}

const BACK: u32 = 0xE612_1419;
const EDGE: u32 = 0xFF34_3A46;
const ACCENT: u32 = 0xFF3D_83D6;
const IDLE: u32 = 0xFF2A_2F39;
const OVER: u32 = 0xFF3C_4351;
const WELL: u32 = 0xFF0C_0D10;
const WHITE: u32 = 0xFFF2_F4F8;
const SOFT: u32 = 0xFFB4_BBC8;

/// Draws the panel. `shift` slides it sideways while it opens.
pub fn paint(out: &mut dyn Canvas, panel: [f32; 4], els: &[El], mouse: [f32; 2], shift: f32) {
    let [px, py, pw, ph] = panel;
    out.fill([px + shift - 1.0, py - 1.0, pw + 2.0, ph + 2.0], EDGE);
    out.fill([px + shift, py, pw, ph], BACK);
    out.fill([px + shift, py, pw, 2.0], ACCENT);
    for el in els {
        let [x, y, w, h] = el.rect;
        let x = x + shift;
        let over = el.action.is_some() && inside(el.rect, mouse);
        let mut centred = true;
        let mut colour = WHITE;
        match el.look {
            Look::Button { on } => out.fill([x, y, w, h], if on { ACCENT } else if over { OVER } else { IDLE }),
            Look::Bar { fill } => {
                let f = fill.clamp(0.0, 1.0);
                let line = y + h / 2.0 - 2.0;
                out.fill([x, line, w, 4.0], WELL);
                out.fill([x, line, w * f, 4.0], ACCENT);
                out.fill([x + (w - 3.0) * f, y + 2.0, 3.0, h - 4.0], if over { WHITE } else { SOFT });
            }
            Look::Value { editing } => {
                out.fill([x, y, w, h], if editing { ACCENT } else if over { OVER } else { WELL });
            }
            Look::Text => {
                centred = false;
                colour = SOFT;
            }
        }
        if el.text.is_empty() {
            continue;
        }
        // Long labels shrink to fit.
        let full = out.width(&el.text).max(1.0);
        let scale = ((w - 3.0) / full).min(1.0);
        let at = if centred { x + (w - full * scale) / 2.0 } else { x + 1.0 };
        out.text(&el.text, [at.floor(), (y + (h - 8.0 * scale) / 2.0).floor()], scale, colour);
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
        for tab in 0..5 {
            for page in 0..8 {
                all.push(Ui { tab, page, ..Ui::default() });
            }
        }
        for list in [List::Categories, List::CopyTo] {
            all.push(Ui { tab: ITEMS, list: Some(list), ..Ui::default() });
        }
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
            for tab in [GENERAL, HANDS, ITEMS, MOTION] {
                let mut ui = Ui { tab, ..Ui::default() };
                let want = settings_of(&ui);
                let pages = page_count(screen, &ui, &c);
                let mut seen = Vec::new();
                for page in 0..pages {
                    ui.page = page;
                    for e in layout(screen, &ui, &c, false) {
                        match e.action {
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
}
