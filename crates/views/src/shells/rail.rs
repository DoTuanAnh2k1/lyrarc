//! The queue beside Now playing's lyrics with its rows folded away: the covers of the songs that
//! play next, one under the other, each playing its song when clicked.

use gpui::prelude::*;

use gpui::accesskit::Role;
use gpui::{App, Entity, Pixels, SharedString, Window, div, px};
use state::{Playback, QueuePosition};
use ui::{ActiveTheme as _, Artwork, Perch, Tipped as _};

/// How wide a cover of the rail is, and how far it stands from the next.
pub(super) const COVER: Pixels = px(44.);
const GAP: Pixels = px(12.);

/// The covers of the songs that play next, as many as stand in `height`.
#[derive(IntoElement)]
pub(super) struct CoverRail {
    playback: Entity<Playback>,
    height: Pixels,
}

impl CoverRail {
    pub(super) fn new(playback: Entity<Playback>, height: Pixels) -> Self {
        Self { playback, height }
    }
}

impl RenderOnce for CoverRail {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let listing = self.playback.read(cx).shown_queue(cx);
        let room = (self.height / (COVER + GAP)).floor().max(0.) as usize;
        let shown = listing.sections.upcoming.min(room);
        let covers = (0..shown)
            .filter_map(|at| {
                let position = QueuePosition::Upcoming(at);
                let track = listing.track(position, cx)?;
                let (uid, pick) = (listing.uid(position, cx), listing.remote_pick(position, cx));
                let name = SharedString::from(format!("{} · {}", track.name, track.artists));
                let playback = self.playback.clone();
                Some(
                    div()
                        .id(("rail-cover", at))
                        .role(Role::Button)
                        .aria_label(name.clone())
                        .aria_position_in_set(at + 1)
                        .aria_size_of_set(shown)
                        .flex_none()
                        .cursor_pointer()
                        .rounded(theme.radius)
                        .hover(|this| this.opacity(0.75))
                        .tip_label(name, Perch::Trailing)
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            playback.update(cx, |playback, cx| match (&pick, &uid) {
                                (Some(pick), _) => playback.jump_remote_queue(pick, cx),
                                (None, Some(uid)) => playback.play_queue(uid, cx),
                                (None, None) => {}
                            });
                        })
                        .child(Artwork::new(track.cover).size(COVER)),
                )
            })
            .collect::<Vec<_>>();

        div()
            .id("fullscreen-cover-rail")
            .role(Role::List)
            .aria_label(i18n::t!("queue-title"))
            .flex()
            .flex_col()
            .items_center()
            .gap(GAP)
            .children(covers)
    }
}
