//! The animation engine: per-hand timelines and the final pose. No game types.
use crate::config::{g, p, Category, Config};
use crate::math::Affine;
use crate::moves::{self, Pose};
use crate::gait::{self, Pace};
use crate::rig::{self, Kind, Motion, Op, Ops, Strength, Use, V};

const PI: f32 = std::f32::consts::PI;

/// A one-off motion started by something the player did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Release,
    Fire,
    Throw,
    Cast,
    Reel,
    Raise,
    /// A shield lowered after blocking.
    Lower,
    /// A spear let go of after a charge.
    Lunge,
}

impl Act {
    fn seconds(self) -> f32 {
        match self {
            Act::Release | Act::Fire => 0.35,
            Act::Raise => 0.3,
            Act::Lower => 0.32,
            Act::Throw => 0.5,
            Act::Lunge => 0.4,
            Act::Cast => 0.45,
            Act::Reel => 0.4,
        }
    }
}

/// What one hand is doing this frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub now: f32,
    pub left: bool,
    /// 0 main, 1 off.
    pub hand: usize,
    pub category: Category,
    pub kind: Kind,
    pub used: Use,
    /// False for poses the mod does not rebuild (spears, spyglass): only offsets apply.
    pub known_pose: bool,
    pub attack: f32,
    pub equip: f32,
    /// Identifies the item, so switching can be seen.
    pub item: u64,
    pub empty: bool,
    pub charged: bool,
    pub breaking: bool,
    /// A fishing rod's hook: whether one is out and whether it is biting.
    pub rod: Option<(bool, bool)>,
    /// The settings screen asked for a swing.
    pub poke: bool,
    /// The settings screen's item switch: 0 up, 1 lowered.
    pub lower: f32,
    /// How far the main hand is through its swing, so the other can react.
    pub other_swing: f32,
    /// The item's handle, in the form of [`rig::grip`].
    pub grip: V,
    /// Ticks a crossbow takes to load.
    pub charge: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HandState {
    seen: bool,
    last_now: f32,
    item: u64,
    used: Option<Use>,
    charged: bool,
    hook: bool,
    attack: f32,
    swing_at: Option<f32>,
    /// Seconds the current swing lasts.
    swing_length: f32,
    /// Which move of the combo this swing is, and when the last one began.
    step: u32,
    last_swing: Option<f32>,
    /// Where the swing is now, and where the current one took over from.
    pose: Pose,
    from: Pose,
    /// Whether the current swing is a bare-handed punch.
    punch: bool,
    blocking: bool,
    /// How far the hand under a loaded crossbow has come up.
    support: f32,
    act: Option<(Act, f32)>,
    switch_at: Option<f32>,
    busy: f32,
    /// How far a trident is drawn back, eased so letting go does not jump.
    charge: f32,
    /// How far it is lowered to stay on screen while drawn.
    aim: f32,
    /// A spear's thrust last frame, and what it was when the current one began, so a
    /// second thrust carries on from where the first was instead of snapping to rest.
    last_jab: f32,
    jab_from: f32,
    motion_t: V,
    motion_r: V,
    speed_t: V,
    speed_r: V,
    /// A hanging item's swing: pitch and roll, and how fast each changes.
    sway: [f32; 2],
    sway_speed: [f32; 2],
    /// How much idle, walking and running show, and how fast each is changing.
    weights: [f32; 3],
    weight_speed: [f32; 3],
    /// The game's equip value last frame, and the one drawn (raised and lowered at the chosen speeds).
    equip_seen: f32,
    equip_shown: f32,
}

/// The game's swing takes six ticks.
const SWING_SECONDS: f32 = 0.3;
/// The mod's moves are longer, for the wind up and follow through.
const MOVE_SECONDS: f32 = 0.42;
const PUNCH_SECONDS: f32 = 0.36;
/// A pause this long starts the combo again.
const COMBO_SECONDS: f32 = 1.1;

impl HandState {
    /// Follows the game's equip value (0 raised, 1 lowered) at its own speed.
    /// The game says when to swap the item; this only changes how fast the hand
    /// travels, so a faster lowering waits down for the swap and a slower raising
    /// keeps rising after it. At the usual speeds it is the game's value itself.
    fn track_equip(&mut self, e: f32, dt: f32, raise: f32, lower: f32) -> f32 {
        let plain = (raise - 1.0).abs() < 1e-3 && (lower - 1.0).abs() < 1e-3;
        if !self.seen || dt <= 0.0 || plain {
            self.equip_shown = e;
        } else {
            let moving = e - self.equip_seen;
            let (target, rate) = if moving > 0.0005 {
                (1.0, lower)
            } else if moving < -0.0005 {
                (0.0, raise)
            } else {
                (e, raise)
            };
            // The game covers the whole way in about an eighth of a second.
            let step = 8.0 * rate * dt;
            let d = target - self.equip_shown;
            self.equip_shown += d.clamp(-step, step);
        }
        if dt > 0.0 || !self.seen {
            self.equip_seen = e;
        }
        self.equip_shown
    }

    fn observe(&mut self, f: &Frame, swing_speed: f32, seconds: f32, combo: bool) {
        let same = self.seen && self.item == f.item;
        if self.seen && !same {
            self.switch_at = Some(f.now);
            self.act = None;
            self.swing_at = None;
            (self.pose, self.from, self.step) = (moves::REST, moves::REST, 0);
            (self.last_jab, self.jab_from) = (0.0, 0.0);
        }
        if same {
            if f.used == Use::Block && !self.blocking {
                self.act = Some((Act::Raise, f.now));
            }
            if f.used != Use::Block && self.blocking {
                self.act = Some((Act::Lower, f.now));
            }
            match (self.used, f.used) {
                (Some(Use::Bow { ticks }), Use::None) if ticks > 3.0 => self.act = Some((Act::Release, f.now)),
                (Some(Use::Trident { ticks }), Use::None) if ticks > 8.0 => self.act = Some((Act::Throw, f.now)),
                (Some(Use::Spear { ticks }), Use::None) if ticks > 6.0 => self.act = Some((Act::Lunge, f.now)),
                _ => {}
            }
            if self.charged && !f.charged {
                self.act = Some((Act::Fire, f.now));
            }
            if let Some((out, _)) = f.rod {
                if out != self.hook {
                    self.act = Some((if out { Act::Cast } else { Act::Reel }, f.now));
                }
            }
        }
        // A new swing starts when progress leaves zero or jumps back. A slowed
        // swing finishes before the next one, so it never snaps.
        let started = f.attack > 0.0 && (self.attack <= 0.0 || f.attack < self.attack - 0.3);
        let speed = swing_speed.max(0.1);
        if self.swing_at.is_some_and(|at| f.now - at >= self.swing_length / speed || f.now < at) {
            self.swing_at = None;
            self.pose = moves::REST;
        }
        // The next blow may take over once this one has landed; the game's own
        // swing always plays out, so it never snaps.
        let free = self.swing_at.is_none()
            || self.swing_length > SWING_SECONDS && self.swing(f.now, speed) >= moves::CHAIN;
        if (started || f.poke) && free {
            let chained = combo && self.last_swing.is_some_and(|at| f.now - at < COMBO_SECONDS);
            self.step = if chained { self.step.wrapping_add(1) } else { 0 };
            (self.from, self.last_swing) = (self.pose, Some(f.now));
            self.jab_from = self.last_jab;
            (self.swing_at, self.swing_length, self.punch) = (Some(f.now), seconds, f.empty);
        }
        self.blocking = f.used == Use::Block;
        self.seen = true;
        self.item = f.item;
        self.used = Some(f.used);
        self.charged = f.charged;
        self.hook = f.rod.is_some_and(|r| r.0);
        self.attack = f.attack;
    }

    /// 0..1 through the mod's swing, or 0 at rest.
    fn swing(&self, now: f32, speed: f32) -> f32 {
        self.swing_at
            .map_or(0.0, |at| ((now - at) * speed / self.swing_length.max(0.05)).clamp(0.0, 1.0))
    }

    /// For the other hand: how far through a swing, ignoring speed settings.
    pub fn swinging(&self, now: f32) -> f32 {
        self.swing(now, 1.0)
    }
}

fn smooth_step(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Wind back, snap through, bite, spring home: 0, -0.35, 1.12, 1, 0.
/// A spear's thrust: a short draw back, then straight out and back, every joint easing
/// (no sudden stop), so it stays precise instead of jerky.
fn thrust(u: f32) -> f32 {
    if u < 0.22 {
        -0.25 * smooth_step(u / 0.22)
    } else if u < 0.44 {
        -0.25 + 1.25 * smooth_step((u - 0.22) / 0.22)
    } else if u < 0.54 {
        1.0
    } else {
        1.0 - smooth_step((u - 0.54) / 0.46)
    }
}

fn strike(u: f32) -> f32 {
    if u < 0.18 {
        -0.35 * smooth_step(u / 0.18)
    } else if u < 0.40 {
        // Speeds up all the way into the hit.
        let x = (u - 0.18) / 0.22;
        -0.35 + 1.47 * x * x
    } else if u < 0.56 {
        1.12 - 0.12 * smooth_step((u - 0.40) / 0.16)
    } else {
        let x = ((u - 0.56) / 0.44).min(1.0);
        1.0 - smooth_step(x) - 0.10 * (x * PI).sin() * x
    }
}

/// The shudder as a blow lands.
fn impact(u: f32) -> f32 {
    let d = (u - moves::HIT) / 0.22;
    if (0.0..1.0).contains(&d) { (d * PI * 5.0).sin() * (1.0 - d) } else { 0.0 }
}

/// The item anchor moved by a swing pose, turned about the grip.
pub fn swing_anchor(left: bool, equip: f32, pose: Pose, k: f32, grip: V) -> Affine {
    let s = if left { -1.0 } else { 1.0 };
    let base = [s * 0.56, -0.52 - equip * 0.6, -0.72];
    let (t, r) = pose;
    let pivot = [base[0] + grip[0] * s, base[1] + grip[1], base[2] + grip[2]];
    let mut o = Ops::default();
    o.push(Op::T([s * t[0] * k, t[1] * k, t[2] * k]))
        .push(Op::T(pivot))
        .push(Op::Rx(r[0] * k))
        .push(Op::Ry(s * r[1] * k))
        .push(Op::Rz(s * r[2] * k))
        .push(Op::T([-pivot[0], -pivot[1], -pivot[2]]))
        .push(Op::T(base));
    Affine::from_ops(&o)
}

/// The game's swing with its angle scaled.
fn game_swing(left: bool, equip: f32, u: f32, k: f32) -> Affine {
    let s = if left { -1.0 } else { 1.0 };
    let root = u.max(0.0).sqrt();
    let mut o = Ops::default();
    o.push(Op::T([s * 0.56, -0.52 - equip * 0.6, -0.72]))
        .push(Op::T([
            s * -0.4 * (root * PI).sin() * k,
            0.2 * (root * PI * 2.0).sin() * k,
            -0.2 * (u * PI).sin() * k,
        ]))
        .push(Op::Ry(s * (45.0 - (u * u * PI).sin() * 20.0 * k)))
        .push(Op::Rz(s * (root * PI).sin() * -20.0 * k))
        .push(Op::Rx((root * PI).sin() * -80.0 * k))
        .push(Op::Ry(s * -45.0));
    Affine::from_ops(&o)
}

/// A bare arm moved by a punch, turned about the fist.
fn punched(left: bool, equip: f32, pose: Pose) -> Affine {
    let s = if left { -1.0 } else { 1.0 };
    let fist = [s * 0.42, -0.36 - equip * 0.6, -0.80];
    let (t, r) = pose;
    let mut o = Ops::default();
    o.push(Op::T([s * t[0], t[1], t[2]]))
        .push(Op::T(fist))
        .push(Op::Rx(r[0]))
        .push(Op::Ry(s * r[1]))
        .push(Op::Rz(s * r[2]))
        .push(Op::T([-fist[0], -fist[1], -fist[2]]));
    o.extend(&rig::bare_arm(left, equip, 0.0));
    Affine::from_ops(&o)
}

/// The other fist, up from below, on every second punch of a combo.
pub fn off_fist(cfg: &Config, main: &HandState, now: f32, left: bool) -> Option<Ops> {
    if !main.punch || main.step % 2 == 0 {
        return None;
    }
    let profile = &cfg.profiles[Category::Other as usize];
    let u = main.swing(now, cfg.global[g::SWING_SPEED] * profile[p::SPEED]);
    if u <= 0.0 || u >= 1.0 {
        return None;
    }
    let mv = &moves::PUNCH[(main.step / 2) as usize % moves::PUNCH.len()];
    let (mut t, r) = moves::sample(mv, moves::REST, u);
    let k = cfg.global[g::SWING_ANGLE];
    t = [t[0] * k, t[1] * k, t[2] * k];
    let up = smooth_step(u / 0.2) * smooth_step((1.0 - u) / 0.3);
    t[1] -= (1.0 - up) * 0.7;
    // The fist is mirrored for its side; the hand's own placement is not.
    let place = &cfg.hands[1];
    let s = if left { -1.0 } else { 1.0 };
    t[0] += s * place[0];
    t[1] += place[1];
    t[2] -= place[2];
    let (t, r, scale) = punched(left, 0.0, (t, r)).then(Affine::from_ops(&rig::bare_arm(left, 0.0, 0.0)).inverse()).parts();
    let mut o = rig::pose_ops(t, r);
    o.push(Op::S([scale; 3]));
    o.extend(&rig::bare_arm(left, 0.0, 0.0));
    Some(o)
}

/// Extra movement for this kind of item and for one-off actions.
fn item_motion(f: &Frame, hand: &HandState, time: f32, amount: f32, actions: f32) -> (V, V) {
    let s = if f.left { -1.0 } else { 1.0 };
    let mut t = [0.0f32; 3];
    let mut r = [0.0f32; 3];
    let wave = |rate: f32| (time * rate).sin();
    let calm = (1.0 - hand.busy) * amount;
    match f.category {
        Category::Sword => {
            r[2] += s * wave(1.3) * 1.8 * calm;
            r[0] += wave(0.9) * 1.2 * calm;
        }
        Category::Axe | Category::Pickaxe => {
            t[1] += wave(1.2) * 0.008 * calm;
            r[0] += wave(1.2) * 1.6 * calm;
        }
        Category::Shovel | Category::Hoe => r[1] += wave(1.1) * 2.0 * calm,
        Category::Bow | Category::Crossbow => r[1] += s * wave(1.0) * 1.5 * calm,
        Category::Shield => t[1] += wave(0.9) * 0.012 * calm,
        Category::Trident => r[2] += s * wave(0.8) * 2.5 * calm,
        Category::Spear => r[1] += s * wave(1.6) * 1.4 * calm,
        Category::Rod => r[1] += wave(1.4) * 1.0 * calm,
        Category::Food => t[1] += wave(2.2).max(0.0).powi(6) * 0.025 * calm,
        Category::Potion => {
            r[2] += wave(2.6) * 3.0 * calm;
            r[0] += (time * 2.1).cos() * 1.5 * calm;
        }
        Category::Block if f.kind == Kind::Hanging => {}
        Category::Block => r[1] += wave(0.8) * 2.5 * calm,
        Category::Other => r[1] += wave(1.4) * 1.0 * calm,
    }
    if f.kind == Kind::Torch {
        t[0] += wave(7.0) * wave(4.3) * 0.004 * calm;
    }

    // Held uses.
    match f.used {
        Use::Eat { time: left, duration } if f.category == Category::Potion => {
            let done = 1.0 - (left / duration.max(1.0)).clamp(0.0, 1.0);
            // Lifted a little and tipped, so the bottle stays in view.
            let tip = smooth_step(done * 2.0) * actions;
            t[1] += 0.09 * tip;
            r[0] += 7.0 * tip;
            r[2] += s * 12.0 * tip;
        }
        Use::Eat { .. } => {
            r[2] += s * wave(16.0) * 4.0 * actions;
            // A tug with every bite.
            let bite = wave(8.0).max(0.0).powi(4) * actions;
            r[0] += bite * 9.0;
            t[2] += bite * 0.05;
        }
        Use::Bow { ticks } if ticks >= 20.0 => {
            t[0] += wave(31.0) * 0.003 * actions;
            t[1] += wave(27.0) * 0.003 * actions;
        }
        Use::Crossbow { ticks } => {
            let q = (ticks / f.charge.max(1.0)).clamp(0.0, 1.0);
            let pull = smooth_step((q - 0.2) / 0.65);
            // Tipped towards the pulling hand, straining, then a click.
            // The top turned towards the eye, to show the string being drawn.
            r[0] += (22.0 * smooth_step(q * 4.0) + 6.0 * pull) * actions;
            r[2] += s * 8.0 * smooth_step(q * 4.0) * actions;
            t[1] += wave(34.0) * 0.004 * pull * (1.0 - smooth_step((q - 0.8) * 8.0)) * actions;
            let click = ((q - 0.88) / 0.12).clamp(0.0, 1.0);
            t[1] -= (click * PI).sin() * 0.035 * actions;
        }
        Use::Block => {
            // Brought up and in front, held square and steady. Not far towards the middle,
            // so it stays clear of what the other hand carries.
            r[2] += s * -10.0 * hand.busy * actions;
            r[0] -= 4.0 * hand.busy * actions;
            t[1] += 0.06 * hand.busy * actions;
            t[2] -= 0.04 * hand.busy * actions;
            t[0] += s * -0.03 * hand.busy * actions;
        }
        Use::Trident { ticks } => {
            let power = smooth_step(ticks / 10.0);
            // Straining against the pull: the prongs shiver more as it charges, and a
            // charge held for long enough trembles with the effort.
            let held = ((ticks - 10.0) / 30.0).clamp(0.0, 1.0);
            t[0] += wave(43.0) * (0.004 * power + 0.003 * held) * actions;
            r[2] += s * wave(37.0) * (1.8 * power + 1.5 * held) * actions;
        }
        _ => {}
    }

    // Drawn back a little more with every tick of the charge, leaning into it; it eases
    // away after the throw instead of dropping, and the throw's kick carries on from it.
    if f.kind == Kind::Trident {
        t[2] += 0.16 * hand.charge * actions;
        t[1] += 0.03 * hand.charge * actions;
        r[0] -= 8.0 * hand.charge * actions;
    }
    if let Some((act, at)) = hand.act {
        let u = (f.now - at) / act.seconds();
        if (0.0..1.0).contains(&u) {
            let kick = (u * PI).sin() * (1.0 - u) * actions;
            // Heavy things start gently: the same shape, easing in from rest.
            let soft = (u * PI).sin().powi(2) * (1.0 - u) * actions * 1.05;
            match act {
                // The shield is shoved out as it comes up.
                Act::Raise => {
                    let kick = soft;
                    t[2] -= 0.22 * kick;
                    r[0] -= 12.0 * kick;
                }
                Act::Release => {
                    t[2] += 0.20 * kick;
                    r[0] += 14.0 * kick;
                }
                Act::Fire => {
                    t[2] += 0.28 * kick;
                    t[1] += 0.10 * kick;
                    r[0] += 26.0 * kick;
                }
                // Heavy: driven out, the shoulder dropping into it and the weight carrying on.
                Act::Throw => {
                    let kick = soft;
                    t[2] -= 0.55 * kick;
                    t[1] -= 0.10 * kick;
                    r[0] -= 45.0 * kick;
                    r[2] += s * 14.0 * kick;
                }
                // The shield settles as it comes down, dipping a little and rocking back.
                Act::Lower => {
                    let kick = soft;
                    t[1] -= 0.05 * kick;
                    t[2] += 0.05 * kick;
                    r[0] += 9.0 * kick;
                }
                Act::Lunge => {}
                Act::Cast => {
                    let w = strike(u) * actions;
                    r[0] -= 48.0 * w;
                    t[2] -= 0.18 * w;
                }
                Act::Reel => {
                    r[0] += 42.0 * kick;
                    t[1] += 0.14 * kick;
                    t[2] += 0.12 * kick;
                }
            }
        }
    }
    if f.rod.is_some_and(|r| r.1) {
        r[0] += wave(38.0) * 7.0 * actions;
        t[1] += wave(29.0) * 0.015 * actions;
    }
    // Mining: a knock as each blow lands.
    if f.breaking {
        let jolt = (time * 34.0).sin() * (f.attack * PI).sin().max(0.0);
        t[0] += jolt * 0.006 * actions;
        t[1] += jolt * 0.010 * actions;
    }
    (t, r)
}

/// The flourish as a newly drawn item rises.
fn switch_motion(f: &Frame, equip: f32, k: f32) -> (V, V) {
    let s = if f.left { -1.0 } else { 1.0 };
    let e = (equip + f.lower).clamp(0.0, 1.0) * k;
    let (t, r): (V, V) = match f.category {
        Category::Sword => ([0.0, 0.0, 0.0], [-55.0, 0.0, s * 70.0]),
        Category::Axe | Category::Pickaxe => ([0.0, 0.0, 0.0], [40.0, 0.0, s * 35.0]),
        Category::Bow | Category::Crossbow => ([0.0, 0.0, 0.1], [0.0, s * 55.0, s * 20.0]),
        // Heavy: it is lifted up through a deep arc.
        Category::Trident => ([0.0, -0.05, 0.12], [-35.0, s * 40.0, s * 15.0]),
        Category::Shield => ([0.2, 0.0, 0.0], [0.0, s * -45.0, 0.0]),
        Category::Block => ([0.0, 0.0, 0.0], [0.0, s * 90.0, 0.0]),
        _ => ([0.0, 0.0, 0.0], [-18.0, 0.0, s * 30.0]),
    };
    // A lantern just rises; spinning it would wind up its chain.
    let r = if f.kind == Kind::Hanging { [0.0; 3] } else { r };
    ([s * t[0] * e, t[1] * e, t[2] * e], [r[0] * e, r[1] * e, r[2] * e])
}

pub struct Out {
    /// What the game's hand pose is set to.
    pub translation: V,
    pub rotation: V,
    pub scale: f32,
    /// Where the arm under a held item is drawn, in view space.
    pub arm: Option<Ops>,
    /// The free hand's arm, when an action needs both.
    pub other: Option<Ops>,
    /// An item the mod draws itself, in place of the game's.
    pub item: Option<Ops>,
}

/// Builds one hand's pose for this frame.
pub fn compose(cfg: &Config, hand: &mut HandState, f: &Frame, motion: &Motion) -> Out {
    let gl = &cfg.global;
    let profile = &cfg.profiles[f.category as usize];
    let place = &cfg.hands[f.hand];
    let s = if f.left { -1.0 } else { 1.0 };

    let dt = if hand.seen { (f.now - hand.last_now).clamp(0.0, 0.1) } else { 0.0 };
    hand.last_now = f.now;
    let speed = gl[g::SPEED];
    let swing_speed = gl[g::SWING_SPEED] * profile[p::SPEED];
    // Placing is for placing: mining with a block in hand punches as usual.
    let mut style = profile[p::STYLE] as usize;
    if style == 7 && f.breaking {
        style = 0;
    }
    let seconds = if f.empty { PUNCH_SECONDS } else if style == 0 { SWING_SECONDS } else { MOVE_SECONDS };
    let shown = hand.track_equip(f.equip, dt, gl[g::EQUIP_SPEED], gl[g::UNEQUIP_SPEED]);
    hand.observe(f, swing_speed, seconds, gl[g::COMBO] > 0.5);

    // Frame-rate independent blends.
    let toward = |rate: f32| 1.0 - (-dt * rate).exp();
    let busy_target = if f.used == Use::None || f.used == Use::Charged { 0.0 } else { 1.0 };
    hand.busy += (busy_target - hand.busy) * toward(12.0 * gl[g::TRANSITION]);
    // A charge builds with the player's own pull, and lets go over a short moment.
    let pulled = match f.used {
        Use::Trident { ticks } => smooth_step(ticks / 10.0),
        _ => 0.0,
    };
    let aimed = match f.used {
        Use::Trident { ticks } => smooth_step(ticks / 5.0),
        _ => 0.0,
    };
    hand.aim = if aimed > hand.aim { aimed } else { hand.aim + (aimed - hand.aim) * toward(9.0 * gl[g::TRANSITION]) };
    hand.charge = if pulled > hand.charge { pulled } else { hand.charge + (pulled - hand.charge) * toward(9.0 * gl[g::TRANSITION]) };

    let mut m = *motion;
    let amount = [gl[g::MAIN_AMOUNT], gl[g::OFF_AMOUNT]][f.hand.min(1)];
    let tempo = [gl[g::MAIN_SPEED], gl[g::OFF_SPEED]][f.hand.min(1)];
    m.time = f.now * speed * tempo * profile[p::TEMPO];
    let overall = gl[g::INTENSITY] * profile[p::INTENSITY] * amount;
    let strength = Strength {
        idle: gl[g::IDLE] * overall * profile[p::IDLE],
        walk: gl[g::WALK] * overall * profile[p::WALK],
        look: gl[g::LOOK] * overall,
        jump: gl[g::JUMP] * overall,
        swing: 0.0,
        bob: gl[g::BOB],
    };
    m.walk_sprint(gl[g::SPRINT] * profile[p::SPRINT] / (gl[g::WALK] * profile[p::WALK]).max(0.01));
    m.sneak *= gl[g::SNEAK];
    m.swim *= gl[g::SWIM];
    m.crawl *= gl[g::SWIM];
    m.climb *= gl[g::CLIMB];

    let (mut t, mut r) =
        rig::hand_motion(f.left, f.kind, &m, &strength, 0.0, 0.0, hand.busy);
    let mut add = |dt_: V, dr: V| {
        for i in 0..3 {
            t[i] += dt_[i];
            r[i] += dr[i];
        }
    };
    if !f.empty {
        let (it, ir) = item_motion(f, hand, m.time, gl[g::IDLE] * overall, gl[g::ACTIONS]);
        add(it, ir);
    }
    // How this kind of thing is carried, quiet while it is used or swung.
    let u_now = hand.swing(f.now, swing_speed);
    // A shield held up still moves with the body, only less.
    let hold = if f.category == Category::Shield { 0.65 } else { 1.0 };
    let quiet = (1.0 - hand.busy * hold) * (1.0 - smooth_step(u_now.min(1.0 - u_now) * 6.0));
    let mut wrist = [0.0f32; 3];
    if !f.empty && f.known_pose {
        let moving = motion.speed.min(1.0).max(0.0);
        let ground = (1.0 - motion.swim.max(motion.crawl).max(motion.climb)).clamp(0.0, 1.0) * quiet;
        // Walking into running, stopping, a swing starting: each weight follows its target
        // like a damped spring, so no change of state arrives as a kink.
        let want = [
            gl[g::IDLE] * profile[p::IDLE] * overall * quiet,
            moving * (1.0 - motion.sprint.clamp(0.0, 1.0)) * gl[g::WALK] * profile[p::WALK] * overall * ground * gl[g::BOB],
            motion.sprint.clamp(0.0, 1.0) * moving * gl[g::SPRINT] * profile[p::SPRINT] * overall * ground * gl[g::BOB],
        ];
        if hand.seen {
            let omega = 12.0 * gl[g::TRANSITION].clamp(0.25, 3.0);
            let steps = (dt * 120.0).ceil().max(1.0);
            let h = dt / steps;
            for _ in 0..steps as u32 {
                for i in 0..3 {
                    let a = omega * omega * (want[i] - hand.weights[i]) - 2.0 * omega * hand.weight_speed[i];
                    hand.weight_speed[i] += a * h;
                    hand.weights[i] = (hand.weights[i] + hand.weight_speed[i] * h).clamp(0.0, 4.0);
                }
            }
        } else {
            (hand.weights, hand.weight_speed) = (want, [0.0; 3]);
        }
        let g = gait::gait(f.category, f.kind, Pace {
            time: m.time + f.hand as f32 * 3.1,
            stride: motion.stride + if f.left { PI } else { 0.0 },
            idle: hand.weights[0],
            walk: hand.weights[1],
            run: hand.weights[2],
        });
        add([s * g.t[0], g.t[1], g.t[2]], [g.r[0], s * g.r[1], s * g.r[2]]);
        wrist = [g.wrist[0], s * g.wrist[1], s * g.wrist[2]];
        // Riptide: the trident is driven out in front, point first, and spins on its shaft.
        if f.kind == Kind::Trident && motion.spin > 0.01 {
            let sp = motion.spin.clamp(0.0, 1.0) * gl[g::ACTIONS].min(1.5);
            add([s * -0.06 * sp, 0.14 * sp, -0.34 * sp], [-6.0 * sp, 0.0, 0.0]);
            wrist[0] -= 80.0 * sp;
            wrist[1] += s * (f.now * 3.0).fract() * 360.0 * sp;
        }
    }
    // Gliding sweeps the hands back.
    add([s * 0.10 * m.glide, -0.06 * m.glide, 0.14 * m.glide], [8.0 * m.glide, 0.0, s * -14.0 * m.glide]);

    // Smoothness puts the hands on a spring, so they carry weight and settle
    // with a small bounce; 0 follows the motion exactly.
    let smooth = gl[g::SMOOTH] * profile[p::SMOOTH];
    if dt == 0.0 || smooth <= 0.0 {
        (hand.motion_t, hand.motion_r) = (t, r);
        (hand.speed_t, hand.speed_r) = ([0.0; 3], [0.0; 3]);
    } else {
        let stiff = 700.0 - 520.0 * smooth.min(1.0);
        // Nearly critical: it settles without swinging past and back.
        let damp = 1.85 * stiff.sqrt();
        // Short steps keep it stable at any frame rate.
        let steps = (dt * 120.0).ceil().max(1.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            for i in 0..3 {
                hand.speed_t[i] += ((t[i] - hand.motion_t[i]) * stiff - hand.speed_t[i] * damp) * h;
                hand.speed_r[i] += ((r[i] - hand.motion_r[i]) * stiff - hand.speed_r[i] * damp) * h;
                hand.motion_t[i] += hand.speed_t[i] * h;
                hand.motion_r[i] += hand.speed_r[i] * h;
            }
        }
    }
    let (mut t, mut r) = (hand.motion_t, hand.motion_r);

    // Switching and hanging items follow the game's own timing, unsmoothed.
    if !f.empty {
        let (st, sr) = switch_motion(f, shown, gl[g::SWITCH]);
        // The game drops the hand by its own equip value; this makes up the difference.
        t[1] -= 0.6 * (f.lower + shown - f.equip);
        for i in 0..3 {
            t[i] += st[i];
            r[i] += sr[i];
        }
    }

    // A lantern swings under the fist like a weight; the arm stays still.
    if f.kind == Kind::Hanging && !f.empty {
        let want = rig::pendulum(f.left, &m);
        let steps = (dt * 120.0).ceil().max(1.0);
        for _ in 0..steps as u32 {
            for i in 0..2 {
                hand.sway_speed[i] += ((want[i] - hand.sway[i]) * 45.0 - hand.sway_speed[i] * 3.5) * (dt / steps);
                hand.sway[i] = (hand.sway[i] + hand.sway_speed[i] * (dt / steps)).clamp(-35.0, 35.0);
            }
        }
        let k = strength.idle.min(1.5) * (1.0 - hand.busy);
        wrist[0] += hand.sway[0] * k;
        wrist[2] += hand.sway[1] * k;
    }

    // Where the user put this hand: item and arm together.
    let offset = [place[0], place[1], -place[2]];
    let turn = [place[3], place[4], place[5]];
    for i in 0..3 {
        t[i] += offset[i];
        r[i] += turn[i];
    }
    let u = hand.swing(f.now, swing_speed);
    // The other hand pulls back as the main one strikes.
    if f.hand == 1 && !f.empty && f.used == Use::None {
        let pull = (f.other_swing * PI).sin() * gl[g::ACTIONS];
        t[1] -= 0.04 * pull;
        t[2] += 0.09 * pull;
        r[2] += s * 6.0 * pull;
    }
    let custom = f.known_pose && !f.empty && f.used == Use::None;
    // A custom swing shudders as it lands.
    if custom && style != 0 && style != 7 {
        // A spear is precise: it only shivers a little.
        let shake = if f.kind == Kind::Spear { 0.3 } else { 1.0 };
        t[1] += impact(u) * 0.026 * gl[g::ACTIONS] * shake;
        r[2] += s * impact(u) * 2.5 * gl[g::ACTIONS] * shake;
    }
    let arms = gl[g::ARMS] > 0.5;
    // (A blocking shield keeps the game's own pose, so this eases away rather than cutting off.)
    if arms && !f.empty && matches!(f.used, Use::None | Use::Charged | Use::Bow { .. } | Use::Block) {
        let up = rig::hold_offset(f.left, f.kind);
        for i in 0..3 {
            // In use, the item goes back to the game's own aim.
            t[i] += up[i] * (1.0 - hand.busy);
        }
    }

    // Bring loading and aiming where the hands can be seen: a drawn bow a
    // little further from the eye, a crossbow up from the bottom edge.
    let aim = match f.used {
        _ if f.empty || !arms => [0.0; 3],
        Use::Bow { ticks } => {
            let k = smooth_step(ticks / 6.0);
            [s * -0.10 * k, -0.02 * k, -0.22 * k]
        }
        Use::Crossbow { ticks } => {
            let k = smooth_step(ticks / 4.0);
            [s * -0.06 * k, 0.17 * k, -0.08 * k]
        }
        Use::Charged => [0.0, 0.08, 0.0],
        // Drawn back lower down, so the shaft and the fist stay on the screen.
        // (A thrown trident's aim eases away below, so letting go does not jump.)
        _ => [0.0; 3],
    };
    for i in 0..3 {
        t[i] += aim[i];
    }
    if f.kind == Kind::Trident && !f.empty && arms {
        // Drawn back lower down, so the shaft and the fist stay on the screen.
        let k = hand.aim;
        t[0] += s * 0.02 * k;
        t[1] += -0.30 * k;
        t[2] += 0.08 * k;
    }

    if f.kind == Kind::Spear && !f.empty {
        return spear(cfg, hand, f, motion, (t, r, wrist), u);
    }

    // The grip point is what everything turns and grows about.
    let grip = f.grip;
    let base = [s * 0.56, -0.52 - f.equip * 0.6, -0.72];
    // A held use carries the item elsewhere (to the mouth), so turn it where it is:
    // turning about the resting grip would swing it off the screen.
    let pivot = if f.empty {
        base
    } else if matches!(f.used, Use::None | Use::Charged) {
        [base[0] + s * grip[0], base[1] + grip[1], base[2] + grip[2]]
    } else {
        Affine::from_ops(&rig::item_anchor(f.left, f.equip, f.attack, f.used)).point([s * grip[0], grip[1], grip[2]])
    };
    let hand_scale = gl[g::HAND_SCALE] * place[6];
    let mut o = Ops::default();
    o.push(Op::T(t))
        .push(Op::T(pivot))
        .push(Op::Rx(r[0]))
        .push(Op::Ry(r[1]))
        .push(Op::Rz(r[2]))
        .push(Op::S([hand_scale; 3]))
        .push(Op::T([-pivot[0], -pivot[1], -pivot[2]]));
    let placed = Affine::from_ops(&o);

    // Replace the game's swing with the profile's, when its pose is the plain one.
    let vanilla = if f.empty {
        Affine::from_ops(&rig::bare_arm(f.left, f.equip, f.attack))
    } else {
        Affine::from_ops(&rig::item_anchor(f.left, f.equip, f.attack, f.used))
    };
    let mut core = vanilla;
    // The forearm turns half as far as the item, or a chop throws it across the view.
    let mut arm_core = vanilla;
    if custom {
        let angle = gl[g::SWING_ANGLE] * profile[p::ANGLE];
        let half;
        if style == 0 {
            core = game_swing(f.left, f.equip, u, angle);
            half = game_swing(f.left, f.equip, u, angle * 0.5);
        } else {
            let list: &[moves::Move] = if style == 6 && f.category == Category::Trident {
                &moves::LUNGE
            } else {
                moves::moves(style)
            };
            // Digging repeats one stroke; fighting runs through the combo.
            let step = if f.breaking && style != 1 { 0 } else { hand.step as usize };
            hand.pose = if hand.swing_at.is_some() {
                moves::sample(&list[step % list.len()], hand.from, u)
            } else {
                moves::REST
            };
            core = swing_anchor(f.left, f.equip, hand.pose, angle, grip);
            half = swing_anchor(f.left, f.equip, hand.pose, angle * 0.5, grip);
        }
        let at = [s * grip[0], grip[1], grip[2]];
        let (held, loose) = (core.point(at), half.point(at));
        arm_core = half;
        // Moved so the hand stays where the grip is.
        arm_core.t = std::array::from_fn(|i| arm_core.t[i] + held[i] - loose[i]);
    }

    // The category's settings move the item alone; the arm has its own. Both
    // turn and grow about the grip, wherever the swing has taken it.
    let grip_now = core.point([s * grip[0], grip[1], grip[2]]);
    let adjust = |v: &[f32; 7]| {
        let mut o = Ops::default();
        o.push(Op::T([v[0], v[1], -v[2]]))
            .push(Op::T(grip_now))
            .push(Op::Rx(v[3]))
            .push(Op::Ry(v[4]))
            .push(Op::Rz(v[5]))
            .push(Op::S([v[6]; 3]))
            .push(Op::T([-grip_now[0], -grip_now[1], -grip_now[2]]));
        Affine::from_ops(&o)
    };
    // Bare hands: the game draws its own swing, so replace it with a punch.
    if f.empty && f.hand == 0 && f.known_pose {
        // Every second punch belongs to the other fist: this one draws back.
        hand.pose = if hand.swing_at.is_none() {
            moves::REST
        } else if hand.step % 2 == 0 || gl[g::ARMS] <= 0.5 || motion.swim.max(motion.crawl).max(motion.climb) > 0.05 {
            moves::sample(&moves::PUNCH[(hand.step / 2) as usize % 2], hand.from, u)
        } else {
            let pull = (u * PI).sin();
            ([0.08 * pull, -0.08 * pull, 0.10 * pull], [0.0, -8.0 * pull, -6.0 * pull])
        };
        let k = gl[g::SWING_ANGLE];
        let (pt, pr) = hand.pose;
        core = punched(f.left, f.equip, ([pt[0] * k, pt[1] * k, pt[2] * k], pr));
    }
    let swapped = if f.empty && f.hand != 0 { Affine::IDENTITY } else { core.then(vanilla.inverse()) };
    let item = if f.empty {
        placed
    } else {
        placed.then(adjust(&std::array::from_fn(|i| profile[i])))
    };
    // The wrist turns the item in the fist; the arm stays.
    let mut turn_item = Ops::default();
    turn_item
        .push(Op::T(grip_now))
        .push(Op::Rx(wrist[0]))
        .push(Op::Ry(wrist[1]))
        .push(Op::Rz(wrist[2]))
        .push(Op::T([-grip_now[0], -grip_now[1], -grip_now[2]]));
    let turned = if f.empty { item } else { item.then(Affine::from_ops(&turn_item)) };
    let (translation, rotation, scale) = turned.then(swapped).parts();

    // A drawn bow comes close to the eye, where a full arm would fill the view.
    let slim = match f.used {
        Use::Bow { .. } => 0.6,
        Use::Crossbow { .. } | Use::Charged => 0.75,
        _ => 1.0,
    };
    let size = [gl[g::ARM_X] * slim, gl[g::ARM_Y], gl[g::ARM_Z] * slim];
    // While an item is in use the game turns it every which way, so the arm does
    // not turn with it: it reaches up from below to wherever the handle now is.
    let held_at = rig::use_point(f.left, f.equip, f.attack, f.used, [s * grip[0], grip[1], grip[2]]);
    // A thrown trident is left to the game's own pose: no arm of ours is placed under it.
    let arm = (arms && !f.empty && f.known_pose && !matches!(f.used, Use::Trident { .. })).then(|| {
        let aimed = matches!(f.used, Use::Eat { .. } | Use::Bow { .. } | Use::Crossbow { .. } | Use::Charged | Use::Trident { .. });
        let core = if aimed { Affine::IDENTITY } else { arm_core };
        let (t, r, k) = placed.then(adjust(&cfg.arms[f.hand])).then(core).parts();
        let mut list = Ops::default();
        list.push(Op::T(t))
            .push(Op::Rx(r[0]))
            .push(Op::Ry(r[1]))
            .push(Op::Rz(r[2]))
            .push(Op::S([k; 3]));
        let shape = if aimed {
            let (yaw, pitch) = match f.used {
                Use::Bow { .. } => (24.0, -46.0),
                Use::Crossbow { .. } | Use::Charged => (26.0, -18.0),
                // Raised to the shoulder, ready to throw.
                Use::Trident { .. } => (18.0, -30.0),
                _ => (32.0, -48.0),
            };
            rig::arm_angled(f.left, held_at, yaw, pitch)
        } else {
            rig::holding_arm(f.left, f.kind, grip)
        };
        list.extend(&rig::sized(&shape, size));
        list
    });

    // The free hand: on the bowstring, loading a crossbow, or under a loaded one.
    let loaded = f.used == Use::Charged && f.hand == 0;
    hand.support = if loaded { hand.support + (1.0 - hand.support) * toward(9.0) } else { 0.0 };
    // A point of the item, given as a pixel of the vanilla picture, moved with
    // the handle so that a pack's own model keeps the hands together.
    let on_item = |pixel: V, used: Use| {
        let plain = rig::grip(f.kind);
        let local = [s * (grip[0] + pixel[0] - plain[0]), grip[1] + pixel[1] - plain[1], grip[2] + pixel[2] - plain[2]];
        placed.then(adjust(&std::array::from_fn(|i| profile[i]))).point(rig::use_point(f.left, f.equip, f.attack, used, local))
    };
    // The string hand is closest to the eye, so it is drawn finest.
    let fine = [size[0] * 0.75, size[1], size[2] * 0.75];
    let free = |at: V, yaw: f32, pitch: f32| Some(rig::sized(&rig::arm_angled(!f.left, at, yaw, pitch), fine));
    let other = match f.used {
        _ if !arms || f.empty => None,
        Use::Bow { ticks } => {
            let pull = (ticks / 20.0).min(1.0);
            let nock = rig::flat_point(8.0 + 4.5 * pull, 7.0 - 3.5 * pull);
            free(on_item(nock, f.used), 42.0, -58.0)
        }
        Use::Crossbow { ticks } => {
            let q = (ticks / f.charge.max(1.0)).clamp(0.0, 1.0);
            let reach = smooth_step(q / 0.2);
            let pull = smooth_step((q - 0.2) / 0.65);
            let string = rig::crossbow_point(8.5 + 3.0 * pull, 7.5 - 3.0 * pull);
            let mut at = on_item(string, f.used);
            // Comes in from off the screen to take the string, lets go on the click.
            let off = (1.0 - reach) + smooth_step((q - 0.92) / 0.08) * 0.25;
            at[0] -= s * 0.22 * off;
            at[1] -= 0.30 * off;
            free(at, 66.0, -30.0)
        }
        Use::Charged if loaded => {
            let mut at = on_item(rig::crossbow_point(7.0, 8.5), Use::Charged);
            at[1] -= 0.06 + 0.5 * (1.0 - hand.support);
            free(at, 62.0, -24.0)
        }
        _ => None,
    };
    Out { translation, rotation, scale, arm, other, item: None }
}

/// A spear's stance, thrust and charge. The game's own spear poses are not
/// used: the whole item is placed here and drawn by the mod.
///
/// The model stands upright. The fist is a quarter of the way up the shaft;
/// the point is tipped forward from the vertical by `tilt` and turned in by `turn`.
fn spear(cfg: &Config, hand: &mut HandState, f: &Frame, motion: &Motion, (t, r, wrist): (V, V, V), u: f32) -> Out {
    let gl = &cfg.global;
    let profile = &cfg.profiles[f.category as usize];
    let s = if f.left { -1.0 } else { 1.0 };
    let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
    let overall = gl[g::INTENSITY] * profile[p::INTENSITY] * [gl[g::MAIN_AMOUNT], gl[g::OFF_AMOUNT]][f.hand.min(1)];
    let tempo = [gl[g::MAIN_SPEED], gl[g::OFF_SPEED]][f.hand.min(1)];
    let time = f.now * gl[g::SPEED] * tempo * profile[p::TEMPO];
    // Where the fist is (right hand), how far the point is tipped forward, how far turned in.
    let mut at = [0.50, -0.46, -0.70];
    let (mut tilt, mut turn) = (62.0, 10.0);
    let mut toward = |pose: V, forward: f32, yaw: f32, k: f32| {
        for i in 0..3 {
            at[i] = mix(at[i], pose[i], k);
        }
        tilt = mix(tilt, forward, k);
        turn = mix(turn, yaw, k);
    };
    // How much of each way of moving is in the hand: the same springs as every other item,
    // so walking into running and stopping never arrive as a kink.
    let [idle_w, walk_w, run_w] = hand.weights;
    let run = (run_w / (gl[g::SPRINT] * profile[p::SPRINT] * overall * gl[g::BOB]).max(1e-3)).clamp(0.0, 1.0);
    // Running: couched low, the point nearly level.
    toward([0.48, -0.50, -0.66], 76.0, 6.0, run);
    // Charging: levelled at the crosshair, drawn back as the charge builds.
    let charge = match f.used {
        Use::Spear { ticks } => smooth_step(ticks / 8.0),
        _ => 0.0,
    };
    toward([0.40, -0.32, -0.60 + 0.16 * charge], 86.0, 7.0, hand.busy);
    // The thrust: a draw back, then straight out along the shaft.
    // A thrust begun before the last one finished carries on from where that was.
    let fresh = thrust(u) * gl[g::SWING_ANGLE] * profile[p::ANGLE];
    let jab = if hand.swing_at.is_some() && u < 1.0 { fresh + hand.jab_from * (1.0 - smooth_step(u / 0.35)) } else { 0.0 };
    hand.last_jab = jab;
    toward([0.34, -0.34, -0.70], 84.0, 9.0, smooth_step(jab));
    at[0] -= 0.05 * jab;
    at[2] -= 0.46 * jab;
    tilt += 6.0 * (-jab).max(0.0);
    // Let go of a charge: a lunge.
    if let Some((Act::Lunge, at_)) = hand.act {
        let k = (f.now - at_) / Act::Lunge.seconds();
        if (0.0..1.0).contains(&k) {
            let kick = (k * PI).sin() * (1.0 - k) * 2.4;
            at[2] -= 0.55 * kick * gl[g::ACTIONS];
            at[1] += 0.03 * kick * gl[g::ACTIONS];
            tilt += 5.0 * kick;
        }
    }
    // Life: a quick light breath, a rock with each step, a lean into each stride.
    let still = (1.0 - hand.busy) * (1.0 - jab.abs().min(1.0));
    let (idle, walking, running) = (idle_w * still, walk_w * still, run_w * still);
    let stride = motion.stride + if f.left { PI } else { 0.0 };
    at[1] += (time * 1.7).sin() * 0.007 * idle + (stride * 2.0).cos() * 0.014 * walking + (stride * 2.0).cos().abs() * 0.016 * running;
    // Springy, ready to jab: the point works forward and back with each step.
    at[2] += (stride * 2.0).cos() * 0.012 * walking;
    // Agile: now and then a quick flick of the point, a twirl of the wrist, back to rest.
    let (flick, u_f) = gait::fidget(time, 8.0, 1.2);
    let flick = flick * idle.min(1.0) * still;
    tilt += (u_f * std::f32::consts::TAU).sin() * 16.0 * flick;
    turn += (u_f * std::f32::consts::TAU).cos() * 9.0 * flick;
    at[1] += 0.018 * flick;
    tilt += (time * 1.1).sin() * 1.8 * idle + stride.sin() * 3.0 * walking + stride.sin() * 3.5 * running;
    turn += (time * 0.8).cos() * 1.4 * idle + stride.cos() * 2.2 * walking + stride.cos() * 2.6 * running;
    at[0] += s * stride.sin() * 0.012 * walking;
    at[2] += stride.sin() * -0.035 * running;
    // Heavy to turn: the point trails the look.
    let look = gl[g::LOOK] * overall * (1.0 - hand.busy);
    tilt -= motion.lag[1].clamp(-30.0, 30.0) * 0.35 * look;
    turn -= motion.lag[0].clamp(-30.0, 30.0) * 0.45 * look;
    // Poses of the body.
    at[1] -= 0.05 * motion.sneak - motion.lift.clamp(-1.0, 1.0) * 0.07 * gl[g::JUMP];
    at[1] -= 0.6 * (f.equip + f.lower).clamp(0.0, 1.0);
    // A spear drawn from the hip: point swung up and out as it comes.
    let draw = (f.equip + f.lower).clamp(0.0, 1.0) * gl[g::SWITCH];
    tilt -= 40.0 * draw;
    turn += 25.0 * draw;
    // Gliding sweeps the hand back and lays the point flat.
    at[2] += 0.10 * motion.glide;
    tilt += 10.0 * motion.glide;

    let at = [s * at[0], at[1], at[2]];
    let grip = [s * f.grip[0], f.grip[1], f.grip[2]];
    let mut core = Ops::default();
    core.push(Op::T(at))
        .push(Op::Ry(s * turn))
        .push(Op::Rx(-tilt))
        .push(Op::T([-grip[0], -grip[1], -grip[2]]));
    // Turns and grows about the fist.
    let about_fist = |t: V, r: V, k: f32| {
        let mut o = Ops::default();
        o.push(Op::T(t))
            .push(Op::T(at))
            .push(Op::Rx(r[0]))
            .push(Op::Ry(r[1]))
            .push(Op::Rz(r[2]))
            .push(Op::S([k; 3]))
            .push(Op::T([-at[0], -at[1], -at[2]]));
        Affine::from_ops(&o)
    };
    let adjust = |v: &[f32]| about_fist([v[0], v[1], -v[2]], [v[3], v[4], v[5]], v[6]);
    let placed = about_fist(t, r, gl[g::HAND_SCALE] * cfg.hands[f.hand][6]);
    let steps = |a: Affine| {
        let (t, r, k) = a.parts();
        let mut o = rig::pose_ops(t, r);
        o.push(Op::S([k; 3]));
        o
    };
    let item = steps(placed.then(adjust(&profile[..7])).then(about_fist([0.0; 3], wrist, 1.0)).then(Affine::from_ops(&core)));
    let arm = (gl[g::ARMS] > 0.5).then(|| {
        let mut list = steps(placed.then(adjust(&cfg.arms[f.hand])));
        list.extend(&rig::sized(&rig::arm_angled(f.left, at, 36.0, -54.0), [gl[g::ARM_X], gl[g::ARM_Y], gl[g::ARM_Z]]));
        list
    });
    // If the item cannot be drawn here, the game's own goes where the hand is.
    let (translation, rotation, scale) = placed.parts();
    Out { translation, rotation, scale, arm, other: None, item: Some(item) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Frame {
        Frame {
            now: 1.0,
            left: false,
            hand: 0,
            category: Category::Other,
            kind: Kind::Generic,
            used: Use::None,
            known_pose: true,
            attack: 0.0,
            equip: 0.0,
            item: 1,
            empty: false,
            charged: false,
            breaking: false,
            rod: None,
            poke: false,
            lower: 0.0,
            other_swing: 0.0,
            grip: rig::grip(Kind::Generic),
            charge: 25.0,
        }
    }

    fn still() -> Config {
        let mut c = Config::default();
        for i in [g::IDLE, g::WALK, g::SPRINT, g::LOOK, g::JUMP, g::SWITCH] {
            c.global[i] = 0.0;
        }
        c.global[g::ARMS] = 0.0;
        c
    }

    #[test]
    fn with_everything_off_the_game_pose_is_untouched() {
        let mut cfg = still();
        cfg.profiles[Category::Other as usize][p::STYLE] = 0.0;
        for attack in [0.0, 0.3, 0.8] {
            let mut h = HandState::default();
            let mut f = frame();
            compose(&cfg, &mut h, &f, &Motion::default());
            // Game style at normal speed: the mod's clock matches the game's.
            f.attack = 0.01;
            compose(&cfg, &mut h, &f, &Motion::default());
            f.now += attack * SWING_SECONDS;
            f.attack = if attack == 0.0 { 0.01 } else { attack };
            let out = compose(&cfg, &mut h, &f, &Motion::default());
            if attack > 0.0 {
                assert!(out.translation.iter().all(|v| v.abs() < 0.02), "{:?}", out.translation);
                assert!(out.rotation.iter().all(|v| v.abs() < 2.0), "{:?}", out.rotation);
                assert!((out.scale - 1.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn resting_poses_match_the_game() {
        let rest = game_swing(false, 0.0, 0.0, 1.0);
        for a in [swing_anchor(false, 0.0, moves::REST, 1.0, [0.07, -0.13, 0.11]), game_swing(false, 0.0, 1.0, 1.0)] {
            for p in [[0.0; 3], [0.2, 0.3, 0.1]] {
                let (x, y) = (a.point(p), rest.point(p));
                assert!((0..3).all(|i| (x[i] - y[i]).abs() < 1e-3), "{x:?} {y:?}");
            }
        }
    }

    fn hit(h: &mut HandState, f: &mut Frame, now: f32) {
        (f.now, f.poke) = (now, true);
        h.observe(f, 1.0, MOVE_SECONDS, true);
        f.poke = false;
    }

    #[test]
    fn quick_blows_chain_and_a_pause_starts_again() {
        let (mut h, mut f) = (HandState::default(), frame());
        hit(&mut h, &mut f, 1.0);
        hit(&mut h, &mut f, 1.05);
        assert_eq!(h.step, 0, "too early to take over");
        hit(&mut h, &mut f, 1.3);
        assert_eq!(h.step, 1);
        hit(&mut h, &mut f, 1.7);
        assert_eq!(h.step, 2);
        hit(&mut h, &mut f, 4.0);
        assert_eq!(h.step, 0);
    }

    #[test]
    fn every_second_bare_punch_uses_the_other_fist() {
        let cfg = still();
        let (mut h, mut f) = (HandState::default(), frame());
        f.empty = true;
        let at = |h: &mut HandState, f: &mut Frame, now: f32, poke: bool| {
            (f.now, f.poke) = (now, poke);
            compose(&cfg, h, f, &Motion::default());
        };
        at(&mut h, &mut f, 1.0, true);
        assert!(off_fist(&cfg, &h, 1.1, true).is_none());
        at(&mut h, &mut f, 1.3, true);
        assert!(off_fist(&cfg, &h, 1.4, true).is_some());
        assert!(off_fist(&cfg, &h, 2.5, true).is_none());
        f.empty = false;
        at(&mut h, &mut f, 1.45, false);
        f.item = 2;
        at(&mut h, &mut f, 1.5, false);
        assert!(off_fist(&cfg, &h, 1.55, true).is_none());
    }

    /// Walk, sprint, jump, land, sneak and stop, with the ramps the game's own
    /// movement tracking produces: no pose may jump from one frame to the next.
    #[test]
    fn changing_between_movements_never_snaps() {
        let cfg = Config::default();
        let ramp = |t: f32, from: f32, secs: f32| ((t - from) / secs).clamp(0.0, 1.0);
        let ease = |x: f32| x * x * (3.0 - 2.0 * x);
        for (c, kind) in [(Category::Sword, Kind::Sword), (Category::Bow, Kind::Bow), (Category::Block, Kind::Hanging),
            (Category::Spear, Kind::Spear), (Category::Trident, Kind::Trident), (Category::Food, Kind::Food), (Category::Shield, Kind::Shield),
            (Category::Rod, Kind::Rod)] {
            for left in [false, true] {
                let mut h = HandState::default();
                let mut f = frame();
                (f.category, f.kind, f.left, f.hand) = (c, kind, left, left as usize);
                // A snap is a sudden change of speed; a flourish is fast but smooth.
                let mut last_points: Option<[V; 2]> = None;
                let mut last_step: Option<[V; 2]> = None;
                let mut stride = 0.0f32;
                for i in 0..720 {
                    let t = i as f32 / 60.0;
                    f.now = t;
                    // 0.5 s idle, walk 1-3 s, sprint 3-5 s, a jump at 4 s, sneak 6-8 s, stop.
                    let walk = ease(ramp(t, 0.5, 0.4)) * (1.0 - ease(ramp(t, 8.0, 0.4)));
                    let sprint = ease(ramp(t, 3.0, 0.4)) * (1.0 - ease(ramp(t, 5.0, 0.4)));
                    let jump = if (4.0..4.6).contains(&t) { ((t - 4.0) / 0.6 * std::f32::consts::PI).sin() } else { 0.0 };
                    let sneak = ease(ramp(t, 6.0, 0.3)) * (1.0 - ease(ramp(t, 8.0, 0.3)));
                    stride += (walk * (1.0 + 0.3 * sprint)) * 11.0 / 60.0;
                    let m = Motion { speed: walk * (1.0 + 0.3 * sprint), sprint, stride, lift: jump * 0.4, sneak, time: t, ..Motion::default() };
                    let out = compose(&cfg, &mut h, &f, &m);
                    // Follow two points on the item (not the pose's own numbers, which swing
                    // widely for a plain spin): a snap is a sudden change of their speed.
                    let mut ops = rig::pose_ops(out.translation, out.rotation);
                    ops.push(Op::S([out.scale; 3]));
                    let at = Affine::from_ops(&ops);
                    let points = [at.point([0.15, 0.15, 0.15]), at.point([-0.15, 0.1, -0.2])];
                    if let Some(before) = &last_points {
                        let step = [0, 1].map(|k| [0, 1, 2].map(|a| points[k][a] - before[k][a]));
                        if let Some(older) = &last_step {
                            for k in 0..2 {
                                for a in 0..3 {
                                    assert!((step[k][a] - older[k][a]).abs() < 0.012, "{c:?} {kind:?} left {left} t={t:.2} point {k} axis {a}: moved {:?} then {:?}", older[k], step[k]);
                                }
                            }
                        }
                        last_step = Some(step);
                    }
                    last_points = Some(points);
                }
            }
        }
    }

    #[test]
    fn a_mirrored_placement_is_the_true_reflection() {
        use crate::config::mirrored;
        // The same steps `compose` takes to place a hand: shift, then turn and grow about the grip.
        let place = |v: &[f32; 7], grip: V| {
            let mut o = Ops::default();
            o.push(Op::T([v[0], v[1], -v[2]]))
                .push(Op::T(grip))
                .push(Op::Rx(v[3]))
                .push(Op::Ry(v[4]))
                .push(Op::Rz(v[5]))
                .push(Op::S([v[6]; 3]))
                .push(Op::T([-grip[0], -grip[1], -grip[2]]));
            Affine::from_ops(&o)
        };
        let v = [0.17, -0.08, 0.21, 23.0, 41.0, -33.0, 1.25];
        let (grip, point) = ([0.3, -0.2, -0.1], [0.11, 0.4, -0.35]);
        let flip = |p: V| [-p[0], p[1], p[2]];
        let there = place(&v, grip).point(point);
        let back = place(&mirrored(&v), flip(grip)).point(flip(point));
        for i in 0..3 {
            assert!((flip(there)[i] - back[i]).abs() < 1e-5, "axis {i}: {there:?} vs {back:?}");
        }
    }

    #[test]
    fn walking_and_running_stay_gentle() {
        // Quiet carries: small rocks, never a quick wobble.
        for c in crate::config::CATEGORIES {
            for run in [0.0, 1.0] {
                let mut last: Option<gait::Gait> = None;
                for i in 0..400 {
                    let p = gait::Pace { time: 0.4, stride: i as f32 * 0.05, idle: 0.0, walk: 1.0 - run, run };
                    let g = gait::gait(c.0, Kind::Generic, p);
                    assert!(g.wrist.iter().all(|w| w.abs() < 50.0));
                    if let Some(l) = last {
                        for a in 0..3 {
                            assert!((g.wrist[a] - l.wrist[a]).abs() < 1.2, "{:?} run {run}", c.0);
                            assert!((g.t[a] - l.t[a]).abs() < 0.006, "{:?} run {run}", c.0);
                        }
                    }
                    last = Some(g);
                }
            }
        }
    }

    #[test]
    fn the_hand_stays_on_the_grip_through_a_swing() {
        let mut cfg = still();
        cfg.global[g::ARMS] = 1.0;
        cfg.global[g::SMOOTH] = 0.0;
        let mut h = HandState::default();
        let mut f = frame();
        (f.category, f.kind, f.poke, f.grip) = (Category::Pickaxe, Kind::Tool, true, rig::grip(Kind::Tool));
        compose(&cfg, &mut h, &f, &Motion::default());
        f.poke = false;
        let grip = rig::grip(Kind::Tool);
        let mut held = Ops::default();
        held.extend(&rig::holding_arm(false, Kind::Tool, rig::grip(Kind::Tool)));
        let hand_at_rest = Affine::from_ops(&held);
        for step in 1..6 {
            f.now = 1.0 + step as f32 * 0.05;
            let out = compose(&cfg, &mut h, &f, &Motion::default());
            let mut item = rig::pose_ops(out.translation, out.rotation);
            item.extend(&rig::item_anchor(false, 0.0, 0.0, Use::None));
            let want = Affine::from_ops(&item).point(grip);
            let arm = Affine::from_ops(&out.arm.expect("arm"));
            let got = arm.then(hand_at_rest.inverse()).point(grip);
            assert!((0..3).all(|i| (want[i] - got[i]).abs() < 0.06), "step {step}: {want:?} {got:?}");
        }
    }

    #[test]
    fn drinking_tips_the_bottle_without_moving_the_grip() {
        let mut cfg = still();
        cfg.global[g::SMOOTH] = 0.0;
        let grip = rig::grip(Kind::Food);
        let at = |used: Use, category: Category| {
            let mut h = HandState::default();
            let mut f = frame();
            (f.category, f.kind, f.used, f.grip) = (category, Kind::Food, used, rig::grip(Kind::Food));
            let out = compose(&cfg, &mut h, &f, &Motion::default());
            let mut item = rig::pose_ops(out.translation, out.rotation);
            item.extend(&rig::item_anchor(false, 0.0, 0.0, used));
            Affine::from_ops(&item).point(grip)
        };
        let drink = Use::Eat { time: 8.0, duration: 32.0 };
        let (potion, plain) = (at(drink, Category::Potion), at(drink, Category::Other));
        assert!(potion[1] >= plain[1] && (potion[0] - plain[0]).abs() < 0.03, "{potion:?} {plain:?}");
    }

    #[test]
    fn item_settings_leave_the_arm_alone_and_arm_settings_leave_the_item() {
        let pose = |cfg: &Config| {
            let mut h = HandState::default();
            let mut f = frame();
            (f.category, f.kind, f.grip) = (Category::Sword, Kind::Sword, rig::grip(Kind::Sword));
            let out = compose(cfg, &mut h, &f, &Motion::default());
            let arm = Affine::from_ops(&out.arm.expect("arm")).point([0.0; 3]);
            (out.translation, out.rotation, arm)
        };
        let mut base = still();
        base.global[g::ARMS] = 1.0;
        let plain = pose(&base);
        let mut item = base.clone();
        item.profiles[Category::Sword as usize][0] = 0.3;
        item.profiles[Category::Sword as usize][4] = 40.0;
        let moved = pose(&item);
        assert!(moved.0 != plain.0 && moved.1 != plain.1);
        assert!((0..3).all(|i| (moved.2[i] - plain.2[i]).abs() < 1e-4));
        let mut arm = base.clone();
        arm.arms[0][1] = 0.2;
        let moved = pose(&arm);
        assert!((moved.2[1] - plain.2[1] - 0.2).abs() < 1e-3);
        assert!((0..3).all(|i| (moved.0[i] - plain.0[i]).abs() < 1e-4));
    }

    #[test]
    fn the_strike_starts_and_ends_at_rest_without_jumps() {
        let mut last = strike(0.0);
        for i in 1..=1000 {
            let v = strike(i as f32 / 1000.0);
            assert!((v - last).abs() < 0.02, "jump at {i}");
            last = v;
        }
        assert!(strike(0.0).abs() < 1e-5 && last.abs() < 1e-5);
    }

    #[test]
    fn a_slowed_swing_is_not_restarted_part_way() {
        let mut h = HandState::default();
        let mut f = frame();
        h.observe(&f, 0.5, SWING_SECONDS, true);
        f.attack = 0.2;
        f.now = 2.0;
        h.observe(&f, 0.5, SWING_SECONDS, true);
        f.attack = 0.0;
        f.now = 2.3;
        h.observe(&f, 0.5, SWING_SECONDS, true);
        f.attack = 0.1;
        f.now = 2.4;
        h.observe(&f, 0.5, SWING_SECONDS, true);
        assert!((h.swing(2.4, 0.5) - 2.0 / 3.0).abs() < 1e-3);
    }

    #[test]
    fn letting_go_of_a_bow_recoils() {
        let mut h = HandState::default();
        let mut f = frame();
        f.used = Use::Bow { ticks: 20.0 };
        h.observe(&f, 1.0, SWING_SECONDS, true);
        f.used = Use::None;
        f.now = 1.1;
        h.observe(&f, 1.0, SWING_SECONDS, true);
        assert_eq!(h.act, Some((Act::Release, 1.1)));
    }

    #[test]
    fn a_drawn_bow_has_its_hand_on_the_handle_and_one_on_the_string() {
        let mut cfg = still();
        cfg.global[g::ARMS] = 1.0;
        cfg.global[g::SMOOTH] = 0.0;
        for left in [false, true] {
            let (mut h, mut f) = (HandState::default(), frame());
            (f.category, f.kind, f.grip, f.left) = (Category::Bow, Kind::Bow, rig::grip(Kind::Bow), left);
            f.used = Use::Bow { ticks: 20.0 };
            let mut out = compose(&cfg, &mut h, &f, &Motion::default());
            for i in 1..60 {
                f.now = 1.0 + i as f32 / 30.0;
                out = compose(&cfg, &mut h, &f, &Motion::default());
            }
            let s = if left { -1.0 } else { 1.0 };
            // Where the handle is drawn: the mod's pose over the game's own.
            let want = Affine::from_ops(&rig::pose_ops(out.translation, out.rotation))
                .point(rig::use_point(left, 0.0, 0.0, f.used, [s * f.grip[0], f.grip[1], f.grip[2]]));
            // The hand end of the arm, a little short of the arm's far face.
            let hand_end = [s * -6.0 / 16.0, 11.0 / 16.0, 0.0];
            let got = Affine::from_ops(&out.arm.expect("bow arm")).point(hand_end);
            assert!((0..3).all(|i| (want[i] - got[i]).abs() < 0.03), "{left}: {want:?} {got:?}");
            assert!(out.other.is_some());
        }
    }

    #[test]
    fn a_second_hand_loads_the_crossbow_and_steadies_it() {
        let mut cfg = still();
        cfg.global[g::ARMS] = 1.0;
        let (mut h, mut f) = (HandState::default(), frame());
        (f.category, f.kind, f.grip) = (Category::Crossbow, Kind::Crossbow, rig::grip(Kind::Crossbow));
        assert!(compose(&cfg, &mut h, &f, &Motion::default()).other.is_none());
        for used in [Use::Crossbow { ticks: 2.0 }, Use::Crossbow { ticks: 20.0 }, Use::Charged] {
            f.used = used;
            f.charged = used == Use::Charged;
            f.now += 0.05;
            assert!(compose(&cfg, &mut h, &f, &Motion::default()).other.is_some(), "{used:?}");
        }
    }

    #[test]
    fn switching_items_does_not_fire_a_crossbow() {
        let mut h = HandState::default();
        let mut f = frame();
        f.charged = true;
        h.observe(&f, 1.0, SWING_SECONDS, true);
        f.charged = false;
        f.item = 2;
        h.observe(&f, 1.0, SWING_SECONDS, true);
        assert_eq!(h.act, None);
    }

    #[test]
    fn every_pose_stays_finite_and_on_screen() {
        let cfg = Config::preset(2);
        let uses = [Use::None, Use::Eat { time: 10.0, duration: 32.0 }, Use::Bow { ticks: 25.0 },
            Use::Crossbow { ticks: 10.0 }, Use::Block, Use::Trident { ticks: 12.0 },
            Use::Brush { remaining: 25.0, partial: 0.5 }, Use::Charged];
        for (c, ..) in crate::config::CATEGORIES {
            for used in uses {
                for left in [false, true] {
                    let mut h = HandState::default();
                    let mut f = frame();
                    (f.category, f.used, f.left) = (c, used, left);
                    let m = Motion { speed: 1.6, sprint: 1.0, stride: 1.0, lift: 0.5, ..Motion::default() };
                    compose(&cfg, &mut h, &f, &m);
                    f.now += 0.05;
                    f.attack = 0.5;
                    let out = compose(&cfg, &mut h, &f, &m);
                    assert!(out.translation.iter().all(|v| v.is_finite() && v.abs() < 4.0), "{c:?} {used:?} {:?}", out.translation);
                    assert!(out.rotation.iter().all(|v| v.is_finite()));
                }
            }
        }
    }

    /// Runs a hand for two seconds of steady walking and returns its last pose.
    fn walked(cfg: &Config, hand: usize, kind: (Category, Kind)) -> (V, V) {
        let mut h = HandState::default();
        let mut f = frame();
        (f.category, f.kind, f.hand, f.left) = (kind.0, kind.1, hand, hand == 1);
        let mut out = None;
        for i in 0..120 {
            f.now = i as f32 / 60.0;
            let m = Motion { speed: 1.0, stride: f.now * 11.0, time: f.now, ..Motion::default() };
            out = Some(compose(cfg, &mut h, &f, &m));
        }
        let o = out.unwrap();
        (o.translation, o.rotation)
    }

    fn differs(a: (V, V), b: (V, V)) -> bool {
        (0..3).any(|i| (a.0[i] - b.0[i]).abs() > 1e-4 || (a.1[i] - b.1[i]).abs() > 1e-3)
    }

    #[test]
    fn every_new_motion_setting_changes_the_pose() {
        let base = Config::default();
        let sword = (Category::Sword, Kind::Sword);
        let reference = [walked(&base, 0, sword), walked(&base, 1, sword)];
        for (index, to) in [(g::BOB, 0.0), (g::MAIN_AMOUNT, 0.0), (g::MAIN_SPEED, 1.4)] {
            let mut c = base.clone();
            c.global[index] = to;
            assert!(differs(walked(&c, 0, sword), reference[0]), "{} did nothing to the main hand", crate::config::GLOBAL[index].key);
        }
        for (index, to) in [(g::BOB, 0.0), (g::OFF_AMOUNT, 0.0), (g::OFF_SPEED, 1.4)] {
            let mut c = base.clone();
            c.global[index] = to;
            assert!(differs(walked(&c, 1, sword), reference[1]), "{} did nothing to the off hand", crate::config::GLOBAL[index].key);
        }
        let mut c = base.clone();
        c.profiles[Category::Sword as usize][p::TEMPO] = 1.4;
        assert!(differs(walked(&c, 0, sword), reference[0]), "tempo did nothing");
    }

    #[test]
    fn the_amount_and_tempo_of_one_hand_leave_the_other_alone() {
        let sword = (Category::Sword, Kind::Sword);
        let base = Config::default();
        let mut c = base.clone();
        c.global[g::MAIN_AMOUNT] = 0.0;
        c.global[g::MAIN_SPEED] = 1.5;
        assert!(!differs(walked(&c, 1, sword), walked(&base, 1, sword)));
    }

    /// The hand's height while the game lowers it from 0 to 1 and raises it again.
    fn equip_heights(cfg: &Config) -> Vec<f32> {
        let mut h = HandState::default();
        let mut f = frame();
        let mut heights = vec![];
        for i in 0..90 {
            f.now = i as f32 / 60.0;
            // The game: lowers over eight frames from frame 10, raises over eight from frame 40.
            f.equip = if i < 10 { 0.0 } else if i < 18 { (i - 10) as f32 / 8.0 } else if i < 40 { 1.0 } else if i < 48 { 1.0 - (i - 40) as f32 / 8.0 } else { 0.0 };
            let out = compose(cfg, &mut h, &f, &Motion { time: f.now, ..Motion::default() });
            heights.push(out.translation[1]);
        }
        heights
    }

    #[test]
    fn raise_and_lower_speed_change_the_travel_not_the_ends() {
        let base = still();
        let plain = equip_heights(&base);
        let mut quick = base.clone();
        quick.global[g::UNEQUIP_SPEED] = 3.0;
        quick.global[g::EQUIP_SPEED] = 3.0;
        let mut slow = base.clone();
        slow.global[g::EQUIP_SPEED] = 0.5;
        let (quick, slow) = (equip_heights(&quick), equip_heights(&slow));
        // Halfway down, the quick hand is lower; halfway up, the quick hand is higher.
        assert!(quick[13] < plain[13] - 0.02, "{} {}", quick[13], plain[13]);
        assert!(quick[44] > plain[44] + 0.02, "{} {}", quick[44], plain[44]);
        // A slow raise is still on its way when the game has finished.
        assert!(slow[48] < plain[48] - 0.02, "{} {}", slow[48], plain[48]);
        // Same place before, while lowered and long after.
        for i in [5, 25, 89] {
            assert!((quick[i] - plain[i]).abs() < 1e-4 && (slow[i] - plain[i]).abs() < 1e-4, "frame {i}");
        }
    }

    #[test]
    fn the_hand_never_jumps_while_raising_or_lowering() {
        let mut c = still();
        for (up, down) in [(0.4, 1.0), (3.0, 3.0), (1.0, 2.0), (0.4, 3.0)] {
            c.global[g::EQUIP_SPEED] = up;
            c.global[g::UNEQUIP_SPEED] = down;
            let heights = equip_heights(&c);
            for pair in heights.windows(2) {
                // 0.6 for the whole way in at least a sixth of a second is the fastest it may go.
                assert!((pair[1] - pair[0]).abs() < 0.6 / 3.0 + 0.02, "speeds {up} {down}: {} to {}", pair[0], pair[1]);
            }
        }
    }

    /// Two points on the item, to follow how it moves.
    fn probes(out: &Out) -> [V; 2] {
        // A spear is drawn by the mod itself: follow that, not the pose handed to the game.
        let ops = out.item.unwrap_or_else(|| {
            let mut ops = rig::pose_ops(out.translation, out.rotation);
            ops.push(Op::S([out.scale; 3]));
            ops
        });
        let at = Affine::from_ops(&ops);
        [at.point([0.15, 0.15, 0.15]), at.point([-0.15, 0.1, -0.2])]
    }

    fn held(category: Category, kind: Kind) -> Frame {
        Frame { category, kind, ..frame() }
    }

    /// Runs `frames` frames at 60 fps with `used` in the hand, from `start` seconds, and
    /// returns what each frame composed.
    fn play(cfg: &Config, h: &mut HandState, f: &mut Frame, m: &Motion, start: f32, frames: usize, used: Use) -> Vec<Out> {
        f.used = used;
        (0..frames)
            .map(|i| {
                f.now = start + i as f32 / 60.0;
                compose(cfg, h, f, &Motion { time: f.now, ..*m })
            })
            .collect()
    }

    #[test]
    fn the_spear_obeys_each_hands_amount_and_tempo_and_its_own_item_settings() {
        let spear = (Category::Spear, Kind::Spear);
        let base = Config::default();
        let reference = [walked(&base, 0, spear), walked(&base, 1, spear)];
        for (hand, index, to) in [(0, g::MAIN_AMOUNT, 0.0), (0, g::MAIN_SPEED, 1.4), (1, g::OFF_AMOUNT, 0.0), (1, g::OFF_SPEED, 0.6), (0, g::BOB, 0.0)] {
            let mut c = base.clone();
            c.global[index] = to;
            assert!(differs(walked(&c, hand, spear), reference[hand]), "{} did nothing to the spear", crate::config::GLOBAL[index].key);
        }
        let spear_slot = Category::Spear as usize;
        for (field, to) in [(p::TEMPO, 1.5), (p::INTENSITY, 0.2), (p::WALK, 0.0), (p::SMOOTH, 0.0)] {
            let mut c = base.clone();
            c.profiles[spear_slot][field] = to;
            assert!(differs(walked(&c, 0, spear), reference[0]), "{} did nothing to the spear", crate::config::PROFILE[field].key);
        }
        // Another category's settings leave it alone.
        let mut c = base.clone();
        c.profiles[Category::Trident as usize][p::INTENSITY] = 0.0;
        assert!(!differs(walked(&c, 0, spear), reference[0]));
    }

    #[test]
    fn every_per_item_motion_setting_changes_the_pose() {
        let base = Config::default();
        for (category, kind) in [(Category::Sword, Kind::Sword), (Category::Trident, Kind::Trident), (Category::Shield, Kind::Shield), (Category::Bow, Kind::Bow)] {
            let reference = walked(&base, 0, (category, kind));
            for (field, to) in [(p::IDLE, 0.0), (p::WALK, 0.0), (p::SPRINT, 0.0), (p::SMOOTH, 0.0), (p::TEMPO, 1.5)] {
                if field == p::SPRINT {
                    continue; // walking only; sprinting is checked below
                }
                let mut c = base.clone();
                c.profiles[category as usize][field] = to;
                assert!(differs(walked(&c, 0, (category, kind)), reference), "{category:?} {}", crate::config::PROFILE[field].key);
            }
        }
        // Sprinting: its own motion setting.
        let run = |c: &Config| {
            let mut h = HandState::default();
            let mut f = held(Category::Sword, Kind::Sword);
            let m = Motion { speed: 1.3, sprint: 1.0, stride: 3.0, ..Motion::default() };
            let outs = play(c, &mut h, &mut f, &m, 0.0, 90, Use::None);
            let o = outs.last().unwrap();
            (o.translation, o.rotation)
        };
        let mut c = base.clone();
        c.profiles[Category::Sword as usize][p::SPRINT] = 0.0;
        assert!(differs(run(&c), run(&base)));
    }

    #[test]
    fn a_trident_is_heavier_than_a_spear() {
        let c = Config::default();
        let (spear, trident) = (Category::Spear as usize, Category::Trident as usize);
        // Slower to idle and settling more slowly.
        assert!(c.profiles[trident][p::TEMPO] < c.profiles[spear][p::TEMPO]);
        assert!(c.profiles[trident][p::SMOOTH] > c.profiles[spear][p::SMOOTH]);
        // A trident's walk puts more motion into its step than the spear's light rock.
        let travel = |category, kind| {
            let mut h = HandState::default();
            let mut f = held(category, kind);
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            let mut stride = 0.0f32;
            for i in 0..240 {
                f.now = i as f32 / 60.0;
                stride += 11.0 / 60.0;
                let out = compose(&c, &mut h, &f, &Motion { speed: 1.0, stride, time: f.now, ..Motion::default() });
                if i > 90 {
                    let p = probes(&out)[0];
                    for a in 0..3 {
                        lo[a] = lo[a].min(p[a]);
                        hi[a] = hi[a].max(p[a]);
                    }
                }
            }
            (0..3).map(|a| hi[a] - lo[a]).sum::<f32>()
        };
        let (light, heavy) = (travel(Category::Spear, Kind::Spear), travel(Category::Trident, Kind::Trident));
        assert!(light > 0.0 && heavy > 0.0 && (heavy - light).abs() > 0.004, "the same walk: {light} and {heavy}");
        // And a different one at rest.
        let mut hs = HandState::default();
        let mut ht = HandState::default();
        let (mut fs, mut ft) = (held(Category::Spear, Kind::Spear), held(Category::Trident, Kind::Trident));
        let a = play(&c, &mut hs, &mut fs, &Motion::default(), 0.0, 30, Use::None).pop().unwrap();
        let b = play(&c, &mut ht, &mut ft, &Motion::default(), 0.0, 30, Use::None).pop().unwrap();
        assert!(differs((a.translation, a.rotation), (b.translation, b.rotation)));
    }

    #[test]
    fn charging_a_trident_draws_it_back_steadily() {
        let c = Config::default();
        let height_after = |ticks: f32| {
            let mut h = HandState::default();
            let mut f = held(Category::Trident, Kind::Trident);
            let outs = play(&c, &mut h, &mut f, &Motion::default(), 0.0, 40, Use::Trident { ticks });
            let o = outs.last().unwrap();
            (o.translation[2], probes(o)[0][2])
        };
        let mut last = height_after(0.0).0;
        for ticks in [2.0, 4.0, 6.0, 8.0, 10.0] {
            let now = height_after(ticks).0;
            assert!(now > last - 1e-4, "ticks {ticks}: {now} after {last}");
            last = now;
        }
        assert!(height_after(10.0).0 > height_after(0.0).0 + 0.12);
        // Held longer, it only trembles: no further pull.
        assert!((height_after(40.0).0 - height_after(10.0).0).abs() < 0.02);
    }

    /// Follows two points on the item through `outs` and reports the biggest change of
    /// their speed from one frame to the next.
    fn roughest(outs: &[Out], ignore: &[usize]) -> f32 {
        let mut worst = 0.0f32;
        let (mut prev, mut prev_step): (Option<[V; 2]>, Option<[V; 2]>) = (None, None);
        for out in outs {
            let pts = probes(out);
            if let Some(b) = prev {
                let step = [0, 1].map(|k| [0, 1, 2].map(|a| pts[k][a] - b[k][a]));
                let here = outs.iter().position(|o| std::ptr::eq(o, out)).unwrap_or(0);
                // The game changes its own pose in one go when a use starts or ends; that is not ours.
                let skipped = ignore.iter().any(|&i| here == i || here == i + 1);
                if let Some(older) = prev_step.filter(|_| !skipped) {
                    for k in 0..2 {
                        for a in 0..3 {
                            let d = (step[k][a] - older[k][a]).abs();
                            if d > worst {
                                worst = d;
                            }
                        }
                    }
                }
                prev_step = Some(step);
            }
            prev = Some(pts);
        }
        worst
    }

    /// How abruptly the item's acceleration changes: a pop shows as a spike here even
    /// in a fast, deliberate motion, which a plain change of speed cannot tell from a hit.
    fn jerkiest(outs: &[Out]) -> (f32, usize) {
        let pts: Vec<[V; 2]> = outs.iter().map(probes).collect();
        let mut worst = (0.0f32, 0);
        for i in 3..pts.len() {
            for k in 0..2 {
                for a in 0..3 {
                    // Third difference of position.
                    let d = pts[i][k][a] - 3.0 * pts[i - 1][k][a] + 3.0 * pts[i - 2][k][a] - pts[i - 3][k][a];
                    if d.abs() > worst.0 {
                        worst = (d.abs(), i);
                    }
                }
            }
        }
        worst
    }

    /// Charging, throwing and coming back to rest: no jump anywhere, and the hand ends where it began.
    #[test]
    fn a_trident_throw_flows_and_returns_to_rest() {
        for cfg in [Config::default(), still()] {
            for left in [false, true] {
                let mut h = HandState::default();
                let mut f = held(Category::Trident, Kind::Trident);
                (f.left, f.hand) = (left, left as usize);
                // At 60 fps: rest, two seconds of charging (a tick every three frames), let go, rest.
                let mut all = Vec::new();
                for i in 0..420 {
                    f.now = i as f32 / 60.0;
                    f.used = if (60..180).contains(&i) { Use::Trident { ticks: (i - 60) as f32 / 3.0 } } else { Use::None };
                    all.push(compose(&cfg, &mut h, &f, &Motion { time: f.now, ..Motion::default() }));
                }
                // The game's own pose jumps when the charge starts (frame 60) and ends (frame 180).
                let worst = roughest(&all, &[60, 180]);
                assert!(worst < 0.03, "left {left}: the speed changed by {worst} in one frame");
                if cfg == still() {
                    let (a, z) = (probes(&all[59]), probes(all.last().unwrap()));
                    for k in 0..2 {
                        for ax in 0..3 {
                            assert!((a[k][ax] - z[k][ax]).abs() < 0.01, "left {left}: began {:?} ended {:?}", a[k], z[k]);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_shield_comes_up_and_lowers_smoothly_and_settles() {
        for cfg in [Config::default(), still()] {
            for left in [false, true] {
                let mut h = HandState::default();
                let mut f = held(Category::Shield, Kind::Shield);
                (f.left, f.hand) = (left, left as usize);
                let mut all = Vec::new();
                for i in 0..360 {
                    f.now = i as f32 / 60.0;
                    f.used = if (60..120).contains(&i) { Use::Block } else { Use::None };
                    all.push(compose(&cfg, &mut h, &f, &Motion { time: f.now, ..Motion::default() }));
                }
                let (rest, raised, end) = (probes(&all[59]), probes(&all[119]), probes(all.last().unwrap()));
                let moved: f32 = (0..3).map(|a| (raised[0][a] - rest[0][a]).abs()).sum();
                assert!(moved > 0.03, "left {left}: barely moved ({moved})");
                // No snap on the way up or down.
                let worst = roughest(&all, &[]);
                // (An ease starts at its fastest, so a little change of speed is its nature; a pop is far more.)
                assert!(worst < 0.02, "left {left}: the speed changed by {worst} in one frame");
                // With the idle breathing off, it comes back to exactly where it was.
                if cfg == still() {
                    for a in 0..3 {
                        assert!((end[0][a] - rest[0][a]).abs() < 0.01, "left {left}: settled at {:?}, began at {:?}", end[0], rest[0]);
                    }
                }
            }
        }
    }

    #[test]
    fn a_raised_shield_stays_clear_of_the_other_hand() {
        let c = Config::default();
        // The shield in the off hand: its pose while blocking must not cross towards the middle.
        let mut h = HandState::default();
        let mut f = held(Category::Shield, Kind::Shield);
        (f.left, f.hand) = (true, 1);
        let rest = play(&c, &mut h, &mut f, &Motion::default(), 0.0, 60, Use::None).pop().unwrap();
        let up = play(&c, &mut h, &mut f, &Motion::default(), 1.0, 60, Use::Block).pop().unwrap();
        // Positive is towards the middle for the off hand.
        assert!(up.translation[0] - rest.translation[0] < 0.05, "{:?} to {:?}", rest.translation, up.translation);
    }

    #[test]
    fn a_blocking_shield_still_moves_with_the_body() {
        let c = Config::default();
        let blocked = |walk: f32| {
            let mut h = HandState::default();
            let mut f = held(Category::Shield, Kind::Shield);
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            let mut stride = 0.0f32;
            for i in 0..240 {
                f.now = i as f32 / 60.0;
                f.used = Use::Block;
                stride += walk * 11.0 / 60.0;
                let out = compose(&c, &mut h, &f, &Motion { speed: walk, stride, time: f.now, ..Motion::default() });
                if i > 120 {
                    let y = probes(&out)[0][1];
                    lo = lo.min(y);
                    hi = hi.max(y);
                }
            }
            hi - lo
        };
        // Walking while blocking shows some motion, not a frozen shield, but stays well under a free walk.
        let (still, walking) = (blocked(0.0), blocked(1.0));
        assert!(walking > still + 0.002, "{still} {walking}");
    }

    #[test]
    fn a_spear_thrust_starts_and_ends_at_rest_and_never_snaps() {
        for cfg in [Config::default(), still()] {
            let mut h = HandState::default();
            let mut f = held(Category::Spear, Kind::Spear);
            // At 60 fps: rest, a thrust, another thrust a moment later, then rest.
            let mut all = Vec::new();
            for i in 0..480 {
                f.now = i as f32 / 60.0;
                f.poke = i == 60 || i == 80;
                all.push(compose(&cfg, &mut h, &f, &Motion { time: f.now, ..Motion::default() }));
            }
            // A thrust is fast on purpose, so its speed changes a lot from frame to frame; a pop
            // (the old restart from rest was 0.25 to 0.5) is far more, and shows in the jerk.
            let worst = roughest(&all, &[]);
            assert!(worst < 0.15, "the speed changed by {worst} in one frame");
            let (jerk, at) = jerkiest(&all);
            assert!(jerk < 0.12, "frame {at}: the acceleration jumped by {jerk}");
            let rest = probes(&all[59])[0];
            // It went forward (further away, negative z) and came back.
            let reach = all.iter().map(|o| probes(o)[0][2]).fold(f32::MAX, f32::min);
            assert!(rest[2] - reach > 0.15, "the thrust went {} forward", rest[2] - reach);
            if cfg == still() {
                let end = probes(all.last().unwrap())[0];
                for a in 0..3 {
                    assert!((end[a] - rest[a]).abs() < 0.02, "ended {end:?}, began {rest:?}");
                }
            }
        }
    }


}
