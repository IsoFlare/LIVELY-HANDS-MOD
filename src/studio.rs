//! The Animation Studio: looping clips that drive the hands you are holding, so every
//! change can be watched on the real item. The clock is the Studio's own, so it can be
//! paused, restarted and sped up without touching the game's time.
use crate::rig::Use;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    Idle,
    Walk,
    Sprint,
    Attack,
    Charge,
    Throw,
    Block,
    Jump,
    Switch,
}

impl Clip {
    pub fn label(self) -> &'static str {
        match self {
            Clip::Idle => "Idle",
            Clip::Walk => "Walk",
            Clip::Sprint => "Sprint",
            Clip::Attack => "Attack",
            Clip::Charge => "Charge",
            Clip::Throw => "Throw",
            Clip::Block => "Block",
            Clip::Jump => "Jump",
            Clip::Switch => "Switch",
        }
    }
}

pub const ITEMS: [&str; 4] = ["Spear", "Trident", "Shield", "Moves"];
/// The slowest and fastest a clip can play, and the weakest and strongest it can be.
pub const SPEEDS: (f32, f32) = (0.25, 2.0);
pub const POWERS: (f32, f32) = (0.25, 2.0);
pub const STEP: f32 = 0.25;

pub fn clips(item: usize) -> &'static [Clip] {
    use Clip::*;
    match item {
        0 => &[Idle, Walk, Sprint, Attack],
        1 => &[Idle, Walk, Charge, Throw],
        2 => &[Idle, Walk, Block, Sprint],
        _ => &[Walk, Sprint, Jump, Switch],
    }
}

/// What the hands are asked to do at one moment of a clip.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
    pub walk: bool,
    pub sprint: bool,
    pub stride: f32,
    pub lift: f32,
    pub lower: f32,
    pub poke: bool,
    pub used: Option<Use>,
}

/// Seconds before a clip starts again.
pub fn period(clip: Clip) -> f32 {
    match clip {
        Clip::Attack => 1.4,
        Clip::Charge => 3.8,
        Clip::Throw => 1.8,
        Clip::Block => 2.4,
        Clip::Jump | Clip::Switch => 1.6,
        Clip::Idle | Clip::Walk | Clip::Sprint => 1.0,
    }
}

/// The clip at `clock` seconds; `before` is the clock one frame earlier (an attack starts when a cycle begins).
pub fn drive(clip: Clip, clock: f32, before: f32) -> Drive {
    let period = period(clip);
    let p = clock.rem_euclid(period);
    let mut d = Drive::default();
    match clip {
        Clip::Idle => {}
        Clip::Walk | Clip::Sprint => {
            d.walk = true;
            d.sprint = clip == Clip::Sprint;
            d.stride = clock * 11.0;
        }
        Clip::Attack => d.poke = (before / period).floor() < (clock / period).floor(),
        // Drawn back slowly, held with the tension, then let go: the throw follows.
        Clip::Charge => {
            if p < 2.8 {
                d.used = Some(Use::Trident { ticks: (p / 1.8).min(1.0) * 40.0 });
            }
        }
        Clip::Throw => {
            if p < 0.6 {
                d.used = Some(Use::Trident { ticks: p / 0.6 * 14.0 });
            }
        }
        Clip::Block => {
            if (0.2..1.5).contains(&p) {
                d.used = Some(Use::Block);
            }
        }
        Clip::Jump => {
            if p < 0.8 {
                d.lift = (p / 0.8 * std::f32::consts::PI).sin() * 0.45;
            }
        }
        Clip::Switch => {
            if p < 0.6 {
                d.lower = 1.0 - (p / 0.3 - 1.0).abs();
            }
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_offers_four_distinct_clips() {
        for item in 0..ITEMS.len() {
            let list = clips(item);
            assert_eq!(list.len(), 4);
            for (i, a) in list.iter().enumerate() {
                assert!(!list[i + 1..].contains(a), "{item} repeats {a:?}");
            }
        }
    }

    #[test]
    fn an_attack_starts_once_per_cycle_and_at_a_restart() {
        let p = period(Clip::Attack);
        let mut before = -1.0;
        let mut pokes = 0;
        let mut clock = 0.0;
        while clock < p * 3.0 - 0.01 {
            pokes += usize::from(drive(Clip::Attack, clock, before).poke);
            before = clock;
            clock += 1.0 / 60.0;
        }
        assert_eq!(pokes, 3);
        // Paused: the clock does not move and nothing starts again.
        assert!(!drive(Clip::Attack, 0.7, 0.7).poke);
    }

    #[test]
    fn charging_draws_back_holds_then_lets_go() {
        let ticks = |t| match drive(Clip::Charge, t, t).used {
            Some(Use::Trident { ticks }) => Some(ticks),
            _ => None,
        };
        assert!(ticks(0.5).unwrap() < ticks(1.5).unwrap());
        assert_eq!(ticks(2.2), ticks(2.7));
        assert_eq!(ticks(3.2), None);
        // A throw is let go above the game's minimum pull.
        assert!(matches!(drive(Clip::Throw, 0.59, 0.58).used, Some(Use::Trident { ticks }) if ticks > 8.0));
        assert_eq!(drive(Clip::Throw, 0.7, 0.69).used, None);
    }

    #[test]
    fn a_block_is_raised_and_lowered_and_jumps_stay_small() {
        assert_eq!(drive(Clip::Block, 0.1, 0.1).used, None);
        assert_eq!(drive(Clip::Block, 1.0, 1.0).used, Some(Use::Block));
        assert_eq!(drive(Clip::Block, 2.0, 2.0).used, None);
        for i in 0..200 {
            let t = i as f32 * 0.01;
            let d = drive(Clip::Jump, t, t);
            assert!((0.0..=0.451).contains(&d.lift));
            let s = drive(Clip::Switch, t, t);
            assert!((0.0..=1.0).contains(&s.lower));
        }
        let w = drive(Clip::Sprint, 2.0, 2.0);
        assert!(w.walk && w.sprint && w.stride > 0.0);
    }
}
