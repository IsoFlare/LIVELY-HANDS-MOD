//! How each kind of thing is carried: its own idle, walk and run.
use crate::config::Category;
use crate::rig::{Kind, V};

const TAU: f32 = std::f32::consts::TAU;

/// Movement of hand and item together, and a turn of the wrist that moves the
/// item alone about the grip. Degrees; written for the right hand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gait {
    pub t: V,
    pub r: V,
    pub wrist: V,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pace {
    /// Seconds.
    pub time: f32,
    /// Step phase, radians; the other hand is half a turn behind.
    pub stride: f32,
    /// Weights from 0 to 1 (more when the settings ask for it).
    pub idle: f32,
    pub walk: f32,
    pub run: f32,
}

/// A short flourish every `every` seconds of standing: how far in it is (0 to 1, eased
/// so it starts and ends at rest), and how far through it is.
pub fn fidget(time: f32, every: f32, lasts: f32) -> (f32, f32) {
    let u = ((time % every) - (every - lasts)) / lasts;
    if (0.0..1.0).contains(&u) {
        ((u * std::f32::consts::PI).sin().powi(2), u)
    } else {
        (0.0, 0.0)
    }
}

/// Parts of a gait: the pose added, then its weight.
fn add(out: &mut Gait, k: f32, t: V, r: V, wrist: V) {
    for i in 0..3 {
        out.t[i] += t[i] * k;
        out.r[i] += r[i] * k;
        out.wrist[i] += wrist[i] * k;
    }
}

pub fn gait(category: Category, kind: Kind, p: Pace) -> Gait {
    let mut o = Gait::default();
    // One smooth rock a stride and a soft bob a footfall; nothing faster, which reads as a wobble.
    let step = p.stride.sin();
    let bob = (p.stride * 2.0).cos();
    let breathe = |rate: f32| (p.time * rate).sin();
    // Fidgets only while standing.
    let rest = p.idle * (1.0 - (p.walk + p.run) * 3.0).clamp(0.0, 1.0);
    let z = [0.0; 3];

    // A lantern hangs from a steady fist; its swing is worked out apart.
    if kind == Kind::Hanging {
        add(&mut o, p.idle, [0.0, breathe(1.3) * 0.005, 0.0], z, z);
        add(&mut o, p.walk, [0.0, bob * 0.006, 0.0], z, z);
        add(&mut o, p.run, [-0.02, 0.05 + bob * 0.008, -0.03], z, z);
        return o;
    }
    // A spear has its own stance; only a little life on top of it.
    if kind == Kind::Spear {
        add(&mut o, p.idle, [0.0, breathe(1.1) * 0.006, 0.0], z, z);
        add(&mut o, p.walk, [step * 0.006, bob * 0.007, 0.0], z, z);
        add(&mut o, p.run, [0.0, bob * 0.012, step * -0.020], z, z);
        return o;
    }
    add(&mut o, p.run, [0.0, 0.04, 0.0], z, z);

    if kind == Kind::Torch {
        // Held up and out to light the way, flickering.
        add(&mut o, p.idle, [0.0, breathe(2.3) * 0.005, 0.0], z, [0.0, 0.0, breathe(1.7) * 2.0]);
        add(&mut o, p.walk, [step * 0.006, 0.03 + bob * 0.006, 0.0], z, [0.0, 0.0, step * 2.0]);
        add(&mut o, p.run, [-0.10, 0.10 + bob * 0.010, -0.06], [0.0, 0.0, 8.0], [-22.0, 0.0, step * 2.5]);
        return o;
    }
    if kind == Kind::Rod {
        add(&mut o, p.idle, z, z, [breathe(1.4) * 3.0, 0.0, breathe(0.9) * 2.0]);
        add(&mut o, p.walk, [0.0, bob * 0.006, 0.0], z, [step * 2.5, 0.0, 0.0]);
        // The tip trails behind.
        add(&mut o, p.run, [0.02, -0.02 + bob * 0.010, 0.05], [8.0, -8.0, 0.0], [26.0 + step * 3.0, 0.0, -10.0]);
        return o;
    }

    match category {
        Category::Sword => {
            let (f, u) = fidget(p.time, 7.0, 1.5);
            add(&mut o, p.idle, z, [breathe(1.1) * 1.2, 0.0, 0.0], [0.0, 0.0, breathe(1.4) * 2.0]);
            // A twirl of the wrist.
            add(&mut o, rest, [0.0, f * 0.05, 0.0], z, [0.0, (u * TAU).sin() * 28.0 * f, f * 22.0]);
            add(&mut o, p.walk, [step * 0.008, bob * 0.006, 0.0], z, [0.0, 0.0, step * 2.0]);
            // Blade trails low and out, ready to cut.
            add(&mut o, p.run, [-0.04 + step * 0.012, 0.06 + bob * 0.012, step * -0.030], [step * 2.5, -10.0, 6.0], [-10.0, 14.0, 24.0]);
        }
        Category::Axe => {
            let (f, _) = fidget(p.time, 6.0, 0.9);
            add(&mut o, p.idle, [0.0, breathe(1.0) * 0.006, 0.0], [breathe(1.0) * 1.5, 0.0, 0.0], z);
            // Hefting its weight.
            add(&mut o, rest, [0.0, f * 0.09, 0.0], [f * 14.0, 0.0, 0.0], [f * -12.0, 0.0, 0.0]);
            add(&mut o, p.walk, [step * 0.005, bob * -0.010, 0.0], [step * 1.5, 0.0, 0.0], z);
            // Laid back on the shoulder.
            add(&mut o, p.run, [-0.06, 0.12 + bob * 0.014, -0.04], [4.0 + step * 2.0, 0.0, 4.0], [20.0, 0.0, 20.0]);
        }
        Category::Pickaxe => {
            let (f, u) = fidget(p.time, 6.5, 1.3);
            add(&mut o, p.idle, z, [breathe(1.2) * 1.2, 0.0, 0.0], [0.0, breathe(0.8) * 3.0, 0.0]);
            // Two light taps.
            add(&mut o, rest, z, [-(u * TAU * 2.0).sin().powi(2) * 9.0 * f, 0.0, 0.0], [-(u * TAU * 2.0).sin().powi(2) * 14.0 * f, 0.0, 0.0]);
            add(&mut o, p.walk, [0.0, bob * 0.008, step * 0.010], [step * 1.8, 0.0, 0.0], z);
            // Carried across the body.
            add(&mut o, p.run, [-0.14 + step * 0.015, 0.04 + bob * 0.014, -0.03], [0.0, 12.0, 14.0], [8.0 + step * 2.0, 20.0, 30.0]);
        }
        Category::Shovel => {
            add(&mut o, p.idle, z, [0.0, breathe(1.1) * 1.5, 0.0], [0.0, breathe(1.1) * 4.0, 0.0]);
            add(&mut o, p.walk, [step * 0.010, bob * 0.005, 0.0], [0.0, step * 2.0, 0.0], z);
            // Pointed ahead and pumping.
            add(&mut o, p.run, [-0.04, 0.01 + bob * 0.010, step * -0.045], [-8.0, 0.0, 0.0], [-34.0 + step * 2.0, 0.0, 6.0]);
        }
        Category::Hoe => {
            add(&mut o, p.idle, z, [0.0, 0.0, breathe(0.9) * 1.5], [breathe(1.3) * 2.0, 0.0, breathe(0.7) * 3.0]);
            add(&mut o, p.walk, [step * 0.006, bob * 0.006, 0.0], [0.0, 0.0, step * 1.8], z);
            // Swung wide at the side like a walking staff.
            add(&mut o, p.run, [-0.05, 0.07 + bob * 0.012, step * -0.030], [step * 2.5, -6.0, 6.0], [8.0 + step * 2.5, 24.0, 18.0]);
        }
        Category::Bow => {
            add(&mut o, p.idle, [0.0, breathe(0.9) * 0.006, 0.0], [0.0, breathe(0.9) * 1.0, 0.0], z);
            add(&mut o, p.walk, [step * 0.006, bob * 0.006, 0.0], z, [0.0, 0.0, step * 1.5]);
            // Turned flat and low, out of the way.
            add(&mut o, p.run, [-0.06 + step * 0.010, -0.03 + bob * 0.012, step * -0.020], [0.0, 16.0, 22.0], [0.0, 10.0, 26.0 + step * 1.5]);
        }
        Category::Crossbow => {
            add(&mut o, p.idle, [0.0, breathe(0.8) * 0.005, 0.0], [breathe(0.8) * 0.8, 0.0, 0.0], z);
            add(&mut o, p.walk, [step * 0.004, bob * 0.008, 0.0], z, z);
            // Held up against the chest.
            add(&mut o, p.run, [-0.12 + step * 0.008, 0.07 + bob * 0.012, 0.04], [12.0, 14.0, 24.0], [10.0, 0.0, 8.0]);
        }
        Category::Shield => {
            add(&mut o, p.idle, [0.0, breathe(0.9) * 0.008, 0.0], z, z);
            add(&mut o, p.walk, [step * 0.005, bob * 0.007, 0.0], [0.0, step * 1.0, 0.0], z);
            // Brought in front, shoulder first.
            add(&mut o, p.run, [-0.10, 0.10 + bob * 0.014, -0.08], [step * 1.5, -14.0, 4.0], z);
        }
        Category::Trident => {
            // Heavy: a slow, deep breath, and a weight that settles on every step.
            add(&mut o, p.idle, [0.0, breathe(0.7) * 0.011, 0.0], [breathe(0.7) * 1.4, 0.0, 0.0], [0.0, breathe(0.5) * 5.0, breathe(0.7) * 1.5]);
            add(&mut o, p.walk, [step * 0.010, bob * 0.013, step * 0.016], [step * 1.9, 0.0, step * 1.1], z);
            // Lowered and carried forward like a lance, each stride landing with weight.
            add(&mut o, p.run, [-0.02, -0.01 + bob * 0.018, step * -0.034], [-6.0 + bob * 1.6, 4.0, 0.0], [-42.0, 0.0, 6.0]);
        }
        Category::Food => {
            let (f, u) = fidget(p.time, 6.5, 1.6);
            add(&mut o, p.idle, [0.0, breathe(1.6) * 0.005, 0.0], z, [0.0, breathe(0.9) * 5.0, 0.0]);
            // Tossed up and caught.
            add(&mut o, rest, [0.0, f * 0.10, 0.0], z, [u * u * (3.0 - 2.0 * u) * 360.0, 0.0, 0.0]);
            add(&mut o, p.walk, [step * 0.005, bob * 0.010, 0.0], z, [0.0, 0.0, step * 2.0]);
            // Clutched close.
            add(&mut o, p.run, [-0.08, 0.01 + bob * 0.016, 0.04], [0.0, 0.0, 6.0], [0.0, step * 3.0, 0.0]);
        }
        Category::Potion => {
            let (f, u) = fidget(p.time, 6.0, 1.2);
            add(&mut o, p.idle, z, z, [(p.time * 2.1).cos() * 1.5, 0.0, breathe(2.0) * 2.0]);
            // A swirl to mix it.
            add(&mut o, rest, [(u * TAU * 2.0).cos() * 0.02 * f, (u * TAU * 2.0).sin() * 0.02 * f, 0.0], z, [(u * TAU * 2.0).sin() * 16.0 * f, 0.0, (u * TAU * 2.0).cos() * 16.0 * f]);
            // The liquid sways after each step.
            add(&mut o, p.walk, [step * 0.004, bob * 0.005, 0.0], z, [0.0, 0.0, (p.stride - 1.5).sin() * 3.5]);
            add(&mut o, p.run, [-0.10, 0.06 + bob * 0.008, 0.0], [0.0, 0.0, 5.0], [0.0, 0.0, (p.stride - 1.5).sin() * 6.0]);
        }
        Category::Block => {
            let (f, u) = fidget(p.time, 6.5, 1.0);
            add(&mut o, p.idle, [0.0, breathe(1.0) * 0.005, 0.0], z, [0.0, breathe(0.8) * 4.0, 0.0]);
            // Turned over to look at it.
            add(&mut o, rest, [0.0, f * 0.07, 0.0], z, [0.0, u * u * (3.0 - 2.0 * u) * 360.0, 0.0]);
            add(&mut o, p.walk, [step * 0.005, bob * 0.009, 0.0], z, [0.0, step * 2.0, 0.0]);
            // Tucked under the arm.
            add(&mut o, p.run, [0.05, -0.02 + bob * 0.016, step * -0.020], [step * 2.0, 0.0, -5.0], [14.0, 18.0, -8.0]);
        }
        // Reached only for a spear or rod the mod does not recognise by shape.
        Category::Spear => {
            add(&mut o, p.idle, [0.0, breathe(1.4) * 0.006, 0.0], z, [breathe(1.9) * 2.5, 0.0, 0.0]);
            add(&mut o, p.walk, [step * 0.006, bob * 0.008, 0.0], z, [step * 2.2, 0.0, 0.0]);
            add(&mut o, p.run, [0.0, bob * 0.012, step * -0.026], [step * 2.0, 0.0, 0.0], [-18.0, 0.0, 0.0]);
        }
        Category::Rod => {
            add(&mut o, p.idle, z, z, [breathe(1.2) * 3.0, 0.0, breathe(0.8) * 2.5]);
            add(&mut o, p.walk, [0.0, bob * 0.006, 0.0], z, [step * 2.5, 0.0, 0.0]);
            add(&mut o, p.run, [0.02, -0.02 + bob * 0.010, 0.05], [8.0, -8.0, 0.0], [26.0 + step * 3.0, 0.0, -10.0]);
        }
        Category::Other => {
            add(&mut o, p.idle, z, z, [0.0, breathe(1.4) * 3.0, breathe(0.9) * 2.0]);
            add(&mut o, p.walk, [step * 0.006, bob * 0.008, 0.0], z, [0.0, 0.0, step * 1.5]);
            add(&mut o, p.run, [0.0, bob * 0.016, step * -0.030], [step * 2.5, 0.0, 0.0], z);
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::CATEGORIES;

    #[test]
    fn every_category_is_carried_its_own_way() {
        let p = Pace { time: 0.4, stride: 1.0, idle: 1.0, walk: 0.0, run: 0.0 };
        for pace in [Pace { walk: 1.0, ..p }, Pace { run: 1.0, ..p }, p] {
            let all: Vec<Gait> = CATEGORIES.iter().map(|c| gait(c.0, Kind::Generic, pace)).collect();
            for i in 0..all.len() {
                assert!(all[i] != Gait::default());
                assert!(all[i + 1..].iter().all(|o| *o != all[i]), "{i}");
            }
        }
    }

    /// A flourish must ease in and out: no category may start one at speed.
    #[test]
    fn flourishes_start_and_end_gently() {
        let dt = 1.0 / 120.0;
        for (c, ..) in CATEGORIES {
            let sample = |time: f32| gait(c, Kind::Generic, Pace { time, stride: 0.0, idle: 1.0, walk: 0.0, run: 0.0 });
            let mut biggest = 0.0f32;
            let mut speed_before: Option<[f32; 9]> = None;
            let mut last = sample(0.0);
            for i in 1..(30.0 / dt) as usize {
                let now = sample(i as f32 * dt);
                // A full turn is where it started, so turns are compared round the circle.
                let turn = |d: f32| (d + 180.0).rem_euclid(360.0) - 180.0;
                let v = [
                    now.t[0] - last.t[0], now.t[1] - last.t[1], now.t[2] - last.t[2],
                    turn(now.r[0] - last.r[0]), turn(now.r[1] - last.r[1]), turn(now.r[2] - last.r[2]),
                    turn(now.wrist[0] - last.wrist[0]), turn(now.wrist[1] - last.wrist[1]), turn(now.wrist[2] - last.wrist[2]),
                ];
                if let Some(b) = speed_before {
                    // The change of speed between two 1/120 s steps: translation in blocks, turns in degrees.
                    for k in 0..9 {
                        let limit = if k < 3 { 0.0009 } else { 0.28 };
                        biggest = biggest.max((v[k] - b[k]).abs() / limit);
                    }
                }
                speed_before = Some(v);
                last = now;
            }
            assert!(biggest < 1.0, "{c:?}: speed changes {biggest:.2} times the allowance");
        }
    }

    #[test]
    fn flourishes_return_to_where_they_began() {
        for c in CATEGORIES {
            let mut last = None::<Gait>;
            for i in 0..2400 {
                let p = Pace { time: i as f32 / 120.0, idle: 1.0, ..Pace::default() };
                let g = gait(c.0, Kind::Generic, p);
                if let Some(l) = last {
                    for a in 0..3 {
                        // A whole turn is the same place.
                        let turn = (g.wrist[a] - l.wrist[a] + 540.0) % 360.0 - 180.0;
                        assert!((g.t[a] - l.t[a]).abs() < 0.02 && turn.abs() < 12.0, "{:?} at {i}", c.0);
                    }
                }
                last = Some(g);
            }
        }
    }
}
