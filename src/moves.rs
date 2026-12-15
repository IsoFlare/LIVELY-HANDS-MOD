//! The swing moves: original keyframes for Lively Hands, chained into combos.
//!
//! Each move is wind up, hit, carry through, bounce back. Numbers are for the
//! right hand; the left mirrors them.
use crate::rig::V;

/// A nudge from the resting hold: movement, then turn in degrees about the grip.
pub type Pose = (V, V);
pub const REST: Pose = ([0.0; 3], [0.0; 3]);

pub struct Move {
    wind: Pose,
    hit: Pose,
    carry: Pose,
    bounce: Pose,
}

const fn m(wind: Pose, hit: Pose, carry: Pose, bounce: Pose) -> Move {
    Move { wind, hit, carry, bounce }
}

/// When the blow lands, as a part of the swing.
pub const HIT: f32 = 0.34;
/// The part of a swing after which the next one may take over.
pub const CHAIN: f32 = 0.55;

// Sword: forehand cut, backhand return, overhead finisher.
const SLASH: [Move; 3] = [
    m(([0.03, 0.07, 0.03], [8.4, -15.4, -22.4]), ([-0.46, -0.04, -0.13], [-46.4, 40.0, 66.0]),
      ([-0.56, -0.10, -0.08], [-52.8, 48.0, 86.0]), ([0.05, -0.03, 0.02], [4.0, -6.0, -8.0])),
    m(([-0.38, 0.03, -0.03], [-11.2, 28.0, 50.4]), ([0.10, 0.04, -0.17], [-48.0, -26.0, -40.0]),
      ([0.18, 0.00, -0.10], [-46.4, -40.0, -62.0]), ([-0.05, 0.02, 0.02], [5.0, 6.0, 8.0])),
    m(([-0.10, 0.18, 0.04], [30.8, -2.8, 4.2]), ([-0.30, -0.08, -0.20], [-68.0, 12.0, 18.0]),
      ([-0.30, -0.10, -0.15], [-68.0, 12.0, 22.0]), ([0.02, 0.05, 0.03], [12.0, -2.0, -3.0])),
];
// Axe: heavy overhead, then a side hack.
const CHOP: [Move; 2] = [
    m(([0.02, 0.16, 0.05], [30.0, -7.0, -12.0]), ([-0.30, -0.06, -0.10], [-38.0, 22.0, 34.0]),
      ([-0.32, -0.10, -0.08], [-46.0, 24.0, 40.0]), ([0.02, 0.05, 0.02], [12.0, -2.0, 0.0])),
    m(([0.04, 0.10, 0.02], [10.0, -21.0, -30.0]), ([-0.42, 0.00, -0.12], [-26.0, 36.0, 66.0]),
      ([-0.48, -0.06, -0.08], [-30.0, 42.0, 78.0]), ([0.05, 0.00, 0.02], [5.0, -5.0, -9.0])),
];
// Pickaxe: a high bite, then a shorter one from the side.
const PICK: [Move; 2] = [
    m(([0.01, 0.13, 0.04], [24.0, -6.0, -8.0]), ([-0.24, -0.02, -0.12], [-44.0, 18.0, 30.0]),
      ([-0.24, -0.06, -0.10], [-50.0, 18.0, 34.0]), ([0.02, 0.06, 0.03], [14.0, -4.0, -4.0])),
    m(([0.02, 0.08, 0.03], [15.0, -13.0, -20.0]), ([-0.30, 0.00, -0.12], [-34.0, 26.0, 48.0]),
      ([-0.30, -0.04, -0.10], [-38.0, 28.0, 52.0]), ([0.03, 0.04, 0.02], [10.0, -4.0, -6.0])),
];
// Shovel: stab down and in, then scoop up and toss.
const DIG: [Move; 2] = [
    m(([0.01, 0.10, 0.05], [14.0, 0.0, -7.0]), ([-0.14, -0.10, -0.21], [-38.4, 6.0, 8.0]),
      ([-0.14, -0.10, -0.20], [-40.0, 6.0, 10.0]), ([-0.06, 0.10, -0.08], [22.0, -4.0, -6.0])),
    m(([0.01, -0.07, -0.03], [-21.0, 0.0, 4.2]), ([-0.12, 0.10, -0.15], [4.8, 12.0, 26.0]),
      ([-0.08, 0.18, -0.08], [22.4, 16.0, 36.0]), ([0.01, -0.03, 0.00], [-6.0, -3.0, -5.0])),
];
// Hoe: reach out, then drag back.
const TILL: [Move; 2] = [
    m(([0.01, 0.11, 0.02], [21.0, -4.2, -5.6]), ([-0.12, -0.06, -0.21], [-48.0, 8.0, 8.0]),
      ([-0.08, -0.10, -0.03], [-43.2, 4.0, 4.0]), ([0.01, 0.03, 0.02], [8.0, 0.0, 0.0])),
    m(([0.03, 0.08, 0.02], [14.0, -14.0, -18.2]), ([-0.26, -0.06, -0.19], [-44.8, 26.0, 32.0]),
      ([-0.14, -0.10, -0.03], [-38.4, 18.0, 22.0]), ([0.02, 0.02, 0.02], [7.0, -3.0, -4.0])),
];
// Thrust: a straight jab, then one across.
const THRUST: [Move; 2] = [
    m(([0.01, -0.01, 0.09], [4.2, -5.6, -4.2]), ([-0.28, 0.12, -0.25], [-17.6, 16.0, 10.0]),
      ([-0.30, 0.12, -0.28], [-19.2, 18.0, 12.0]), ([0.02, -0.02, 0.05], [5.0, -3.0, -2.0])),
    m(([0.04, 0.03, 0.06], [2.8, -16.8, -11.2]), ([-0.40, 0.06, -0.21], [-16.0, 34.0, 30.0]),
      ([-0.44, 0.04, -0.21], [-16.0, 40.0, 36.0]), ([0.04, -0.01, 0.04], [4.0, -6.0, -5.0])),
];
// Place: a quick shove and tap.
const PLACE: [Move; 1] = [
    m(([0.00, 0.01, 0.03], [5.6, 0.0, 0.0]), ([-0.08, -0.05, -0.12], [-19.2, 8.0, 0.0]),
      ([-0.08, -0.07, -0.11], [-22.4, 8.0, 0.0]), ([0.01, 0.02, 0.02], [6.0, -2.0, 0.0])),
];
// Bare fists: straight, then hook. The left fist uses these mirrored.
pub const PUNCH: [Move; 2] = [
    m(([0.04, -0.02, 0.10], [-4.0, -4.0, -4.0]), ([-0.30, 0.26, -0.24], [26.0, 14.0, 10.0]),
      ([-0.32, 0.28, -0.28], [28.0, 16.0, 12.0]), ([0.02, -0.03, 0.03], [-3.0, -3.0, -3.0])),
    m(([0.08, 0.06, 0.04], [0.0, -18.0, -14.0]), ([-0.40, 0.24, -0.16], [26.0, 36.0, 34.0]),
      ([-0.48, 0.22, -0.12], [24.0, 46.0, 44.0]), ([0.04, -0.02, 0.02], [-2.0, -7.0, -6.0])),
];

/// The moves of a swing style (1 to 7, in the settings' order).
pub fn moves(style: usize) -> &'static [Move] {
    match style {
        1 => &SLASH,
        2 => &CHOP,
        3 => &PICK,
        4 => &DIG,
        5 => &TILL,
        6 => &THRUST,
        _ => &PLACE,
    }
}

fn mix(a: Pose, b: Pose, x: f32) -> Pose {
    let f = |p: V, q: V| std::array::from_fn(|i| p[i] + (q[i] - p[i]) * x);
    (f(a.0, b.0), f(a.1, b.1))
}

fn smooth(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

/// Where a move is at `u` (0 to 1), starting from the pose it took over from.
/// A trident is driven point first: draw back, tip it level and lunge.
pub const LUNGE: [Move; 2] = [
    m(([0.04, 0.06, 0.18], [-40.0, 6.0, 0.0]), ([-0.22, 0.12, -0.42], [-62.0, 10.0, -4.0]),
      ([-0.24, 0.12, -0.50], [-66.0, 10.0, -4.0]), ([0.02, -0.02, 0.03], [5.0, -2.0, 0.0])),
    m(([0.08, 0.16, 0.12], [-48.0, 0.0, 12.0]), ([-0.30, 0.04, -0.40], [-72.0, 16.0, 8.0]),
      ([-0.32, 0.02, -0.46], [-76.0, 16.0, 8.0]), ([0.02, -0.02, 0.02], [5.0, -2.0, -2.0])),
];

pub fn sample(mv: &Move, from: Pose, u: f32) -> Pose {
    let part = |a: f32, b: f32| ((u - a) / (b - a)).clamp(0.0, 1.0);
    if u < 0.15 {
        // Quick to coil, easing into the top.
        let x = 1.0 - part(0.0, 0.15);
        mix(from, mv.wind, 1.0 - x * x)
    } else if u < HIT {
        // Speeds up all the way into the hit.
        let x = part(0.15, HIT);
        mix(mv.wind, mv.hit, x * x * x)
    } else if u < 0.55 {
        // Hangs at the end of the blow: what makes it feel heavy.
        let x = 1.0 - part(HIT, 0.55);
        mix(mv.hit, mv.carry, 1.0 - x * x * x)
    } else if u < 0.82 {
        mix(mv.carry, mv.bounce, smooth(part(0.55, 0.82)))
    } else {
        mix(mv.bounce, REST, smooth(part(0.82, 1.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_move_is_continuous_and_ends_at_rest() {
        let all = (1..=7).flat_map(|s| moves(s).iter()).chain(PUNCH.iter());
        for mv in all {
            let mut last = sample(mv, REST, 0.0);
            assert_eq!(last, REST);
            for i in 1..=2000 {
                let now = sample(mv, REST, i as f32 / 2000.0);
                for a in 0..3 {
                    assert!((now.0[a] - last.0[a]).abs() < 0.01 && (now.1[a] - last.1[a]).abs() < 1.5, "jump at {i}");
                }
                last = now;
            }
            assert_eq!(last, REST);
        }
    }
}
