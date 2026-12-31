//! The song's cover in Now playing and the sound around it. The cover jolts with the bass, and waves
//! run out from it at every hit, as they do on water. It is a view of its own, so all of this moves
//! without redrawing the player.

use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    BorderStyle, Bounds, BoxShadow, Context, Hsla, Pixels, Point, SharedString, SpringConfig,
    SpringState, Task, Window, canvas, div, px, quad, size,
};
use state::{Beat, Pulse};
use ui::{Artwork, Motion, Motioned as _, mix};

use crate::shared::animation;

/// The room the page keeps free around the cover for the sound, as a share of the cover's width, and
/// how far its light and waves may reach over the page's own gaps, past which they are cut.
pub(super) const REACH: f32 = 0.13;
pub(super) const SPILL: f32 = 0.34;
/// How much the hardest hit widens the cover.
const JOLT: f32 = 0.09;
/// How much of the lightness the lyrics take the cover's colours at is left here, where nothing has
/// to be read and the colour can show.
const DEEP: f32 = 0.82;
/// The light the cover throws on the page, at rest and what a hit adds, and how far it is blurred,
/// as a share of the cover's width.
const GLOW: [f32; 2] = [0.14, 0.46];
const GLOW_BLUR: [f32; 2] = [0.045, 0.05];
/// The waves that run out from the cover at a hit: how many follow one another, how much later each
/// one leaves as a share of its run, and how much of the strength of the one before it has.
const WAVES: usize = 3;
const BEHIND: f32 = 0.16;
const WEAKER: f32 = 0.6;
/// How long a wave runs, how far it gets as a share of the cover's width, how thick it is as it
/// leaves and as it fades, and how much of its colour it starts with.
const RUN: Duration = Duration::from_millis(850);
const RUN_REACH: f32 = 0.26;
const WAVE_WIDTH: [Pixels; 2] = [px(3.5), px(1.)];
const WAVE_INK: f32 = 0.75;
/// How long the cover takes to jump to a hit and to settle after it.
const JUMP: Duration = Duration::from_millis(10);
const SETTLE: Duration = Duration::from_millis(45);
/// The longest gap between two frames that still counts as one step.
const STALL: Duration = Duration::from_millis(250);
/// The sound coming into view as the music starts and leaving as it stops.
const COME: SpringConfig = ui::spring(0.5, 0.);
const GO: SpringConfig = ui::spring(0.35, 0.);
/// How far from its target a value still counts as having reached it.
const REST: f32 = 1e-3;
/// How many ticks of the shared 120 Hz clock pass between two frames of the sound: 60 a second
/// while the cover jolts, and half as many while only its waves run out, which move slowly enough.
const PACE: u32 = 2;
const EASY_PACE: u32 = 4;
/// How long after a hit the cover still jolts.
const JOLTING: Duration = Duration::from_millis(130);
/// How often a song that makes no sound is listened to again.
const LISTEN: Duration = Duration::from_millis(250);
/// What stands in the middle: the cover's pictures, from the smallest to the largest.
#[derive(Clone, PartialEq)]
pub(super) struct Face {
    pub(super) small: Option<SharedString>,
    pub(super) large: Option<SharedString>,
    pub(super) full: Option<SharedString>,
    /// Moves on with every change of the larger pictures, which fade in anew.
    pub(super) revision: usize,
    /// Whether a larger picture is on its way.
    pub(super) waiting: bool,
    pub(super) side: Pixels,
    pub(super) radius: Pixels,
    /// How far past the cover the view reaches on every side.
    pub(super) margin: Pixels,
    pub(super) colours: (Hsla, Hsla),
    /// Whether the song plays with its sound shown.
    pub(super) sounds: bool,
}

pub(super) struct Halo {
    face: Option<Face>,
    beat: Option<Beat>,
    /// How far the sound has come into view, from 0 to 1.
    presence: SpringState,
    punch: f32,
    kicks: Option<u32>,
    /// When each hit whose waves still run was.
    hits: Vec<Instant>,
    stepped: Option<Instant>,
    /// Waits for the next frame of the sound.
    pace: Option<Task<()>>,
}

impl Halo {
    pub(super) fn new() -> Self {
        Self {
            face: None,
            beat: None,
            presence: resting(0.),
            punch: 0.,
            kicks: None,
            hits: Vec::new(),
            stepped: None,
            pace: None,
        }
    }

    /// Sets what is drawn and the beat it moves to, answering whether what is drawn changed.
    pub(super) fn set(&mut self, face: Face, beat: Option<Beat>) -> bool {
        self.beat = beat;
        let changed = self.face.as_ref() != Some(&face);
        self.face = Some(face);
        changed
    }

    /// Moves the sound on to now. Answers how long to wait before the next step, which is nothing
    /// while it moves, or `None` once nothing can move it any more.
    fn step(&mut self, sounds: bool) -> Option<Duration> {
        let now = Instant::now();
        let since = (self.stepped.replace(now))
            .map(|last| now.duration_since(last))
            .filter(|since| *since < STALL)
            .unwrap_or_default();
        let beat = self.beat.clone().filter(|_| sounds);
        let pulse = beat.as_ref().map(Beat::look).unwrap_or_default();

        let share = |over: Duration| 1. - (-since.as_secs_f32() / over.as_secs_f32()).exp();
        self.punch += (pulse.punch - self.punch)
            * match pulse.punch > self.punch {
                true => share(JUMP),
                false => share(SETTLE),
            };
        let whole = RUN.mul_f32(1. + (WAVES - 1) as f32 * BEHIND);
        self.hits.retain(|hit| now.duration_since(*hit) < whole);
        if self.hit(pulse) {
            self.hits.push(now);
        }

        let (target, spring) = match pulse.sounding {
            true => (1., COME),
            false => (0., GO),
        };
        let presence = spring.step(self.presence, target, since.as_secs_f32());
        self.presence = match spring.is_settled(presence, target, REST) {
            true => resting(target),
            false => presence,
        };
        match (pulse.sounding || self.presence != resting(0.), sounds) {
            (true, _) => Some(Duration::ZERO),
            (false, true) if beat.is_some() => Some(LISTEN),
            (false, _) => {
                self.stepped = None;
                self.kicks = None;
                None
            }
        }
    }

    /// How many ticks to wait for the next frame of the sound.
    fn pace_now(&self) -> u32 {
        match (self.hits.last()).is_some_and(|hit| hit.elapsed() < JOLTING) {
            true => PACE,
            false => EASY_PACE,
        }
    }

    /// Whether the bass hit since the last frame, which the first look at it cannot tell.
    fn hit(&mut self, pulse: Pulse) -> bool {
        (self.kicks.replace(pulse.kicks)).is_some_and(|before| before != pulse.kicks)
            && pulse.sounding
    }
}

impl Render for Halo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(face) = self.face.clone() else {
            return div();
        };
        self.pace = self.step(face.sounds).map(|wait| {
            let timer = match wait.is_zero() {
                true => animation::next(self.pace_now(), cx),
                false => cx.background_executor().timer(wait),
            };
            cx.spawn(async move |this, cx| {
                timer.await;
                this.update(cx, |_, cx| cx.notify()).ok();
            })
        });

        let presence = self.presence.position.clamp(0., 1.);
        let punch = self.punch * presence;
        let scale = 1. + JOLT * punch;
        let deep = |colour: Hsla| Hsla {
            l: colour.l * DEEP,
            ..colour
        };
        let (lead, trail) = (deep(face.colours.0), deep(face.colours.1));
        let whole = face.side + face.margin * 2.;
        let rounded = |url: Option<SharedString>| {
            Artwork::new(url).size(face.side).corner_radius(face.radius)
        };
        div()
            .relative()
            .size(whole)
            .when(presence > 0., |this| {
                let waves = Waves {
                    side: face.side,
                    radius: face.radius,
                    colours: (lead, trail),
                    presence,
                    hits: self
                        .hits
                        .iter()
                        .map(|hit| hit.elapsed().as_secs_f32() / RUN.as_secs_f32())
                        .collect(),
                };
                this.child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| waves.paint(bounds.center(), window),
                    )
                    .absolute()
                    .inset_0(),
                )
            })
            .child(
                div()
                    .absolute()
                    .top(face.margin)
                    .left(face.margin)
                    .size(face.side)
                    .rounded(face.radius)
                    .when(scale > 1. + REST * JOLT, |this| this.layer_scale(scale))
                    .when(presence > 0., |this| {
                        let ink = GLOW[0] + GLOW[1] * punch;
                        let blur = face.side * (GLOW_BLUR[0] + GLOW_BLUR[1] * punch);
                        this.shadow(vec![
                            BoxShadow::new(px(0.), px(0.), lead.opacity(ink * presence))
                                .blur_radius(blur),
                        ])
                    })
                    .child(rounded(face.small.clone()).soft(face.waiting))
                    .children(
                        [("cover-large", face.large), ("cover-full", face.full)]
                            .into_iter()
                            .filter_map(|(layer, url)| {
                                let picture = rounded(Some(url?)).overlay();
                                Some(div().absolute().top_0().left_0().child(picture).motion(
                                    (layer, face.revision),
                                    Motion::Slow,
                                    |art, t| art.opacity(t),
                                ))
                            }),
                    ),
            )
    }
}

/// The waves of one frame.
struct Waves {
    side: Pixels,
    radius: Pixels,
    /// The colour a wave leaves in and the one it fades out in.
    colours: (Hsla, Hsla),
    presence: f32,
    /// How long ago each hit was, as shares of the run of a wave.
    hits: Vec<f32>,
}

impl Waves {
    fn paint(&self, centre: Point<Pixels>, window: &mut Window) {
        let (lead, trail) = self.colours;
        let waves = (self.hits.iter()).flat_map(|hit| (0..WAVES).filter_map(|at| wave(*hit, at)));
        for (gone, ink) in waves {
            let out = self.side * RUN_REACH * ui::ease_out_cubic(gone);
            let side = self.side + out * 2.;
            window.paint_quad(quad(
                Bounds::centered_at(centre, size(side, side)),
                self.radius + out,
                gpui::transparent_black(),
                WAVE_WIDTH[0] + (WAVE_WIDTH[1] - WAVE_WIDTH[0]) * gone,
                mix(lead, trail, gone).opacity(ink * self.presence),
                BorderStyle::default(),
            ));
        }
    }
}

/// How far the wave that left as number `at` after a hit has run, from 0 at the cover to 1, and how
/// much of its colour is left. `None` before it leaves and once it is gone.
fn wave(hit: f32, at: usize) -> Option<(f32, f32)> {
    let gone = hit - at as f32 * BEHIND;
    (0. ..1.).contains(&gone).then(|| {
        (
            gone,
            WAVE_INK * WEAKER.powi(at as i32) * (1. - gone).powi(2),
        )
    })
}

const fn resting(position: f32) -> SpringState {
    SpringState {
        position,
        velocity: 0.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_leave_one_after_another_and_all_fade_out() {
        assert_eq!(wave(0., 0), Some((0., WAVE_INK)));
        assert_eq!(wave(0., 1), None);
        let (first, second) = (wave(0.5, 0).unwrap(), wave(0.5, 1).unwrap());
        assert!(first.0 > second.0);
        let last = 1.01 + (WAVES - 1) as f32 * BEHIND;
        assert!((0..WAVES).all(|at| wave(last, at).is_none()));
    }
}
