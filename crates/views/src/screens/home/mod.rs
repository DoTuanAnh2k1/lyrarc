use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, Entity, FocusHandle, Focusable as _, Pixels, Point,
    Render, ScrollHandle, SpringConfig, WeakEntity, Window, div, px,
};
use i18n::t;
use input::{SEARCH_CONTEXT, SearchQueue};
use music::Track;
use state::{Hit, Network, Picked as _, Playback, Search, Sonora};
use ui::{
    Activate, ActiveTheme as _, Button, Card, Deck, Deselect, Dismiss, Input, Label, Popup,
    Scrollbar, Scroller, SelectNext, SelectPrevious, Sprung, Submit, Text, clock, snapped, spring,
    tabular,
};

use crate::chrome::{Chrome, Sides};
use crate::shared::hits::{HitActions as _, HitCard as _};
use crate::shared::menus::ItemMenu;
use crate::shared::page::bring_into_view;
use crate::shared::tracks::{PlaybackStatus, playback_status};
use crate::shared::trouble;

/// The widest the field and the songs under it grow.
const COLUMN: Pixels = px(720.);
/// How far down the window the field stands while nothing is typed, as a share of its height.
const REST: f32 = 0.28;
/// The field rising to the top as a search starts, and sinking back once it is cleared.
const LIFT: SpringConfig = spring(0.32, 0.);
/// How close the lift comes to its end before it counts as landed.
const LIFT_REST: f32 = 1e-3;
/// How tall the band is where songs fade out as they scroll up under the field.
const FADE: Pixels = px(12.);
const ROW_GAP: f32 = 0.25;
/// How many placeholder rows stand in while the first songs load.
const WAITING: usize = 6;

/// A menu opened from a song: its own on a right click, or only the playlists it can go in from
/// its add button.
#[derive(Clone)]
enum SongMenu {
    Whole(Box<Track>),
    Playlists(Box<Track>),
}

/// The home page: one field that finds songs as it is typed in, each ready to play or to add to
/// a playlist.
pub(crate) struct HomeView {
    input: Entity<Input>,
    search: Entity<Search>,
    /// The text the field last held, so a change of caret is not taken for typing.
    typed: String,
    playback: Entity<Playback>,
    playback_status: PlaybackStatus,
    scrollbar: Entity<Scrollbar>,
    menus: ItemMenu,
    context_menu: Option<(SongMenu, Point<Pixels>)>,
    focus: FocusHandle,
    /// The song the arrow keys are on.
    cursor: Option<usize>,
    /// How far the field stands from the top, from 0 up there to 1 at rest.
    drop: Sprung,
}

impl HomeView {
    pub(crate) fn new(
        search: Entity<Search>,
        playback: Entity<Playback>,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            Input::new("search-placeholder", cx)
                .name("common-search")
                .icon("icons/search.svg")
                .clearable()
        });
        cx.observe(&input, |this, input, cx| {
            let query = input.read(cx).text().to_owned();
            if query == this.typed {
                return;
            }
            this.typed = query;
            this.cursor = None;
            this.scrollbar
                .read(cx)
                .scroll()
                .set_offset(Point::default());
            this.ask(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&search, |this, search, cx| {
            let found = search.read(cx).songs().count();
            this.cursor = this.cursor.filter(|&at| at < found);
            cx.notify();
        })
        .detach();
        let chrome = Chrome::entity(cx);
        cx.observe(&chrome, |_, _, cx| cx.notify()).detach();
        let library = Sonora::global(cx).library.clone();
        cx.observe(&library, |_, _, cx| cx.notify()).detach();
        let current_playback = playback_status(&playback, cx);
        cx.observe(&playback, |this, playback, cx| {
            if this.playback_status.changed(&playback, cx) {
                cx.notify();
            }
        })
        .detach();

        let me = cx.entity_id();
        let playlist_scrollbar = cx.new(|_| Scrollbar::inset().watching(me));

        Self {
            input,
            search,
            typed: String::new(),
            playback,
            playback_status: current_playback,
            scrollbar: cx.new(|_| Scrollbar::new(ScrollHandle::new()).watching(me)),
            menus: ItemMenu::new(playlist_scrollbar, cx),
            context_menu: None,
            focus: cx.focus_handle(),
            cursor: None,
            drop: Sprung::at(1.),
        }
    }

    /// Puts the keyboard in the field.
    pub(crate) fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Searches for what is typed, which also asks again after a failure.
    fn ask(&self, cx: &mut Context<Self>) {
        self.search
            .update(cx, |search, cx| search.ask(&self.typed, cx));
    }

    fn typing(&self, window: &Window, cx: &App) -> bool {
        self.input.read(cx).focus_handle(cx).is_focused(window)
    }

    /// Hands the keyboard to the page once a song started, so Space pauses it and F opens Now
    /// playing instead of typing into the field.
    fn leave_field(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.typing(window, cx) || !self.focus.contains_focused(window, cx) {
            window.focus(&self.focus, cx);
        }
    }

    fn song(&self, at: usize, cx: &App) -> Option<Hit> {
        self.search.read(cx).songs().nth(at).cloned()
    }

    fn select_next(&mut self, _: &SelectNext, window: &mut Window, cx: &mut Context<Self>) {
        let Some(last) = self.search.read(cx).songs().count().checked_sub(1) else {
            return;
        };
        self.place(self.cursor.map_or(0, |at| (at + 1).min(last)), window, cx);
    }

    fn select_previous(&mut self, _: &SelectPrevious, window: &mut Window, cx: &mut Context<Self>) {
        match self.cursor {
            Some(0) => {
                self.cursor = None;
                self.focus(window, cx);
                cx.notify();
            }
            Some(at) => self.place(at - 1, window, cx),
            None => {}
        }
    }

    /// Puts the arrow keys on song `at` and scrolls it into view.
    fn place(&mut self, at: usize, window: &Window, cx: &mut Context<Self>) {
        self.cursor = Some(at);
        let theme = cx.theme();
        let height = snapped(theme.metrics.list_row, window);
        let top = (height + theme.font_size * ROW_GAP) * at as f32;
        bring_into_view(self.scrollbar.read(cx).scroll(), top, height);
        cx.notify();
    }

    /// Enter in the field: the song the arrow keys are on, or else the best match.
    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        self.play(self.cursor.unwrap_or(0), window, cx);
    }

    fn activate(&mut self, _: &Activate, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(at) = self.cursor {
            self.play(at, window, cx);
        }
    }

    fn play(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(hit) = self.song(at, cx) else {
            return;
        };
        hit.toggle(&self.playback, cx);
        self.leave_field(window, cx);
    }

    /// Shift+Enter: queues the song Enter would play.
    fn queue(&mut self, _: &SearchQueue, _: &mut Window, cx: &mut Context<Self>) {
        let Some(hit) = self.song(self.cursor.unwrap_or(0), cx) else {
            return;
        };
        let Hit::Song(track) = &hit else {
            return;
        };
        let track = track.as_ref().clone();
        hit.remember(cx);
        self.playback
            .update(cx, |playback, cx| playback.enqueue(track, cx));
    }

    /// Escape among the songs goes back to the field.
    fn deselect(&mut self, _: &Deselect, window: &mut Window, cx: &mut Context<Self>) {
        self.cursor = None;
        self.focus(window, cx);
        cx.notify();
    }

    /// Escape in the field lets go of it. Anywhere else it goes on to the workspace.
    fn dismiss(&mut self, _: &Dismiss, window: &mut Window, cx: &mut Context<Self>) {
        match self.typing(window, cx) {
            true => window.focus(&self.focus, cx),
            false => cx.propagate(),
        }
    }

    fn open_menu(&mut self, menu: SongMenu, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.menus.reset(cx);
        self.context_menu = Some((menu, at));
        cx.notify();
    }

    fn menu(&self, cx: &Context<Self>) -> Option<Popup> {
        let (menu, at) = self.context_menu.as_ref()?;
        let menu = match menu {
            SongMenu::Whole(track) => self.menus.for_track(track, cx),
            SongMenu::Playlists(track) => self.menus.playlists_for(track, cx)?,
        };
        Some(
            Popup::new(*at, menu).on_close(cx.listener(|this, _, _, cx| {
                this.context_menu = None;
                cx.notify();
            })),
        )
    }

    /// Why there are no songs to show for what is typed, with a button that asks again.
    fn failure(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if Sonora::global(cx).session.read(cx).local_only() {
            return None;
        }
        let reason = match Network::lost(cx) {
            true => None,
            false => Some(self.search.read(cx).error()?.to_owned()),
        };
        let home = cx.entity().downgrade();

        Some(
            trouble::lost(
                "home-lost",
                t!("trouble-not-loaded"),
                reason.as_deref(),
                move |_, _, cx| {
                    home.update(cx, |this, cx| this.ask(cx)).ok();
                },
                cx,
            )
            .size_full()
            .into_any_element(),
        )
    }

    fn row(&self, at: usize, total: usize, me: &WeakEntity<Self>, cx: &App) -> Option<Card> {
        let theme = cx.theme();
        let hit = self.search.read(cx).songs().nth(at)?;
        let Hit::Song(track) = hit else {
            return None;
        };
        let current = track.id.is_some() && track.id == self.playback_status.0;
        let chosen = self.cursor == Some(at);
        let start = |me: &WeakEntity<Self>| {
            let me = me.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                me.update(cx, |this, cx| this.play(at, window, cx)).ok();
            }
        };
        let (adds, added) = (me.clone(), track.clone());
        let (asks, asked) = (me.clone(), track.clone());
        let add = Button::new(("home-add", at))
            .ghost()
            .small()
            .icon("icons/plus.svg")
            .tooltip("home-add-to-playlist")
            .on_click(move |event, _, cx| {
                cx.stop_propagation();
                let menu = SongMenu::Playlists(added.clone());
                adds.update(cx, |this, cx| this.open_menu(menu, event.position(), cx))
                    .ok();
            });
        let trailing = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .child(
                div()
                    .text_size(theme.text(Text::Small))
                    .text_color(theme.muted_foreground)
                    .font_features(tabular())
                    .child(clock(track.duration)),
            )
            .child(add);

        Some(
            hit.card(at, false, current, cx)
                .play(current && self.playback_status.1 == Some(true), start(me))
                .press(start(me))
                .menu(move |event, window, cx| {
                    window.prevent_default();
                    let menu = SongMenu::Whole(asked.clone());
                    asks.update(cx, |this, cx| this.open_menu(menu, event.position, cx))
                        .ok();
                })
                .trailing(trailing)
                .chosen(chosen)
                .aria_position_in_set(at + 1)
                .aria_size_of_set(total)
                .when(chosen, |card| {
                    card.aria_selected(true).aria_active_descendant()
                }),
        )
    }

    /// The songs found for what is typed, or what stands in for them.
    fn songs(&self, gutter: Sides, window: &Window, cx: &Context<Self>) -> AnyElement {
        let search = self.search.read(cx);
        let total = search.songs().count();
        if total == 0 {
            if let Some(failure) = self.failure(cx) {
                return div()
                    .id("home-failure")
                    .role(Role::Alert)
                    .flex_1()
                    .min_h_0()
                    .child(failure)
                    .into_any_element();
            }
            let body = div().flex().flex_col().gap_1().map(|this| gutter.pad(this));
            return match search.is_loading() {
                true => body
                    .children((0..WAITING).map(|at| Card::skeleton(("home-waiting", at))))
                    .into_any_element(),
                false => body
                    .child(
                        Label::new(t!("search-no-matches"))
                            .vacant()
                            .status("home-empty"),
                    )
                    .into_any_element(),
            };
        }

        let theme = cx.theme();
        let row = snapped(theme.metrics.list_row, window);
        let me = cx.entity().downgrade();
        let deck = Deck::new("home-songs-deck")
            .rows((0..total).map(|_| row))
            .gap(theme.font_size * ROW_GAP)
            .draw(move |at, _, cx| {
                me.upgrade()
                    .and_then(|view| view.read(cx).row(at, total, &me, cx))
                    .map_or_else(|| div().into_any_element(), IntoElement::into_any_element)
            });

        div()
            .id("home-songs")
            .role(Role::ListBox)
            .aria_label(t!("search-results"))
            .flex_1()
            .min_h_0()
            .child(
                Scroller::new("home-songs-scroll", &self.scrollbar)
                    .bottom_inset(Chrome::track_bottom(cx))
                    .fade_top(FADE)
                    .map(|this| gutter.pad(this))
                    .pb(theme.metrics.inset)
                    .child(deck),
            )
            .into_any_element()
    }

    /// The page with the keys the field and the songs under it share.
    fn keys(&self, cx: &Context<Self>) -> Div {
        div()
            .key_context(SEARCH_CONTEXT)
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_previous))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::activate))
            .on_action(cx.listener(Self::queue))
            .on_action(cx.listener(Self::deselect))
            .on_action(cx.listener(Self::dismiss))
            .track_focus(&self.focus)
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let session = Sonora::global(cx).session.read(cx);
        if session.local_only() && session.local_paths().is_empty() && !session.scanning() {
            return div()
                .size_full()
                .child(crate::shared::local::unconfigured("home-local-folder", cx))
                .into_any_element();
        }

        let inset = cx.theme().metrics.inset;
        let spare = Chrome::page(window, cx) - inset * 2. - COLUMN;
        let gutter = Chrome::sides(inset + spare.max(Pixels::ZERO) / 2., window, cx);
        let asked = !self.typed.trim().is_empty();
        let rest = match asked {
            true => 0.,
            false => 1.,
        };
        let drop = self.drop.follow(rest, LIFT, LIFT_REST, window, cx);

        self.keys(cx)
            .flex()
            .flex_col()
            .size_full()
            .gap_4()
            .pt(inset + window.viewport_size().height * REST * drop.max(0.))
            .child(
                div()
                    .flex_none()
                    .map(|this| gutter.pad(this))
                    .child(self.input.clone()),
            )
            .when(asked, |this| this.child(self.songs(gutter, window, cx)))
            .children(self.menu(cx))
            .into_any_element()
    }
}
