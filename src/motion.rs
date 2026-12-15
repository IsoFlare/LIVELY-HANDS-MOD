//! Reads the player once a tick; frames blend between the last two samples.
use crate::rig::{self, Motion};
use mod_api::{BlockBreakingState, ClientHost};

#[derive(Default, Clone, Copy)]
pub struct Track {
    now: Motion,
    before: Motion,
    last_position: Option<[f64; 3]>,
    last_rotation: Option<[f32; 2]>,
    ticks: u32,
    /// A block is being mined.
    pub breaking: bool,
    /// A fishing hook is out, and a fish is on it.
    pub hook: (bool, bool),
}

fn flag(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

fn wrap(degrees: f32) -> f32 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

impl Track {
    pub fn blend(&self, t: f32) -> Motion {
        let (a, b) = (&self.before, &self.now);
        let mix = |x: f32, y: f32| x + (y - x) * t;
        Motion {
            time: mix(a.time, b.time),
            stride: mix(a.stride, b.stride),
            speed: mix(a.speed, b.speed),
            lift: mix(a.lift, b.lift),
            lag: [mix(a.lag[0], b.lag[0]), mix(a.lag[1], b.lag[1])],
            sneak: mix(a.sneak, b.sneak),
            swim: mix(a.swim, b.swim),
            crawl: mix(a.crawl, b.crawl),
            climb: mix(a.climb, b.climb),
            sprint: mix(a.sprint, b.sprint),
            glide: mix(a.glide, b.glide),
            spin: mix(a.spin, b.spin),
        }
    }

    pub fn sample(&mut self, host: &dyn ClientHost) {
        if self.read(host).is_none() {
            *self = Track::default();
        }
    }

    /// A handful of reads, nothing allocated.
    fn read(&mut self, host: &dyn ClientHost) -> Option<()> {
        let player = host.local_player()?;
        let entity = player.entity();
        let position = entity.position(host)?;
        let rotation = entity.rotation(host)?;
        let grounded = entity.on_ground(host).unwrap_or(true);
        let in_water = entity.is_in_water(host).unwrap_or(false);
        let pose = entity.pose(host);
        let prone = pose == Some("swimming");
        let gliding = pose == Some("fall_flying");
        let climbing = !grounded
            && host.living(entity).and_then(|l| l.is_climbing(host)).unwrap_or(false);
        let sprinting = entity.is_sprinting(host).unwrap_or(false);
        self.breaking = matches!(player.block_breaking(host), Some(BlockBreakingState::Breaking { .. }));
        self.hook = host.client_session().client_fishing_hook().map_or((false, false), |h| (true, h.biting));

        let [mut dx, mut dy, mut dz] = [0.0f64; 3];
        if let Some(last) = self.last_position {
            [dx, dy, dz] = [position[0] - last[0], position[1] - last[1], position[2] - last[2]];
        }
        // A teleport is not a step.
        if dx.abs() + dy.abs() + dz.abs() > 4.0 {
            [dx, dy, dz] = [0.0; 3];
        }
        let flat = ((dx * dx + dz * dz).sqrt()) as f32;
        let turn = self.last_rotation.map_or([0.0, 0.0], |last| {
            [wrap(rotation[0] - last[0]), rotation[1] - last[1]]
        });
        self.last_position = Some(position);
        self.last_rotation = Some(rotation);

        let swimming = prone && in_water;
        let crawling = prone && !in_water;

        self.before = self.now;
        let m = &mut self.now;
        self.ticks = (self.ticks + 1) % 72_000;
        m.time = self.ticks as f32 / 20.0;
        // Keep the blend from running backwards when the clock wraps.
        if m.time < self.before.time {
            self.before.time = m.time;
        }
        let moving = if climbing { (dy.abs() as f32).max(flat) } else { flat };
        m.stride += moving * 2.6;
        // Keep the phase small over a long session; 20 pi fits every multiple used.
        const WRAP: f32 = 20.0 * std::f32::consts::PI;
        if m.stride > WRAP {
            m.stride -= WRAP;
            self.before.stride -= WRAP;
        }
        let walking = if grounded || prone { (flat / 0.215).min(1.7) } else { 0.0 };
        m.speed = rig::ease(m.speed, walking, 0.4);
        let lift = if swimming || climbing || gliding { 0.0 } else { (-dy as f32 * 1.6).clamp(-1.0, 1.0) };
        // Landing: the hands dip past rest before settling.
        let landed = grounded && self.before.lift > 0.25;
        m.lift = if landed { -self.before.lift * 0.8 } else { rig::ease(m.lift, lift, 0.45) };
        m.lag = [rig::ease(m.lag[0], -turn[0], 0.5), rig::ease(m.lag[1], turn[1], 0.5)];
        m.sneak = rig::ease(m.sneak, flag(entity.is_crouching(host).unwrap_or(false)), 0.35);
        m.swim = rig::ease(m.swim, flag(swimming), 0.25);
        m.crawl = rig::ease(m.crawl, flag(crawling), 0.3);
        m.climb = rig::ease(m.climb, flag(climbing), 0.3);
        m.sprint = rig::ease(m.sprint, flag(sprinting && !prone && !gliding), 0.3);
        m.glide = rig::ease(m.glide, flag(gliding), 0.2);
        m.spin = rig::ease(m.spin, flag(pose == Some("spin_attack")), 0.35);
        Some(())
    }
}
