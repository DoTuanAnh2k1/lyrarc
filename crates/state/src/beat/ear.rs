//! Finds the beat in the samples. The bass is followed twice, once closely and once slowly, and what
//! the first rises above the second is a hit. Both are measured against the loudest hit of the last
//! few seconds, so a quiet song moves as much as a loud one.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::time::Duration;

/// The highest note that counts as bass, in hertz: a kick drum and a bass guitar's low strings.
const BASS: f32 = 110.;
/// How long the close follower takes to rise to a hit and to let go of it.
const RISE: Duration = Duration::from_millis(3);
const FALL: Duration = Duration::from_millis(130);
/// How long the slow follower takes to get used to a hum.
const SETTLE: Duration = Duration::from_millis(700);
/// How long the loudest hit is remembered.
const MEMORY: Duration = Duration::from_secs(6);
/// The bass under which nothing counts as a hit, so silence and noise stay still.
const FLOOR: f32 = 0.004;
/// How much of the loudest hit is already a full one.
const FULL: f32 = 0.7;
/// The punch that counts as a hit, the one it has to fall under before the next, and the least time
/// between two, which is a beat of 330 a minute.
const HIT: f32 = 0.45;
const REARM: f32 = 0.3;
const APART: Duration = Duration::from_millis(180);

/// How loud the loudest sound of the last few seconds is brought to, and the most it is raised by to
/// get there, so noise in a silent stretch stays noise.
const LEVEL: f32 = 0.6;
const RAISE: f32 = 300.;

/// What an [`Ear`] made of one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Felt {
    pub(super) punch: f32,
    /// Whether the bass just hit.
    pub(super) kick: bool,
}

/// Follows the bass of a stream of stereo frames.
pub(super) struct Ear {
    rate: f32,
    low: [f32; 2],
    close: f32,
    slow: f32,
    peak: f32,
    armed: bool,
    /// How many frames ago the bass last hit.
    since: u32,
}

/// Brings a stream to the same loudness whatever volume it plays at.
pub(super) struct Leveller {
    peak: f32,
    fade: f32,
}

/// Holds frames back for as long as the speakers do, so what is seen matches what is heard.
pub(super) struct Lag {
    waiting: VecDeque<[f32; 2]>,
    length: usize,
}

impl Ear {
    pub(super) fn new(rate: u32) -> Self {
        Self {
            rate: rate.max(1) as f32,
            low: [0.; 2],
            close: 0.,
            slow: 0.,
            peak: 0.,
            armed: true,
            since: u32::MAX,
        }
    }

    pub(super) fn hear(&mut self, [left, right]: [f32; 2]) -> Felt {
        let share = |over: Duration| 1. - (-1. / (over.as_secs_f32() * self.rate)).exp();
        let bass = 1. - (-TAU * BASS / self.rate).exp();
        self.low[0] += ((left + right) / 2. - self.low[0]) * bass;
        self.low[1] += (self.low[0] - self.low[1]) * bass;
        let heard = self.low[1].abs();

        self.close += (heard - self.close)
            * match heard > self.close {
                true => share(RISE),
                false => share(FALL),
            };
        self.slow += (self.close - self.slow) * share(SETTLE);
        let rise = (self.close - self.slow).max(0.);
        self.peak = (self.peak * (1. - share(MEMORY))).max(rise);
        let punch = (rise / (self.peak.max(FLOOR) * FULL)).min(1.);

        self.since = self.since.saturating_add(1);
        self.armed |= punch < REARM;
        let kick = self.armed && punch > HIT && self.since as f32 > APART.as_secs_f32() * self.rate;
        if kick {
            self.armed = false;
            self.since = 0;
        }
        Felt { punch, kick }
    }
}

impl Leveller {
    pub(super) fn new(rate: u32) -> Self {
        Self {
            peak: 0.,
            fade: (-1. / (MEMORY.as_secs_f32() * rate.max(1) as f32)).exp(),
        }
    }

    pub(super) fn level(&mut self, [left, right]: [f32; 2]) -> [f32; 2] {
        self.peak = (self.peak * self.fade).max(left.abs()).max(right.abs());
        let raise = (LEVEL / self.peak.max(LEVEL / RAISE)).min(RAISE);
        [left * raise, right * raise]
    }
}

impl Lag {
    pub(super) fn new(behind: Duration, rate: u32) -> Self {
        let length = (behind.as_secs_f32() * rate as f32) as usize;
        Self {
            waiting: VecDeque::with_capacity(length + 1),
            length,
        }
    }

    /// Takes `frame` in and lets the one out that is heard now, silence until there is one.
    pub(super) fn pass(&mut self, frame: [f32; 2]) -> [f32; 2] {
        self.waiting.push_back(frame);
        match self.waiting.len() > self.length {
            true => self.waiting.pop_front().unwrap_or_default(),
            false => [0.; 2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// How often `song` hits over `seconds`, after the first one, which any start of a sound is.
    fn kicks(seconds: u32, song: impl Fn(f32) -> f32) -> usize {
        let mut ear = Ear::new(RATE);
        (0..RATE * (seconds + 1))
            .map(|at| {
                let time = at as f32 / RATE as f32;
                (time, ear.hear([song(time); 2]))
            })
            .filter(|(time, felt)| *time > 1. && felt.kick)
            .count()
    }

    fn drum(time: f32) -> f32 {
        let since = time % 0.5;
        0.6 * (-since * 14.).exp() * (TAU * 60. * since).sin()
    }

    #[test]
    fn counts_every_drum_hit_once_however_loud() {
        assert_eq!(kicks(4, drum), 8);
        assert_eq!(kicks(4, |time| drum(time) * 0.1), 8);
        // a melody over the drums is not a beat of its own
        assert_eq!(
            kicks(4, |time| drum(time) + 0.3 * (TAU * 880. * time).sin()),
            8
        );
    }

    #[test]
    fn a_steady_hum_and_silence_are_no_beat() {
        assert_eq!(kicks(4, |time| 0.5 * (TAU * 60. * time).sin()), 0);
        assert_eq!(kicks(4, |_| 0.), 0);
    }

    #[test]
    fn a_quiet_song_is_as_loud_as_a_loud_one_and_noise_stays_noise() {
        let loudest = |song: &dyn Fn(f32) -> f32| {
            let mut leveller = Leveller::new(RATE);
            (0..RATE)
                .map(|at| leveller.level([song(at as f32 / RATE as f32); 2])[0].abs())
                .fold(0., f32::max)
        };
        let tone = |time: f32| (TAU * 440. * time).sin();
        assert!((loudest(&tone) - LEVEL).abs() < 0.01);
        assert!((loudest(&|time| tone(time) * 0.01) - LEVEL).abs() < 0.01);
        assert!(loudest(&|time| tone(time) * 0.00001) < 0.01);
    }

    #[test]
    fn lag_lets_frames_out_as_late_as_asked() {
        let mut lag = Lag::new(Duration::from_millis(1), 3_000);
        let out = (1..=5)
            .map(|at| lag.pass([at as f32; 2])[0])
            .collect::<Vec<_>>();
        assert_eq!(out, [0., 0., 0., 1., 2.]);
        assert_eq!(Lag::new(Duration::ZERO, 3_000).pass([7.; 2]), [7.; 2]);
    }
}
