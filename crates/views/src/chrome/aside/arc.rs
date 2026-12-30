//! The curve Now playing's lyrics ride. The sung line stands at its crest, furthest from the cover,
//! and every other line falls back towards the cover along a circle centred on the cover's side. A
//! line lights as a whole here, in the two colours of the cover, rather than word by word.

use gpui::prelude::*;

use gpui::{Div, HighlightStyle, Hsla, Pixels, SharedString, StyledText, div};
use music::Voice;
use ui::mix;

use super::verse::hugs_end;

/// How far down the view the sung line stands, as a share of its height.
pub(super) const PIN: f32 = 0.4;
/// How blurred the lines furthest from the sung one are, relative to the verse size. The curve and
/// the colour already set the sung line apart, so the rest stay readable.
pub(super) const BLUR: f32 = 0.045;
/// How far the crest stands out from the lines at the edges, as shares of the view's height and
/// width. The smaller of the two decides, so a narrow panel keeps room for the words.
const BEND_TALL: f32 = 0.23;
const BEND_WIDE: f32 = 0.18;
/// The radius of the circle, as a share of the view's height.
const RADIUS: f32 = 0.6;
/// How far from the crest a line stands at the end of the curve, as a share of the view's height.
const REACH: f32 = 0.5;
/// How much larger than a resting line the sung one is set.
const GROWTH: f32 = 0.2;
/// The longest row a line is broken to, in sizes of the sung line. A wide view leaves the rest free
/// rather than stretching a line across it.
const MEASURE: f32 = 15.;
/// The saturation the colours of a cover are kept within, so a dull cover still tints the words
/// and a loud one stays readable.
const SATURATION: std::ops::RangeInclusive<f32> = 0.4..=0.92;
/// How light the two colours are set over a dark page and over a light one.
const LEAD_LIGHT: [f32; 2] = [0.85, 0.34];
const TRAIL_LIGHT: [f32; 2] = [0.77, 0.42];

/// The curve of a sheet of a known size.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arc {
    /// Where the middle of the sung line stands, from the top of the view.
    crest: Pixels,
    height: Pixels,
    bend: Pixels,
}

impl Arc {
    /// The curve of a view `width` by `height` whose lines are `line` tall.
    pub(super) fn of(width: Pixels, height: Pixels, line: Pixels) -> Self {
        Self {
            crest: height * PIN + line / 2.,
            height,
            bend: (height * BEND_TALL)
                .min(width * BEND_WIDE)
                .max(Pixels::ZERO)
                .round(),
        }
    }

    /// How far the crest stands out, which the words of every line have to leave free.
    pub(super) fn bend(&self) -> Pixels {
        self.bend
    }

    /// How far out a line whose middle stands `middle` from the top of the view is drawn, from
    /// nothing at the ends of the curve to the whole bend at its crest.
    pub(super) fn indent(&self, middle: Pixels) -> Pixels {
        if self.height <= Pixels::ZERO {
            return self.bend;
        }
        let along = (middle - self.crest) / self.height;
        let share = 1. - fall(along) / fall(REACH);
        self.bend * share.clamp(0., 1.)
    }
}

/// How far a circle of `RADIUS` has fallen back from its crest `along` the view.
fn fall(along: f32) -> f32 {
    let across = (along / RADIUS).clamp(-1., 1.);
    1. - (1. - across * across).sqrt()
}

/// The size the sung line of a sheet of `verse` sized lines is set at.
pub(super) fn sung_size(verse: Pixels) -> Pixels {
    (verse * (1. + GROWTH)).round()
}

/// The longest row lines sung at `size` are broken to in a view with `room` for the words.
pub(super) fn measure(room: Pixels, size: Pixels) -> Pixels {
    room.min(size * MEASURE)
}

/// How far the whole curve stands in so the sung line, which it bends out by `bend`, sits in the
/// middle of the view, given how wide each line is and the `room` the bend leaves them. It goes by
/// how wide the lines are on the whole, since one long line would keep the rest to the side, and
/// always leaves that longest one its room.
pub(super) fn lead(lines: impl Iterator<Item = Pixels>, room: Pixels, bend: Pixels) -> Pixels {
    let (count, whole, widest) = lines.fold(
        (0_usize, Pixels::ZERO, Pixels::ZERO),
        |(count, whole, widest), line| (count + 1, whole + line, widest.max(line)),
    );
    if count == 0 {
        return Pixels::ZERO;
    }
    let typical = whole / count as f32;
    ((room - typical - bend) / 2.)
        .min(room - widest)
        .max(Pixels::ZERO)
        .round()
}

/// The two colours a lit line runs through and how far it is lit, from 0 at rest to 1 sung.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lit {
    lead: Hsla,
    trail: Hsla,
    share: f32,
}

impl Lit {
    /// The colours of the cover `theme` is tinted by. A cover with one colour runs from it towards
    /// the page's own text, and one with none leaves the text as it is.
    pub(super) fn of(theme: &ui::Theme) -> Self {
        let dark = theme.background.l < 0.5;
        let vivid = |tint: Hsla, [on_dark, on_light]: [f32; 2]| Hsla {
            h: tint.h,
            s: tint.s.clamp(*SATURATION.start(), *SATURATION.end()),
            l: match dark {
                true => on_dark,
                false => on_light,
            },
            a: 1.,
        };
        let lead = theme
            .tint
            .map_or(theme.foreground, |tint| vivid(tint, LEAD_LIGHT));
        let trail = match (theme.tint, theme.tint_secondary) {
            (Some(_), Some(second)) => vivid(second, TRAIL_LIGHT),
            _ => mix(lead, theme.foreground, 0.6),
        };
        Self {
            lead,
            trail,
            share: 1.,
        }
    }

    /// The same colours lit `share` of the way.
    pub(super) fn lit(self, share: f32) -> Self {
        Self {
            share: share.clamp(0., 1.),
            ..self
        }
    }

    /// The colour `along` the line, over a line that rests in `resting`.
    fn colour(&self, along: f32, resting: Hsla) -> Hsla {
        mix(resting, mix(self.lead, self.trail, along), self.share)
    }
}

/// The two colours the cover `theme` is tinted by gives the lyrics, for what else moves with them.
pub(crate) fn cover_colours(theme: &ui::Theme) -> (Hsla, Hsla) {
    let lit = Lit::of(theme);
    (lit.lead, lit.trail)
}

/// The rows of a line already broken to the sheet, lit as `lit` says over the `resting` colour. The
/// colours run on from one row to the next.
pub(super) fn lit_lane(
    rows: &[SharedString],
    voice: Voice,
    mirrored: bool,
    lit: Lit,
    resting: Hsla,
) -> Div {
    let letters = rows.iter().map(|row| row.chars().count()).sum::<usize>();
    let last = letters.saturating_sub(1).max(1) as f32;
    let mut passed = 0.;
    div().flex().flex_col().children(rows.iter().map(|row| {
        let highlights = row
            .char_indices()
            .map(|(at, letter)| {
                let colour = lit.colour(passed / last, resting);
                passed += 1.;
                (at..at + letter.len_utf8(), HighlightStyle::color(colour))
            })
            .collect::<Vec<_>>();
        div()
            .w_full()
            .whitespace_nowrap()
            .when(hugs_end(voice, mirrored), |this| this.text_right())
            .child(StyledText::new(row.clone()).with_highlights(highlights))
    }))
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::*;

    fn arc() -> Arc {
        Arc::of(px(600.), px(800.), px(40.))
    }

    #[test]
    fn sung_line_stands_furthest_out() {
        let arc = arc();
        let crest = px(800.) * PIN + px(20.);
        assert_eq!(arc.indent(crest), arc.bend());
        assert!(arc.indent(crest - px(100.)) < arc.bend());
        assert!(arc.indent(crest + px(100.)) < arc.bend());
    }

    #[test]
    fn lines_fall_back_faster_the_further_they_are() {
        let arc = arc();
        let crest = px(800.) * PIN + px(20.);
        let near = arc.indent(crest) - arc.indent(crest + px(100.));
        let far = arc.indent(crest + px(100.)) - arc.indent(crest + px(200.));
        assert!(far > near);
    }

    #[test]
    fn curve_never_leaves_the_panel() {
        let arc = arc();
        for middle in [-2000., -10., 0., 800., 5000.] {
            let indent = arc.indent(px(middle));
            assert!(indent >= Pixels::ZERO && indent <= arc.bend());
        }
        // a view not laid out yet has no height to curve over
        assert_eq!(
            Arc::of(px(0.), px(0.), px(40.)).indent(px(10.)),
            Pixels::ZERO
        );
    }

    #[test]
    fn sung_line_stands_in_the_middle_of_the_view() {
        let (room, bend) = (px(1000.), px(100.));
        let aside = lead([px(600.); 3].into_iter(), room, bend);
        assert_eq!(aside + bend + px(300.), (room + bend) / 2.);
        // the longest line keeps its room, however short the others are
        assert_eq!(lead([px(300.), px(950.)].into_iter(), room, bend), px(50.));
        assert_eq!(lead([px(1200.)].into_iter(), room, bend), Pixels::ZERO);
        assert_eq!(lead(std::iter::empty(), room, bend), Pixels::ZERO);
    }

    #[test]
    fn a_line_at_rest_keeps_its_own_colour() {
        let theme = ui::Theme::for_kind(ui::ThemeKind::Dark);
        let resting = theme.muted_foreground;
        let drawn = Lit::of(&theme).lit(0.).colour(0.5, resting);
        assert!((drawn.l - resting.l).abs() < 0.01);
    }
}
