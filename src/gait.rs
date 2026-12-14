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

/// A short flourish every `every` seconds of standing: 0 to 1 while it plays.
fn fidget(time: f32, every: f32, lasts: f32) -> (f32, f32) {
    let u = ((time % every) - (every - lasts)) / lasts;
    if (0.0..1.0).contains(&u) {
        ((u * std::f32::consts::PI).sin(), u)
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
    let (step, double) = (p.stride.sin(), (p.stride * 2.0).sin());
    let bounce = p.stride.cos().abs();
    let breathe = |rate: f32| (p.time * rate).sin();
    // Fidgets only while standing.
    let rest = p.idle * (1.0 - (p.walk + p.run) * 3.0).clamp(0.0, 1.0);
    let z = [0.0; 3];
    add(&mut o, p.run, [0.0, 0.05, 0.0], z, z);

    if kind == Kind::Torch {
        // Held up and out to light the way, flickering.
        add(&mut o, p.idle, [0.0, breathe(9.0) * breathe(5.3) * 0.006, 0.0], z, [0.0, 0.0, breathe(7.0) * 3.0]);
        add(&mut o, p.walk, [step * 0.012, 0.03 + bounce * 0.02, 0.0], z, [0.0, 0.0, step * 6.0]);
        add(&mut o, p.run, [-0.10, 0.10 + bounce * 0.03, -0.06], [0.0, 0.0, 8.0], [-22.0 + double * 6.0, 0.0, step * 9.0]);
        return o;
    }
    if kind == Kind::Rod {
        add(&mut o, p.idle, z, z, [breathe(1.4) * 4.0, 0.0, breathe(0.9) * 3.0]);
        add(&mut o, p.walk, [0.0, bounce * 0.015, 0.0], [step * 2.0, 0.0, 0.0], [double * 9.0, 0.0, step * 4.0]);
        // The tip whips along behind.
        add(&mut o, p.run, [0.02, -0.02, 0.05], [8.0 + step * 6.0, -8.0, 0.0], [26.0 + (p.stride * 2.0 - 1.2).sin() * 16.0, 0.0, -10.0]);
        return o;
    }

    match category {
        Category::Sword => {
            let (f, u) = fidget(p.time, 7.0, 1.1);
            add(&mut o, p.idle, z, [breathe(1.1) * 1.5, 0.0, 0.0], [0.0, 0.0, breathe(1.4) * 3.0]);
            // A twirl of the wrist.
            add(&mut o, rest, [0.0, f * 0.05, 0.0], z, [0.0, (u * TAU).sin() * 35.0 * f, f * 28.0]);
            add(&mut o, p.walk, [step * 0.020, bounce * 0.012, 0.0], [0.0, step * 4.0, 0.0], [double * 4.0, 0.0, step * 7.0]);
            // Blade trails low and out, ready to cut.
            add(&mut o, p.run, [-0.04 + step * 0.04, 0.05 + bounce * 0.04, step * -0.08], [step * 10.0, -10.0, 6.0], [-10.0, 14.0, 24.0 + double * 5.0]);
        }
        Category::Axe => {
            let (f, _) = fidget(p.time, 6.0, 0.9);
            add(&mut o, p.idle, [0.0, breathe(1.0) * 0.008, 0.0], [breathe(1.0) * 2.0, 0.0, 0.0], z);
            // Hefting its weight.
            add(&mut o, rest, [0.0, f * 0.09, 0.0], [f * 14.0, 0.0, 0.0], [f * -12.0, 0.0, 0.0]);
            let thud = (p.stride - 0.9).cos().abs();
            add(&mut o, p.walk, [step * 0.012, -thud * 0.035 + 0.02, 0.0], [(p.stride - 0.9).sin() * 6.0, 0.0, 0.0], [(p.stride - 1.3).sin() * 7.0, 0.0, 0.0]);
            // Laid back on the shoulder.
            add(&mut o, p.run, [-0.06, 0.12 + thud * 0.04, -0.04], [4.0 + step * 5.0, 0.0, 4.0], [20.0 + thud * 6.0, 0.0, 20.0]);
        }
        Category::Pickaxe => {
            let (f, u) = fidget(p.time, 6.5, 0.8);
            add(&mut o, p.idle, z, [breathe(1.2) * 1.5, 0.0, 0.0], [0.0, breathe(0.8) * 4.0, 0.0]);
            // Two light taps.
            add(&mut o, rest, z, [-(u * TAU * 2.0).sin().abs() * 9.0 * f, 0.0, 0.0], [-(u * TAU * 2.0).sin().abs() * 14.0 * f, 0.0, 0.0]);
            add(&mut o, p.walk, [0.0, bounce * 0.022, step * 0.025], [step * 5.0, 0.0, 0.0], [double * 6.0, 0.0, 0.0]);
            // Carried across the body.
            add(&mut o, p.run, [-0.14 + step * 0.05, 0.02 + bounce * 0.06, -0.03], [double * 5.0, 12.0, 14.0], [8.0 + double * 7.0, 20.0, 30.0]);
        }
        Category::Shovel => {
            add(&mut o, p.idle, z, [0.0, breathe(1.1) * 2.5, 0.0], [0.0, breathe(1.1) * 9.0, 0.0]);
            add(&mut o, p.walk, [step * 0.028, bounce * 0.010, 0.0], [0.0, step * 7.0, 0.0], [0.0, double * 8.0, step * 4.0]);
            // Pointed ahead and pumping.
            add(&mut o, p.run, [-0.04, -0.01 + bounce * 0.03, step * -0.16], [-8.0, 0.0, 0.0], [-34.0 + step * 8.0, 0.0, 6.0]);
        }
        Category::Hoe => {
            add(&mut o, p.idle, z, [0.0, 0.0, breathe(0.9) * 2.0], [breathe(1.3) * 3.0, 0.0, breathe(0.7) * 5.0]);
            add(&mut o, p.walk, [step * 0.015, bounce * 0.014, 0.0], [0.0, 0.0, step * 6.0], [0.0, 0.0, step * 9.0]);
            // Swung wide at the side like a walking staff.
            add(&mut o, p.run, [-0.05, 0.06 + bounce * 0.05, step * -0.10], [step * 11.0, -6.0, 6.0], [8.0 + step * 14.0, 24.0, 18.0]);
        }
        Category::Bow => {
            add(&mut o, p.idle, [0.0, breathe(0.9) * 0.008, 0.0], [0.0, breathe(0.9) * 1.5, 0.0], [0.0, 0.0, breathe(1.2) * 2.0]);
            add(&mut o, p.walk, [step * 0.014, bounce * 0.012, 0.0], [0.0, step * 2.0, 0.0], [0.0, 0.0, step * 5.0]);
            // Turned flat and low, out of the way.
            add(&mut o, p.run, [-0.06 + step * 0.03, -0.05 + bounce * 0.04, step * -0.06], [double * 4.0, 16.0, 22.0], [0.0, 10.0, 26.0 + double * 6.0]);
        }
        Category::Crossbow => {
            add(&mut o, p.idle, [0.0, breathe(0.8) * 0.007, 0.0], [breathe(0.8) * 1.0, 0.0, 0.0], z);
            add(&mut o, p.walk, [step * 0.010, bounce * 0.016, 0.0], [double * 2.0, 0.0, 0.0], [0.0, 0.0, step * 3.0]);
            // Held up against the chest.
            add(&mut o, p.run, [-0.12 + step * 0.02, 0.06 + bounce * 0.04, 0.04], [12.0 + double * 4.0, 14.0, 24.0], [10.0, 0.0, 8.0]);
        }
        Category::Shield => {
            add(&mut o, p.idle, [0.0, breathe(0.9) * 0.012, 0.0], z, z);
            add(&mut o, p.walk, [step * 0.012, bounce * 0.018, 0.0], [0.0, step * 3.0, 0.0], z);
            // Brought in front, shoulder first.
            add(&mut o, p.run, [-0.10, 0.08 + bounce * 0.05, -0.08], [step * 5.0, -14.0, 4.0], z);
        }
        Category::Trident => {
            let (f, u) = fidget(p.time, 7.5, 1.0);
            add(&mut o, p.idle, z, [0.0, 0.0, breathe(1.0) * 2.0], [0.0, breathe(0.7) * 6.0, 0.0]);
            // Spun once on its shaft.
            add(&mut o, rest, [0.0, f * 0.04, 0.0], z, [0.0, u * u * (3.0 - 2.0 * u) * 360.0, 0.0]);
            add(&mut o, p.walk, [0.0, bounce * 0.015, step * 0.03], [step * 3.0, 0.0, 0.0], z);
            add(&mut o, p.run, [-0.05, 0.05 + bounce * 0.04, step * -0.10], [-12.0, 0.0, 0.0], [-40.0, 0.0, 8.0]);
        }
        Category::Food => {
            let (f, u) = fidget(p.time, 5.5, 0.8);
            add(&mut o, p.idle, [0.0, breathe(1.6) * 0.006, 0.0], z, [0.0, breathe(0.9) * 8.0, 0.0]);
            // Tossed up and caught.
            add(&mut o, rest, [0.0, (u * std::f32::consts::PI).sin() * 0.10 * f.ceil(), 0.0], z, [u * 360.0, 0.0, 0.0]);
            add(&mut o, p.walk, [step * 0.012, bounce * 0.030, 0.0], z, [0.0, 0.0, step * 9.0]);
            // Clutched close.
            add(&mut o, p.run, [-0.08, bounce * 0.07, 0.04], [double * 5.0, 0.0, 6.0], [0.0, step * 14.0, double * 10.0]);
        }
        Category::Potion => {
            let (f, u) = fidget(p.time, 6.0, 1.2);
            add(&mut o, p.idle, z, z, [(p.time * 2.1).cos() * 2.5, 0.0, breathe(2.6) * 4.0]);
            // A swirl to mix it.
            add(&mut o, rest, [(u * TAU * 2.0).cos() * 0.02 * f, (u * TAU * 2.0).sin() * 0.02 * f, 0.0], z, [(u * TAU * 2.0).sin() * 16.0 * f, 0.0, (u * TAU * 2.0).cos() * 16.0 * f]);
            // The liquid sloshes after each step.
            add(&mut o, p.walk, [step * 0.010, bounce * 0.012, 0.0], z, [0.0, 0.0, (p.stride - 1.5).sin() * 12.0]);
            add(&mut o, p.run, [-0.10, 0.05 + bounce * 0.02, 0.0], [0.0, 0.0, 5.0], [(double - 0.5) * 6.0, 0.0, (p.stride - 1.5).sin() * 22.0]);
        }
        Category::Block => {
            let (f, u) = fidget(p.time, 6.5, 1.0);
            add(&mut o, p.idle, [0.0, breathe(1.0) * 0.006, 0.0], z, [0.0, breathe(0.8) * 6.0, 0.0]);
            // Turned over to look at it.
            add(&mut o, rest, [0.0, f * 0.07, 0.0], z, [0.0, u * u * (3.0 - 2.0 * u) * 360.0, 0.0]);
            add(&mut o, p.walk, [step * 0.012, bounce * 0.022, 0.0], [double * 2.0, 0.0, 0.0], [0.0, step * 8.0, 0.0]);
            // Tucked under the arm.
            add(&mut o, p.run, [0.05, -0.04 + bounce * 0.07, step * -0.07], [step * 8.0, 0.0, -5.0], [14.0, 18.0, -8.0]);
        }
        Category::Other => {
            add(&mut o, p.idle, z, z, [0.0, breathe(1.4) * 5.0, breathe(0.9) * 3.0]);
            add(&mut o, p.walk, [step * 0.014, bounce * 0.018, 0.0], z, [double * 5.0, 0.0, step * 5.0]);
            add(&mut o, p.run, [0.0, bounce * 0.06, step * -0.09], [step * 10.0, 0.0, 0.0], [step * 12.0, 0.0, 0.0]);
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
