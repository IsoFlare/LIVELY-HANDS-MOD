//! The settings screen in the game, and the settings file.
use crate::{config::Config, presets, ui, App};
use mod_api::client::widgets::ScreenWidget;
use mod_api::{ClientHost, DrawContext};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

fn file(host: &dyn ClientHost, slot: Option<usize>) -> PathBuf {
    let name = match slot {
        Some(i) => format!("lively_hands-setup{}.txt", i + 1),
        None => "lively_hands.txt".to_owned(),
    };
    host.config_dir().join(name)
}

/// Writes through a temporary file, so a crash cannot leave half a file.
fn write(path: PathBuf, config: &Config) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let part = path.with_extension("tmp");
    std::fs::write(&part, config.save())?;
    std::fs::rename(part, path)
}

/// Looks at the preset files again.
fn refresh(host: &dyn ClientHost, app: &mut App) {
    app.ui.slots = presets::list(&host.config_dir());
}

pub fn load_once(host: &dyn ClientHost, app: &mut App) {
    if app.loaded {
        return;
    }
    app.loaded = true;
    if let Ok(text) = std::fs::read_to_string(file(host, None)) {
        app.config = Config::load(&text);
    }
    app.saved = app.config.clone();
}

/// Saves if anything changed.
fn save(host: &dyn ClientHost, app: &mut App) {
    if app.config == app.saved {
        app.ui.message = "Saved".into();
        return;
    }
    match write(file(host, None), &app.config) {
        Ok(()) => {
            app.saved = app.config.clone();
            app.ui.message = "Saved".into();
        }
        Err(_) => app.ui.message = "Could not save".into(),
    }
}

/// The screen went away by any route: keep what was set.
pub fn closed(host: &dyn ClientHost, app: &mut App) {
    ui::commit(&mut app.ui, &mut app.config);
    save(host, app);
    app.ui.opened = None;
    app.ui.list = None;
    app.ui.armed = false;
    app.ui.confirm_import = false;
    app.ui.studio.on = false;
    app.ui.message.clear();
    app.preview = None;
}

struct Screen<'a>(&'a mut dyn DrawContext);

impl ui::Canvas for Screen<'_> {
    fn fill(&mut self, rect: [f32; 4], argb: u32) {
        self.0.fill(rect, argb);
    }
    fn text(&mut self, text: &str, at: [f32; 2], scale: f32, argb: u32) {
        if scale >= 1.0 {
            self.0.text(text, at, argb, false);
        } else {
            self.0.text_scaled(text, at, scale, argb, false);
        }
    }
    fn width(&self, text: &str) -> f32 {
        self.0.text_width(text)
    }
}

/// One widget over the whole screen: the panel and every control in it.
pub struct Panel {
    app: Arc<Mutex<App>>,
    screen: [f32; 2],
    left_handed: bool,
    /// The slider being dragged and its bar.
    dragging: Option<(ui::Setting, [f32; 4])>,
    typing: bool,
    /// Close once the lock is free.
    closing: bool,
}

impl Panel {
    pub fn open(app: &Arc<Mutex<App>>, host: &dyn ClientHost, screen: [f32; 2]) -> Panel {
        if let Ok(mut app) = app.lock() {
            load_once(host, &mut app);
            refresh(host, &mut app);
            // A resize builds the widget again: keep what Revert goes back to.
            if app.ui.opened.is_none() {
                app.ui.opened = Some(app.config.clone());
                app.opened_at = app.now();
            }
            app.screen_was_open = true;
        }
        Panel {
            app: Arc::clone(app),
            screen,
            left_handed: host.gui_options().main_hand_left,
            dragging: None,
            typing: false,
            closing: false,
        }
    }

    fn run(&mut self, host: &mut dyn ClientHost, app: &mut App, action: ui::Action) {
        let tab = app.ui.tab;
        let effect = ui::act(action, self.screen, &mut app.ui, &mut app.config);
        if app.ui.tab != tab {
            app.ui.tab_at = app.now();
        }
        self.run_effect(host, app, effect);
    }

    fn run_effect(&mut self, host: &mut dyn ClientHost, app: &mut App, effect: ui::Effect) {
        match effect {
            ui::Effect::None => {}
            ui::Effect::Save => save(host, app),
            ui::Effect::Close => {
                closed(host, app);
                app.screen_was_open = false;
                self.closing = true;
            }
            ui::Effect::SaveSlot(i) => {
                let name = app.ui.slots[i].clone().unwrap_or_else(|| ui::default_name(i));
                app.ui.message = match presets::save(&host.config_dir(), i, &name, &app.config) {
                    Ok(()) => format!("Saved {name}"),
                    Err(_) => "Could not save".into(),
                };
                refresh(host, app);
            }
            ui::Effect::LoadSlot(i) => {
                app.ui.message = match presets::load(&host.config_dir(), i) {
                    Some((config, name)) => {
                        app.config = config;
                        app.ui.message = String::new();
                        let shown = format!("Loaded {name}");
                        app.ui.preset = Some(name);
                        shown
                    }
                    None => format!("Slot {} is empty", i + 1),
                };
            }
            ui::Effect::RenameSlot(i, name) => {
                app.ui.message = match presets::rename(&host.config_dir(), i, &name) {
                    Ok(()) => format!("Named {name}"),
                    Err(_) => "Could not rename".into(),
                };
                refresh(host, app);
            }
            ui::Effect::DuplicateSlot(i) => {
                app.ui.message = match presets::duplicate(&host.config_dir(), i) {
                    Ok(to) => {
                        app.ui.slot = to;
                        format!("Copied to {}", to + 1)
                    }
                    Err(_) => "Could not copy".into(),
                };
                refresh(host, app);
            }
            ui::Effect::DeleteSlot(i) => {
                app.ui.message = match presets::delete(&host.config_dir(), i) {
                    Ok(()) => "Deleted".into(),
                    Err(_) => "Could not delete".into(),
                };
                refresh(host, app);
            }
            ui::Effect::Preview(p) => app.preview = Some((p, app.now())),
            ui::Effect::StudioRestart => app.studio_restart(),
            ui::Effect::Export => {
                app.ui.message = match write(host.config_dir().join(ui::EXPORT_FILE), &app.config) {
                    Ok(()) => format!("Exported to {}", ui::EXPORT_FILE),
                    Err(_) => "Could not export".into(),
                };
            }
            ui::Effect::Import => {
                app.ui.message = match std::fs::read_to_string(host.config_dir().join(ui::EXPORT_FILE)) {
                    Ok(text) => {
                        app.config = Config::load(&text);
                        app.ui.preset = None;
                        "Imported settings".into()
                    }
                    Err(_) => format!("No {} found", ui::EXPORT_FILE),
                };
            }
        }
    }
}

impl ScreenWidget for Panel {
    fn bounds(&self) -> [f32; 4] {
        [0.0, 0.0, self.screen[0], self.screen[1]]
    }

    fn render(
        &mut self,
        _host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        mouse: [f32; 2],
        _hovered: bool,
        _focused: bool,
        _partial_tick: f32,
    ) {
        let Ok(app) = self.app.lock() else { return };
        self.typing = app.ui.editing.is_some() || app.ui.naming.is_some();
        let panel = ui::panel(self.screen, &app.ui, self.left_handed);
        let els = ui::layout(self.screen, &app.ui, &app.config, self.left_handed);
        // Slide in from the panel's own edge.
        let t = ((app.now() - app.opened_at) / 0.18).clamp(0.0, 1.0);
        let away = if panel[0] < self.screen[0] / 2.0 { -1.0 } else { 1.0 };
        let shift = away * (1.0 - t).powi(3) * (panel[2] + 8.0);
        let fade = (app.now() - app.ui.tab_at) / 0.16;
        ui::paint(&mut Screen(draw), panel, &els, mouse, shift.round(), fade);
    }

    fn mouse_clicked(
        &mut self,
        host: &mut dyn ClientHost,
        mouse: [f32; 2],
        button: i32,
        _modifiers: u32,
        _double_click: bool,
    ) -> bool {
        if button != 0 {
            return false;
        }
        let app = Arc::clone(&self.app);
        let Ok(mut guard) = app.lock() else { return false };
        let app = &mut *guard;
        let els = ui::layout(self.screen, &app.ui, &app.config, self.left_handed);
        let hit = els.iter().find(|e| e.action.is_some() && ui::inside(e.rect, mouse));
        match hit.and_then(|e| e.action.map(|a| (a, e.rect))) {
            Some((ui::Action::Slide(setting), rect)) => {
                ui::commit(&mut app.ui, &mut app.config);
                ui::slide(setting, &mut app.config, rect, mouse[0]);
                self.dragging = Some((setting, rect));
            }
            Some((action, _)) => self.run(host, app, action),
            // A tap elsewhere finishes typing.
            None => ui::commit(&mut app.ui, &mut app.config),
        }
        self.typing = app.ui.editing.is_some() || app.ui.naming.is_some();
        drop(guard);
        if std::mem::take(&mut self.closing) {
            host.close_screen();
        }
        true
    }

    fn mouse_dragged(
        &mut self,
        _host: &mut dyn ClientHost,
        mouse: [f32; 2],
        _button: i32,
        _delta: [f32; 2],
        _modifiers: u32,
    ) -> bool {
        let Some((setting, rect)) = self.dragging else { return false };
        if let Ok(mut app) = self.app.lock() {
            ui::slide(setting, &mut app.config, rect, mouse[0]);
        }
        true
    }

    fn mouse_released(&mut self, _host: &mut dyn ClientHost, _mouse: [f32; 2], _button: i32, _modifiers: u32) -> bool {
        self.dragging.take().is_some()
    }

    fn mouse_scrolled(&mut self, host: &mut dyn ClientHost, _mouse: [f32; 2], scroll: [f64; 2], _modifiers: u32) -> bool {
        let app = Arc::clone(&self.app);
        let Ok(mut app) = app.lock() else { return false };
        if scroll[1] != 0.0 && app.ui.list.is_none() {
            let by = if scroll[1] > 0.0 { -1 } else { 1 };
            self.run(host, &mut app, ui::Action::Page(by));
        }
        true
    }

    fn key_pressed(&mut self, host: &mut dyn ClientHost, key: &str, _repeat: bool, _modifiers: u32) -> bool {
        let app = Arc::clone(&self.app);
        let Ok(mut app) = app.lock() else { return false };
        let app = &mut *app;
        // A preset name is being typed.
        if app.ui.naming.is_some() {
            match key {
                "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                    if let Some((slot, name)) = ui::finish_name(&mut app.ui) {
                        self.run_effect(host, app, ui::Effect::RenameSlot(slot, name));
                    }
                }
                "key.keyboard.escape" => app.ui.naming = None,
                "key.keyboard.backspace" => {
                    if let Some((_, typed)) = &mut app.ui.naming {
                        typed.pop();
                    }
                }
                _ => {}
            }
            self.typing = app.ui.editing.is_some() || app.ui.naming.is_some();
            return true;
        }
        if app.ui.editing.is_none() {
            return false;
        }
        match key {
            "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                let app = &mut *app;
                ui::commit(&mut app.ui, &mut app.config);
            }
            "key.keyboard.escape" => app.ui.editing = None,
            "key.keyboard.backspace" => {
                if let Some((_, typed)) = &mut app.ui.editing {
                    typed.pop();
                }
            }
            _ => {}
        }
        self.typing = app.ui.editing.is_some();
        true
    }

    fn char_typed(&mut self, _host: &mut dyn ClientHost, c: char, _modifiers: u32) -> bool {
        let Ok(mut app) = self.app.lock() else { return false };
        if app.ui.naming.is_some() {
            ui::type_name(&mut app.ui, c);
            return true;
        }
        ui::type_char(&mut app.ui, c);
        app.ui.editing.is_some()
    }

    fn captures_input(&self) -> bool {
        self.typing
    }
}
