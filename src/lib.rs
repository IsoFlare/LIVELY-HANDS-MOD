//! Lively Hands: visible, animated first-person hands. Original code and motion.
pub mod anim;
pub mod config;
pub mod math;
pub mod rig;
pub mod ui;

mod gui;
mod motion;
mod moves;
mod gait;
mod pack;
mod presets;
pub mod studio;

use anim::{Frame, HandState};
use config::{g, Category, Config};
use mod_api::{
    self, ClientHost, ClientTickPostEvent, Flow, Hand, HandDrawContext, Hooks, ItemStack,
    KeyConflictContext, KeyRegistration, MainHand, Registrar, RegistrationContext, RenderHandEvent,
    ScreenInitPostEvent, UseAnimation, ItemDisplayContext, ClientReloadHost, ClientResourcesReloadedEvent, Identifier, PackType,
};
use rig::{Kind, Op, Ops, Use, V};
use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub(crate) const ID: &str = "lively_hands";

/// Bumped when resource packs reload, so models are read again.
static RELOADS: AtomicU32 = AtomicU32::new(0);

/// Everything that changes while the game runs.
pub(crate) struct App {
    pub config: Config,
    pub saved: Config,
    pub ui: ui::Ui,
    pub loaded: bool,
    pub hands: [HandState; 2],
    pub track: motion::Track,
    /// A preview the screen asked for, and when it began.
    pub preview: Option<(ui::Preview, f32)>,
    /// The Studio's own clock, the clock a frame earlier, and what it asked of the hands this frame.
    pub studio_clock: f32,
    pub studio_fresh: bool,
    pub studio_seen: f32,
    pub studio_drive: studio::Drive,
    pub screen_was_open: bool,
    pub opened_at: f32,
    started: Instant,
    /// Handles found in the packs' models, per item and side.
    grips: HashMap<(u64, bool), Option<V>>,
    grips_for: u32,
}

impl Default for App {
    fn default() -> Self {
        App {
            config: Config::default(),
            saved: Config::default(),
            ui: ui::Ui::default(),
            loaded: false,
            hands: Default::default(),
            track: Default::default(),
            preview: None,
            studio_clock: 0.0,
            studio_fresh: true,
            studio_seen: 0.0,
            studio_drive: studio::Drive::default(),
            screen_was_open: false,
            opened_at: 0.0,
            started: Instant::now(),
            grips: HashMap::new(),
            grips_for: 0,
        }
    }
}

impl App {
    pub fn now(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    pub fn studio_restart(&mut self) {
        self.studio_clock = 0.0;
        self.studio_fresh = true;
        self.studio_seen = self.now();
    }

    /// The Studio is open on its page with a clip picked.
    fn studio_running(&self) -> bool {
        self.screen_was_open && self.ui.tab == ui::STUDIO && self.ui.studio.on
    }

    /// Moves the Studio's clock once a frame and works out what the hands are asked to do.
    fn studio_step(&mut self, now: f32) {
        let s = self.ui.studio;
        let dt = (now - self.studio_seen).clamp(0.0, 0.1);
        self.studio_seen = now;
        let before = if self.studio_fresh { -1.0 } else { self.studio_clock };
        self.studio_fresh = false;
        if s.playing {
            self.studio_clock += dt * s.speed;
        }
        let list = studio::clips(s.item);
        self.studio_drive = studio::drive(list[s.clip.min(list.len() - 1)], self.studio_clock, before);
    }

    /// Where this item is held. The pack's model is read once, then remembered.
    fn grip(&mut self, host: &dyn ClientHost, stack: Option<&ItemStack>, kind: Kind, item: u64, left: bool) -> V {
        let built_in = rig::grip(kind);
        let Some(stack) = stack else { return built_in };
        if kind == Kind::Spear {
            return built_in;
        }
        if self.config.global[g::PACKS] <= 0.5 {
            return built_in;
        }
        let reloads = RELOADS.load(Ordering::Relaxed);
        if self.grips_for != reloads {
            self.grips.clear();
            self.grips_for = reloads;
        }
        self.grips
            .entry((item, left))
            .or_insert_with(|| stack.item().id(host).and_then(|id| pack_grip(host, id, kind, left)))
            .unwrap_or(built_in)
    }
}

/// Follows the winning pack's item definition to its model and finds the handle.
fn pack_grip(host: &dyn ClientHost, id: &str, kind: Kind, left: bool) -> Option<V> {
    let open = |name: &str| -> Option<String> {
        let at = Identifier::parse(name).ok()?;
        let reader = host.open_resource(PackType::ClientResources, &at).ok()??;
        let mut text = String::new();
        // No model is near this size; a broken pack can't stall the game.
        reader.take(2 << 20).read_to_string(&mut text).ok()?;
        Some(text)
    };
    let (space, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let definition = pack::Json::parse(&open(&format!("{space}:items/{path}.json"))?)?;
    pack::grip(&pack::load(pack::model_of(&definition)?, &open), kind, left)
}

#[derive(Default)]
struct Mod {
    app: Arc<Mutex<App>>,
}

fn draw_ops(draw: &mut dyn HandDrawContext, ops: &Ops) {
    for op in ops.iter() {
        match op {
            Op::T(by) => draw.translate(by),
            Op::Rx(d) => draw.rotate_about([1.0, 0.0, 0.0], d, [0.0; 3]),
            Op::Ry(d) => draw.rotate_about([0.0, 1.0, 0.0], d, [0.0; 3]),
            Op::Rz(d) => draw.rotate_about([0.0, 0.0, 1.0], d, [0.0; 3]),
            Op::S(v) => draw.scale(v),
        }
    }
}

fn draw_arm(draw: &mut dyn HandDrawContext, side: MainHand, ops: &[&Ops]) {
    draw.push();
    for list in ops {
        draw_ops(draw, list);
    }
    draw.render_arm(side);
    draw.pop();
}

/// What is in the hand, as far as animation cares.
struct Held {
    kind: Kind,
    category: Category,
    animation: UseAnimation,
    item: u64,
    crossbow: bool,
    rod: bool,
}

fn held(host: &dyn ClientHost, stack: Option<&ItemStack>) -> Held {
    let mut held = Held {
        kind: Kind::Generic,
        category: Category::Other,
        animation: UseAnimation::None,
        item: 0,
        crossbow: false,
        rod: false,
    };
    let Some(stack) = stack else { return held };
    let key = stack.item();
    let Some(id) = key.id(host) else { return held };
    let block = host.block_key(id).and_then(|b| host.block_item(b)) == Some(key);
    held.animation = stack.use_animation(host);
    held.kind = rig::classify(id, block);
    held.category = Category::of(
        id,
        held.animation == UseAnimation::Eat,
        held.animation == UseAnimation::Drink,
        block,
    );
    // FNV-1a: enough to notice the item changing, with nothing allocated.
    held.item = id.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    held.crossbow = held.category == Category::Crossbow;
    held.rod = id == "minecraft:fishing_rod";
    // Maps are read, not swung: the game keeps them.
    if held.kind == Kind::Untouched && id != "minecraft:filled_map" {
        held.kind = Kind::Generic;
    } else if id == "minecraft:filled_map" {
        held.kind = Kind::Untouched;
    }
    held
}

/// Ticks to load this crossbow: Quick Charge takes five off per level.
fn charge_ticks(stack: &ItemStack) -> f32 {
    use mod_api::Tag;
    const KEY: &str = "minecraft:enchantments";
    const QUICK: &str = "minecraft:quick_charge";
    let same = |key: &[u16], name: &str| key.iter().copied().eq(name.encode_utf16());
    let level = stack.components().and_then(|c| {
        let (_, tag) = c.as_nbt().iter().find(|(key, _)| same(&key.0, KEY))?;
        let Tag::Compound(levels) = tag else { return None };
        match levels.iter().find(|(key, _)| same(&key.0, QUICK))?.1 {
            Tag::Int(n) => Some(*n as f32),
            _ => None,
        }
    });
    (25.0 - 5.0 * level.unwrap_or(0.0)).max(1.0)
}

fn charged(stack: &ItemStack) -> bool {
    use mod_api::Tag;
    const KEY: &str = "minecraft:charged_projectiles";
    stack.components().is_some_and(|c| {
        // Compared unit by unit, so no key string is built each frame.
        c.as_nbt().iter().any(|(key, tag)| {
            key.0.iter().copied().eq(KEY.encode_utf16())
                && matches!(tag, Tag::List(list) if !list.is_empty())
        })
    })
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new("open", "key.keyboard.j")
                .label("lively_hands.key.open")
                .context(KeyConflictContext::InGame),
        );
        // Mods > Config opens the mod's own screen.
        let _ = r.register_config_screen(Arc::new(|_host: &dyn ClientHost| true));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let Ok(mut app) = self.app.lock() else { return };
        gui::load_once(host, &mut app);
        app.track.sample(host);
        let open = host.mod_screen() == Some(ID);
        if app.screen_was_open && !open {
            gui::closed(host, &mut app);
        }
        app.screen_was_open = open;
        // Opening the screen builds it at once, which takes the lock again.
        drop(app);
        if let Ok(key) = host.mod_key_mapping(ID, "open") {
            if key.consume_click(host).unwrap_or(false) && !open {
                host.mod_screen_open(ID);
            }
        }
    }

    fn client_resources_reloaded(&self, _host: &dyn ClientReloadHost, _event: &mut ClientResourcesReloadedEvent) {
        RELOADS.fetch_add(1, Ordering::Relaxed);
    }

    fn screen_init_post(&self, host: &dyn ClientHost, event: &mut ScreenInitPostEvent<'_>) {
        if host.mod_screen() != Some(ID) {
            return;
        }
        let [_, _, width, height] = event.screen.rect;
        event.widgets.add_widget(Box::new(gui::Panel::open(&self.app, host, [width, height])));
    }

    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        let Ok(mut app) = self.app.lock() else { return Flow::Continue };
        let app = &mut *app;
        if app.config.global[g::ENABLED] <= 0.5 {
            return Flow::Continue;
        }
        let now = app.now();
        let render = &mut *event.render;
        let hand = render.hand;
        let index = usize::from(hand == Hand::Off);
        let left = host.gui_options().main_hand_left != (hand == Hand::Off);
        let side = if left { MainHand::Left } else { MainHand::Right };
        let (equip, attack, partial) = (render.equip, render.swing, render.partial);
        let stack = render.stack;
        let info = held(host, stack);
        if index == 0 {
            app.ui.held = stack.map(|_| info.category);
        }
        if info.kind == Kind::Untouched {
            return Flow::Continue;
        }

        let loaded = info.crossbow && stack.is_some_and(charged);
        let mut known_pose = true;
        let mut used = match host.local_item_use() {
            Some(u) if u.hand == hand => {
                let ticks = u.ticks_used as f32 + partial;
                match info.animation {
                    UseAnimation::Eat | UseAnimation::Drink => Use::Eat {
                        time: u.ticks_remaining as f32 - partial + 1.0,
                        duration: (u.ticks_used + u.ticks_remaining) as f32,
                    },
                    UseAnimation::Bow => Use::Bow { ticks },
                    UseAnimation::Crossbow => Use::Crossbow { ticks },
                    UseAnimation::Block => Use::Block,
                    UseAnimation::Trident => Use::Trident { ticks },
                    UseAnimation::Spear => Use::Spear { ticks },
                    UseAnimation::Brush => Use::Brush {
                        remaining: u.ticks_remaining as f32,
                        partial,
                    },
                    // Poses the mod does not rebuild: offsets only.
                    _ => {
                        known_pose = false;
                        Use::None
                    }
                }
            }
            _ if loaded && index == 0 && attack < 0.001 => Use::Charged,
            _ => Use::None,
        };

        let mut motion = app.track.blend(partial);
        let (mut poke, mut lower) = (false, 0.0);
        let studio_on = app.studio_running();
        let mut tuned: Option<Config> = None;
        if studio_on {
            if index == 0 {
                app.studio_step(now);
            }
            let (d, s) = (app.studio_drive, app.ui.studio);
            if d.walk {
                motion.speed = 1.0;
                motion.stride = d.stride;
                if d.sprint {
                    motion.speed = 1.3;
                    motion.sprint = 1.0;
                }
            }
            motion.lift = motion.lift.max(d.lift);
            if s.hand == 2 || s.hand == index {
                poke |= d.poke;
                lower = d.lower;
                if let Some(u) = d.used {
                    used = u;
                    known_pose = true;
                }
            }
            if (s.power - 1.0).abs() > 1e-3 {
                let mut c = app.config.clone();
                c.global[g::INTENSITY] = config::GLOBAL[g::INTENSITY].clamp(c.global[g::INTENSITY] * s.power);
                tuned = Some(c);
            }
        }
        if let Some((kind, at)) = app.preview.filter(|_| !studio_on) {
            let t = now - at;
            // The hand being edited takes the preview; on the other pages, the main one.
            let edited = if app.ui.tab == 1 { app.ui.hand % 2 } else { 0 };
            match kind {
                // One swing: taken by the hand being edited, then forgotten.
                ui::Preview::Swing if t < 1.0 => {
                    if index == edited {
                        poke = true;
                        app.preview = None;
                    }
                }
                ui::Preview::Switch if t < 0.6 => {
                    lower = if index == edited { 1.0 - (t / 0.3 - 1.0).abs() } else { 0.0 };
                }
                ui::Preview::Walk | ui::Preview::Sprint if t < 3.0 => {
                    motion.speed = 1.0;
                    motion.stride = now * 11.0;
                    if kind == ui::Preview::Sprint {
                        motion.speed = 1.3;
                        motion.sprint = 1.0;
                    }
                }
                // A jump: up, then back down.
                ui::Preview::Jump if t < 0.8 => {
                    motion.lift = (t / 0.8 * std::f32::consts::PI).sin() * 0.45;
                }
                // The edited hand eats (or drinks) for two seconds.
                ui::Preview::Eat if t < 2.0 => {
                    if index == edited && !info.crossbow {
                        used = Use::Eat { time: (40.0 - t * 20.0).max(1.0), duration: 40.0 };
                        known_pose = true;
                    }
                }
                ui::Preview::Block if t < 1.6 => {
                    if index == edited {
                        used = Use::Block;
                        known_pose = true;
                    }
                }
                _ => app.preview = None,
            }
        }

        let frame = Frame {
            now,
            left,
            hand: index,
            category: info.category,
            kind: info.kind,
            used,
            known_pose,
            attack,
            equip,
            item: info.item,
            empty: stack.is_none(),
            charged: loaded,
            breaking: app.track.breaking,
            rod: info.rod.then_some(app.track.hook),
            poke,
            lower,
            grip: app.grip(host, stack, info.kind, info.item, left),
            charge: if matches!(used, Use::Crossbow { .. }) { stack.map_or(25.0, charge_ticks) } else { 25.0 },
            other_swing: if index == 1 { app.hands[0].swinging(now) } else { 0.0 },
        };
        let out = anim::compose(tuned.as_ref().unwrap_or(&app.config), &mut app.hands[index], &frame, &motion);
        render.translation = out.translation;
        render.rotation = out.rotation;
        render.scale = out.scale;

        // A spear is placed and drawn by the mod, in place of the game's.
        if let (Some(list), Some(stack)) = (&out.item, stack) {
            let context = if left {
                ItemDisplayContext::FirstPersonLeftHand
            } else {
                ItemDisplayContext::FirstPersonRightHand
            };
            let draw = &mut *event.draw;
            draw.push();
            draw_ops(draw, list);
            let drawn = draw.item(stack, context, None, 0);
            draw.pop();
            if drawn {
                event.cancelled = true;
            }
        }

        if app.config.global[g::ARMS] <= 0.5 {
            return Flow::Continue;
        }
        let invisible = host
            .local_player()
            .and_then(|p| p.entity().is_invisible(host))
            .unwrap_or(false);
        if invisible {
            return Flow::Continue;
        }

        let draw = &mut *event.draw;
        if stack.is_none() {
            // The game draws the empty main arm with our pose. The empty off
            // hand only appears when both hands are at work.
            let both = motion.swim.max(motion.crawl).max(motion.climb);
            if hand == Hand::Off && both <= 0.05 {
                // Every second bare punch is thrown by the other fist.
                if let Some(fist) = anim::off_fist(&app.config, &app.hands[0], now, left) {
                    draw_arm(draw, side, &[&fist]);
                }
            }
            if hand == Hand::Off && both > 0.05 {
                let mut t = out.translation;
                t[1] -= (1.0 - both) * 0.7;
                let mut pose = rig::pose_ops(t, out.rotation);
                pose.push(Op::S([out.scale; 3]));
                draw_arm(draw, side, &[&pose, &rig::bare_arm(left, 0.0, 0.0)]);
            }
            return Flow::Continue;
        }
        if let Some(arm) = out.arm {
            draw_arm(draw, side, &[&arm]);
        }
        if let Some(other) = out.other {
            let side = if left { MainHand::Right } else { MainHand::Left };
            draw_arm(draw, side, &[&other]);
        }
        Flow::Continue
    }
}
