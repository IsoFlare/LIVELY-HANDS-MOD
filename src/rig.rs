//! Pure transform and motion math: no game types, so `cargo test` and the preview run it alone.
//! View space is in blocks: +x right, +y up, -z into the screen.

pub type V = [f32; 3];

/// One step of a pose stack, applied in order.
#[derive(Clone, Copy, Debug)]
pub enum Op {
    T(V),
    Rx(f32),
    Ry(f32),
    Rz(f32),
    /// Per-axis scale (the arm only; the game scales items evenly).
    S(V),
}

/// A short fixed list of steps: no allocation on the frame path.
#[derive(Clone, Copy, Debug)]
pub struct Ops {
    list: [Op; 24],
    len: usize,
}

impl Default for Ops {
    fn default() -> Self {
        Ops { list: [Op::T([0.0; 3]); 24], len: 0 }
    }
}

impl Ops {
    pub fn push(&mut self, op: Op) -> &mut Self {
        if self.len < self.list.len() {
            self.list[self.len] = op;
            self.len += 1;
        }
        self
    }
    pub fn extend(&mut self, other: &Ops) -> &mut Self {
        for op in other.iter() {
            self.push(op);
        }
        self
    }
    pub fn iter(&self) -> impl Iterator<Item = Op> + '_ {
        self.list[..self.len].iter().copied()
    }
}

/// How one hand is being used; the transforms match the game's own so the arm follows the item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    None,
    /// Time left in ticks and the whole duration.
    Eat { time: f32, duration: f32 },
    Bow { ticks: f32 },
    Crossbow { ticks: f32 },
    Block,
    /// A trident drawn back to throw.
    Trident { ticks: f32 },
    /// Brushing: ticks left and the frame's part of a tick.
    Brush { remaining: f32, partial: f32 },
    /// A loaded crossbow at rest in the main hand, turned aside.
    Charged,
    /// A spear held out, ready to charge.
    Spear { ticks: f32 },
}

const PI: f32 = std::f32::consts::PI;

fn side(left: bool) -> f32 {
    if left { -1.0 } else { 1.0 }
}

/// Where the game puts a held item (before the item model's own transform).
pub fn item_anchor(left: bool, equip: f32, attack: f32, used: Use) -> Ops {
    let s = side(left);
    let mut o = Ops::default();
    let base = Op::T([s * 0.56, -0.52 - equip * 0.6, -0.72]);
    match used {
        Use::Eat { time, duration } => {
            let fraction = (time / duration.max(1.0)).clamp(0.0, 1.0);
            if fraction < 0.8 {
                o.push(Op::T([0.0, ((time / 4.0 * PI).cos() * 0.1).abs(), 0.0]));
            }
            let j = 1.0 - fraction.powi(27);
            o.push(Op::T([j * 0.6 * s, j * -0.5, 0.0]))
                .push(Op::Ry(s * j * 90.0))
                .push(Op::Rx(j * 10.0))
                .push(Op::Rz(s * j * 30.0))
                .push(base);
        }
        Use::Block | Use::Spear { .. } => {
            o.push(base);
        }
        Use::Trident { ticks } => {
            let power = (ticks / 10.0).clamp(0.0, 1.0);
            o.push(base)
                .push(Op::T([s * -0.5, 0.7, 0.1]))
                .push(Op::Rx(-55.0))
                .push(Op::Ry(s * 35.3))
                .push(Op::Rz(s * -9.785))
                .push(Op::T([0.0, 0.0, power * 0.2]))
                .push(Op::Ry(s * -45.0));
        }
        Use::Brush { remaining, partial } => {
            let delta = remaining % 10.0 - partial + 1.0;
            let sweep = -15.0 + 75.0 * ((1.0 - delta / 10.0) * 2.0 * PI).cos();
            o.push(base);
            if left {
                o.push(Op::T([0.1, 0.83, 0.35]))
                    .push(Op::Rx(-80.0))
                    .push(Op::Ry(-90.0))
                    .push(Op::Rx(sweep))
                    .push(Op::T([-0.3, 0.22, 0.35]));
            } else {
                o.push(Op::T([-0.25, 0.22, 0.35]))
                    .push(Op::Rx(-80.0))
                    .push(Op::Ry(90.0))
                    .push(Op::Rx(sweep));
            }
        }
        Use::Charged => {
            o = item_anchor(left, equip, attack, Use::None);
            if attack < 0.001 {
                o.push(Op::T([s * -0.641864, 0.0, 0.0])).push(Op::Ry(s * 10.0));
            }
        }
        Use::Bow { ticks } | Use::Crossbow { ticks } => {
            let crossbow = matches!(used, Use::Crossbow { .. });
            let (p, pitch, yaw): (V, f32, f32) = if crossbow {
                ([-0.4785682, -0.094387, 0.05731531], -11.935, 65.3)
            } else {
                ([-0.2785682, 0.18344387, 0.15731531], -13.935, 35.3)
            };
            let power = if crossbow {
                (ticks / 25.0).clamp(0.0, 1.0)
            } else {
                let t = ticks / 20.0;
                ((t * t + t * 2.0) / 3.0).clamp(0.0, 1.0)
            };
            o.push(base)
                .push(Op::T([s * p[0], p[1], p[2]]))
                .push(Op::Rx(pitch))
                .push(Op::Ry(s * yaw))
                .push(Op::Rz(s * -9.785))
                .push(Op::T([0.0, 0.0, power * 0.04]))
                .push(Op::Ry(s * -45.0));
        }
        Use::None => {
            let root = attack.max(0.0).sqrt();
            o.push(base)
                .push(Op::T([
                    s * -0.4 * (root * PI).sin(),
                    0.2 * (root * PI * 2.0).sin(),
                    -0.2 * (attack * PI).sin(),
                ]))
                .push(Op::Ry(s * (45.0 - (attack * attack * PI).sin() * 20.0)))
                .push(Op::Rz(s * (root * PI).sin() * -20.0))
                .push(Op::Rx((root * PI).sin() * -80.0))
                .push(Op::Ry(s * -45.0));
        }
    }
    o
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Generic,
    Sword,
    Tool,
    Block,
    Food,
    Bow,
    Crossbow,
    Mace,
    /// Fishing rods and the sticks used to steer mounts.
    Rod,
    Trident,
    Shield,
    /// Hangs from the hand and swings: lanterns.
    Hanging,
    Torch,
    /// Drawn by the mod itself, in its own stance.
    Spear,
    /// Left exactly as the game draws it: maps, spyglass, goat horns.
    Untouched,
}

/// The kind of an item id such as `minecraft:iron_pickaxe`.
pub fn classify(id: &str, looks_like_block: bool) -> Kind {
    let name = id.rsplit(':').next().unwrap_or(id);
    let ends = |s: &str| name.ends_with(s);
    if matches!(name, "filled_map" | "spyglass" | "brush" | "goat_horn") {
        Kind::Untouched
    } else if ends("_spear") {
        Kind::Spear
    } else if ends("lantern") && name != "jack_o_lantern" && name != "sea_lantern" {
        Kind::Hanging
    } else if ends("torch") {
        Kind::Torch
    } else if ends("_sword") {
        Kind::Sword
    } else if name == "mace" {
        Kind::Mace
    } else if name == "trident" {
        Kind::Trident
    } else if name == "shield" {
        Kind::Shield
    } else if ends("_pickaxe") || ends("_axe") || ends("_shovel") || ends("_hoe")
        || matches!(name, "stick" | "bone" | "blaze_rod" | "breeze_rod" | "bamboo")
    {
        Kind::Tool
    } else if name == "bow" {
        Kind::Bow
    } else if name == "crossbow" {
        Kind::Crossbow
    } else if matches!(name, "fishing_rod" | "carrot_on_a_stick" | "warped_fungus_on_a_stick") {
        Kind::Rod
    } else if ["apple", "bread", "carrot", "potato", "stew", "soup", "beef", "porkchop", "chicken",
        "mutton", "rabbit", "cod", "salmon", "cookie", "melon_slice", "berries", "potion",
        "pumpkin_pie", "milk_bucket"]
        .iter()
        .any(|f| name == *f || name.ends_with(f))
    {
        Kind::Food
    } else if looks_like_block && is_flat_block(name) {
        Kind::Generic
    } else if looks_like_block {
        Kind::Block
    } else {
        Kind::Generic
    }
}

/// Blocks whose item is drawn as a flat picture, so it is held like one.
fn is_flat_block(name: &str) -> bool {
    ["_door", "_sign", "_sapling", "_pane", "rail", "_tulip", "_orchid", "chain", "_bars", "seeds"]
        .iter()
        .any(|end| name.ends_with(end))
        || matches!(name, "ladder" | "vine" | "dandelion" | "poppy" | "allium" | "azure_bluet" | "oxeye_daisy"
            | "cornflower" | "lily_of_the_valley" | "torchflower" | "wither_rose" | "short_grass" | "tall_grass"
            | "fern" | "large_fern" | "dead_bush" | "sugar_cane" | "kelp" | "seagrass" | "redstone"
            | "repeater" | "comparator" | "string" | "lily_pad" | "cobweb")
}

/// Where a pixel of an item model ends up, relative to the item anchor: the
/// model's first-person display transform, as the game applies it.
fn model_point(translation: V, rotation: V, scale: f32, pixel: V) -> V {
    let p: V = std::array::from_fn(|i| (pixel[i] / 16.0 - 0.5) * scale);
    let p = rotate(rotate(rotate(p, 2, rotation[2]), 1, rotation[1]), 0, rotation[0]);
    std::array::from_fn(|i| p[i] + translation[i] / 16.0)
}

/// A pixel of a flat item picture: x from the left, y from the bottom.
pub fn flat_point(x: f32, y: f32) -> V {
    model_point([1.13, 3.2, 1.13], [0.0, -90.0, 25.0], 0.68, [x, y, 8.0])
}

/// The handle on the vanilla picture, in model pixels.
pub fn grip_pixel(kind: Kind) -> Option<V> {
    let (x, y) = match kind {
        Kind::Sword => (3.5, 3.5),
        Kind::Tool => (4.0, 4.0),
        Kind::Mace => (3.0, 3.0),
        Kind::Rod => (3.5, 3.0),
        // The wrapped middle of the limb.
        Kind::Bow => (6.0, 10.5),
        Kind::Crossbow => (12.5, 3.5),
        Kind::Generic | Kind::Food | Kind::Torch => (8.0, 3.0),
        Kind::Block | Kind::Hanging | Kind::Trident | Kind::Shield | Kind::Spear | Kind::Untouched => return None,
    };
    Some([x, y, 8.0])
}

/// A pixel of the crossbow's picture, which lies flat.
pub fn crossbow_point(x: f32, y: f32) -> V {
    model_point([1.13, 3.2, 1.13], [-90.0, 0.0, -55.0], 0.68, [x, y, 8.0])
}

/// Where the fingers meet the item, relative to the item anchor. Each point is
/// the handle in the vanilla texture, run through that model's transform.
pub fn grip(kind: Kind) -> V {
    let [x, y, z] = grip_pixel(kind).unwrap_or([8.0, 3.0, 8.0]);
    match kind {
        Kind::Mace => model_point([0.0, 3.0, 0.8], [0.0, -90.0, 25.0], 0.9, [x, y, z]),
        Kind::Rod => model_point([0.0, 1.6, 0.8], [0.0, 90.0, 25.0], 0.68, [x, y, z]),
        Kind::Crossbow => crossbow_point(x, y),
        // Special models: a point part way up the shaft, and the handle behind the plate.
        Kind::Trident => [0.31, -0.23, 0.11],
        // The spear model stands upright (x 0.196, butt at y -0.76, point at y 1.01); the fist
        // is a quarter of the way up from the butt.
        Kind::Spear => [0.196, -0.33, 0.085],
        Kind::Shield => [-0.06, -0.55, 0.16],
        // Under the near lower corner of the cube.
        Kind::Block => model_point([0.0; 3], [0.0, 45.0, 0.0], 0.4, [11.0, 0.0, 11.0]),
        // The top of the chain: the lantern hangs under the fist.
        Kind::Hanging => flat_point(8.5, 14.0),
        _ => flat_point(x, y),
    }
}

/// Where a point of an item being used is in view space, including the game's
/// stretch along the aim of a drawn bow or crossbow.
pub fn use_point(left: bool, equip: f32, attack: f32, used: Use, local: V) -> V {
    let anchor = item_anchor(left, equip, attack, used);
    let power = match used {
        Use::Bow { ticks } => {
            let t = ticks / 20.0;
            ((t * t + t * 2.0) / 3.0).clamp(0.0, 1.0)
        }
        Use::Crossbow { ticks } => (ticks / 25.0).clamp(0.0, 1.0),
        _ => return crate::math::Affine::from_ops(&anchor).point(local),
    };
    let mut before = Ops::default();
    let count = anchor.iter().count();
    for op in anchor.iter().take(count - 1) {
        before.push(op);
    }
    let mut p = rotate(local, 1, side(left) * -45.0);
    p[2] *= 1.0 + power * 0.2;
    crate::math::Affine::from_ops(&before).point(p)
}

/// The game holds items at the very bottom of the screen, so an arm under one
/// would not be seen: raise the item and its arm together.
pub fn hold_offset(left: bool, kind: Kind) -> V {
    let up = match kind {
        Kind::Block => 0.27,
        Kind::Mace => 0.22,
        Kind::Sword | Kind::Tool => 0.15,
        Kind::Food | Kind::Generic | Kind::Torch => 0.14,
        Kind::Rod => 0.12,
        Kind::Crossbow => 0.06,
        Kind::Bow => 0.05,
        Kind::Hanging => 0.10,
        // Held well up, or the fist is off the screen.
        Kind::Trident => 0.30,
        Kind::Shield | Kind::Spear | Kind::Untouched => 0.0,
    };
    // A lantern swings, so it is held further in from the edge.
    let inward = match kind {
        Kind::Hanging => 0.14,
        Kind::Trident => 0.20,
        _ => 0.05,
    };
    [side(left) * -inward, up, -0.05]
}

/// The hand end of the arm model: `render_arm` draws the right arm with its
/// pivot at (-5, 2, 0) pixels and its box 12 long down +y (mirrored for left).
fn hand_end(left: bool) -> V {
    [side(left) * -6.0 / 16.0, 11.0 / 16.0, 0.0]
}

/// The arm posed so its hand end sits at `at` in the current frame, coming from
/// the lower outer corner of the screen.
pub fn arm_to(left: bool, at: V) -> Ops {
    arm_angled(left, at, 38.0, -52.0)
}

/// As [`arm_to`], turned `yaw` in from the side and `pitch` forward.
pub fn arm_angled(left: bool, at: V, yaw: f32, pitch: f32) -> Ops {
    let s = side(left);
    let h = hand_end(left);
    let mut o = Ops::default();
    o.push(Op::T(at))
        .push(Op::Ry(s * yaw))
        .push(Op::Rx(pitch))
        .push(Op::Ry(s * 35.0))
        .push(Op::T([-h[0], -h[1], -h[2]]));
    o
}

/// The arm under a held item whose handle is at `g`. A lantern is held out
/// flatter, above it.
pub fn holding_arm(left: bool, kind: Kind, g: V) -> Ops {
    if kind == Kind::Hanging {
        arm_angled(left, [side(left) * g[0], g[1], g[2]], 48.0, -68.0)
    } else {
        // A little past the handle, so the fingers close over it; a bow is thin.
        let past = if kind == Kind::Bow { 0.0 } else { 0.04 };
        let along = rotate(rotate(rotate([0.0, 1.0, 0.0], 1, side(left) * 35.0), 0, -52.0), 1, side(left) * 38.0);
        arm_to(left, [side(left) * g[0] + past * along[0], g[1] + past * along[1], g[2] + past * along[2]])
    }
}

/// An arm from [`arm_angled`] made thinner or shorter in its own frame, about
/// the hand end, so it stays on the grip.
pub fn sized(arm: &Ops, size: V) -> Ops {
    let mut o = Ops::default();
    let count = arm.iter().count();
    for (i, op) in arm.iter().enumerate() {
        if i + 1 == count {
            o.push(Op::S(size));
        }
        o.push(op);
    }
    o
}

/// The game's own bare arm.
pub fn bare_arm(left: bool, equip: f32, attack: f32) -> Ops {
    let f = side(left);
    let root = attack.max(0.0).sqrt();
    let mut o = Ops::default();
    o.push(Op::T([
        f * (-0.3 * (root * PI).sin() + 0.64),
        0.4 * (root * PI * 2.0).sin() - 0.6 + equip * -0.6,
        -0.4 * (attack * PI).sin() - 0.72,
    ]))
    .push(Op::Ry(f * 45.0))
    .push(Op::Ry(f * (root * PI).sin() * 70.0))
    .push(Op::Rz(f * (attack * attack * PI).sin() * -20.0))
    .push(Op::T([-f, 3.6, 3.5]))
    .push(Op::Rz(f * 120.0))
    .push(Op::Rx(200.0))
    .push(Op::Ry(f * -135.0))
    .push(Op::T([f * 5.6, 0.0, 0.0]));
    o
}

/// What the player is doing, already smoothed; every field is 0 at rest.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    /// Seconds.
    pub time: f32,
    /// Walked distance phase, radians.
    pub stride: f32,
    /// 0 standing, 1 walking, about 1.6 sprinting.
    pub speed: f32,
    /// Vertical lag, positive is up.
    pub lift: f32,
    /// Turn lag in degrees: yaw, pitch.
    pub lag: [f32; 2],
    pub sneak: f32,
    pub swim: f32,
    pub crawl: f32,
    pub climb: f32,
    pub sprint: f32,
    pub glide: f32,
    /// A riptide dash.
    pub spin: f32,
}

impl Motion {
    /// Sprinting has its own strength: scale the faster stride by it.
    pub fn walk_sprint(&mut self, sprint_over_walk: f32) {
        self.speed *= 1.0 + (sprint_over_walk - 1.0) * self.sprint.clamp(0.0, 1.0);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Strength {
    pub idle: f32,
    pub walk: f32,
    pub look: f32,
    pub jump: f32,
    pub swing: f32,
    /// How much of the footfall bounce shows.
    pub bob: f32,
}

impl Default for Strength {
    fn default() -> Self {
        Strength { idle: 1.0, walk: 1.0, look: 1.0, jump: 1.0, swing: 1.0, bob: 1.0 }
    }
}

pub fn rotate(v: V, axis: usize, degrees: f32) -> V {
    let (s, c) = degrees.to_radians().sin_cos();
    let [x, y, z] = v;
    match axis {
        0 => [x, c * y - s * z, s * y + c * z],
        1 => [c * x + s * z, y, -s * x + c * z],
        _ => [c * x - s * y, s * x + c * y, z],
    }
}

/// The extra movement of one hand: a translation and a pitch, yaw, roll applied
/// in the game's order (translate, then x, y, z) about the hand's own position.
pub fn hand_motion(
    left: bool,
    kind: Kind,
    m: &Motion,
    k: &Strength,
    attack: f32,
    equip: f32,
    busy: f32,
) -> (V, V) {
    let s = side(left);
    let phase = if left { PI } else { 0.0 };
    let mut t = [0.0f32; 3];
    let mut r = [0.0f32; 3];
    // Using an item (eating, aiming): keep it nearly still.
    // Eased with how busy the hand is, so starting or ending a use is not a jump.
    let calm = 1.0 - 0.85 * busy.clamp(0.0, 1.0);

    let breath = (m.time * 1.7 + phase * 0.3).sin();
    t[1] += breath * 0.010 * k.idle * calm;
    r[2] += s * (m.time * 1.1 + phase).sin() * 1.0 * k.idle * calm;

    // Kept small: the game's view bobbing already moves the hands.
    let step = m.speed.min(1.3) * k.walk * k.bob * calm;
    t[0] += m.stride.sin() * 0.012 * step;
    // Smooth at the bottom of each footfall, so nothing jerks.
    t[1] -= (m.stride * 2.0).cos() * 0.007 * step;
    t[2] += (m.stride + phase).sin() * 0.012 * step;
    r[0] += (m.stride + phase).sin() * 1.2 * step;
    // Sprinting: the arms pump in turn.
    let pump = (m.stride + phase).sin() * m.sprint * (k.walk * k.bob).min(1.5) * calm;
    t[1] += pump * 0.014;
    t[2] -= pump * 0.022;
    r[0] += pump * 2.0;

    let heavy = match kind {
        Kind::Tool | Kind::Sword | Kind::Mace => 1.3,
        Kind::Block => 1.1,
        _ => 1.0,
    };
    r[1] += m.lag[0].clamp(-30.0, 30.0) * 0.35 * k.look * heavy * calm;
    r[0] += m.lag[1].clamp(-30.0, 30.0) * 0.30 * k.look * heavy * calm;
    t[0] += m.lag[0].clamp(-30.0, 30.0) * 0.0018 * k.look * calm;

    let lift = m.lift.clamp(-1.0, 1.0) * k.jump;
    t[1] += lift * 0.09;
    r[0] += lift * 7.0;

    t[1] -= m.sneak * 0.045;
    t[0] -= s * m.sneak * 0.050;
    r[2] += s * m.sneak * 7.0;

    // Swimming: a breaststroke, both hands out, apart and back.
    if m.swim > 0.001 {
        let c = m.time * 5.0;
        t[2] += m.swim * (c.sin() * 0.16 - 0.04);
        t[0] += m.swim * s * ((c + PI / 2.0).sin().max(0.0) * 0.14);
        t[1] += m.swim * (c.cos() * 0.05);
        r[2] += m.swim * s * -(c.cos().max(0.0)) * 25.0;
    }
    // Crawling: hands reach forward in turn, low to the ground.
    if m.crawl > 0.001 {
        let c = m.stride + phase;
        let go = m.speed.min(1.0);
        t[1] += m.crawl * (-0.06 + c.sin().max(0.0) * 0.07 * go);
        t[2] += m.crawl * c.cos() * -0.14 * go;
        r[2] += m.crawl * s * 10.0;
    }
    // Climbing: one hand up while the other pulls down.
    if m.climb > 0.001 {
        let c = m.stride * 1.4 + phase;
        t[1] += m.climb * (0.10 + c.sin() * 0.14);
        t[0] -= m.climb * s * 0.06;
        r[0] += m.climb * (14.0 + c.cos() * 10.0);
    }

    // A wind-up on top of the game's swing, heavier for tools.
    if attack > 0.0 {
        let a = (attack * PI).sin() * k.swing;
        match kind {
            Kind::Sword => {
                r[2] += s * (attack * PI * 2.0).sin() * 16.0 * k.swing;
                t[0] -= s * a * 0.06;
            }
            Kind::Tool => {
                r[0] += (attack * PI * 2.0).sin() * 18.0 * k.swing;
                t[1] += a * 0.04;
            }
            _ => t[2] -= a * 0.05,
        }
    }
    // Drawing an item: the wrist turns in as it rises.
    let e = equip.clamp(0.0, 1.0);
    r[2] += s * e * 30.0;
    r[0] -= e * 18.0;

    (t, r)
}

/// Where a hanging item wants to hang, as pitch and roll about the hand: it
/// trails when running or turning and swings with the steps.
pub fn pendulum(left: bool, m: &Motion) -> [f32; 2] {
    let s = side(left);
    let moving = m.speed.min(1.3);
    [
        (m.time * 1.6).sin() * 1.5 - m.sprint * moving * 14.0 + m.lag[1].clamp(-30.0, 30.0) * 0.4
            - m.lift * 14.0,
        s * (m.time * 1.3).cos() * 1.5 + m.stride.sin() * 6.0 * moving + m.lag[0].clamp(-30.0, 30.0) * -0.8,
    ]
}

/// Turns "rotate about `pivot`" into the translation the game's pose needs, since
/// the game rotates about the view origin.
pub fn about(pivot: V, t: V, r: V) -> V {
    let p = rotate(rotate(rotate(pivot, 2, r[2]), 1, r[1]), 0, r[0]);
    [t[0] + pivot[0] - p[0], t[1] + pivot[1] - p[1], t[2] + pivot[2] - p[2]]
}

/// The game's pose as steps, for drawing the arm with the same movement.
pub fn pose_ops(t: V, r: V) -> Ops {
    let mut o = Ops::default();
    o.push(Op::T(t)).push(Op::Rx(r[0])).push(Op::Ry(r[1])).push(Op::Rz(r[2]));
    o
}

/// Moves `value` towards `target` by `rate` of the gap, once a tick.
pub fn ease(value: f32, target: f32, rate: f32) -> f32 {
    value + (target - value) * rate
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(o: &Ops, mut p: V) -> V {
        let ops: Vec<Op> = o.iter().collect();
        for op in ops.into_iter().rev() {
            p = match op {
                Op::T(t) => [p[0] + t[0], p[1] + t[1], p[2] + t[2]],
                Op::Rx(d) => rotate(p, 0, d),
                Op::Ry(d) => rotate(p, 1, d),
                Op::Rz(d) => rotate(p, 2, d),
                Op::S(v) => [p[0] * v[0], p[1] * v[1], p[2] * v[2]],
            };
        }
        p
    }

    #[test]
    fn the_hand_end_lands_on_the_grip() {
        for left in [false, true] {
            let at = [0.1, -0.2, 0.3];
            let p = apply(&arm_to(left, at), hand_end(left));
            for i in 0..3 {
                assert!((p[i] - at[i]).abs() < 1e-4, "{p:?}");
            }
        }
    }

    #[test]
    fn a_pivot_stays_put() {
        let pivot = [0.56, -0.52, -0.72];
        let r = [20.0, -15.0, 40.0];
        let t = about(pivot, [0.0; 3], r);
        let p = apply(&pose_ops(t, r), pivot);
        for i in 0..3 {
            assert!((p[i] - pivot[i]).abs() < 1e-4, "{p:?}");
        }
    }

    #[test]
    fn items_are_told_apart() {
        assert_eq!(classify("minecraft:iron_pickaxe", false), Kind::Tool);
        assert_eq!(classify("minecraft:diamond_sword", false), Kind::Sword);
        assert_eq!(classify("minecraft:soul_lantern", true), Kind::Hanging);
        assert_eq!(classify("minecraft:sea_lantern", true), Kind::Block);
        assert_eq!(classify("minecraft:filled_map", false), Kind::Untouched);
        assert_eq!(classify("minecraft:cooked_beef", false), Kind::Food);
        assert_eq!(classify("minecraft:stone", true), Kind::Block);
        assert_eq!(classify("minecraft:oak_door", true), Kind::Generic);
        assert_eq!(classify("minecraft:fishing_rod", false), Kind::Rod);
    }

    #[test]
    fn standing_still_barely_moves() {
        let (t, r) = hand_motion(false, Kind::Generic, &Motion::default(), &Strength::default(), 0.0, 0.0, 0.0);
        assert!(t.iter().all(|v| v.abs() < 0.02), "{t:?}");
        assert!(r.iter().all(|v| v.abs() < 2.0), "{r:?}");
    }
}
