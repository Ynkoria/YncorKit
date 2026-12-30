use super::settings::{ColorStyle, Fill, Guard, Ink, Special};
use super::zones::Zone;
use crate::style::{highlight_color, mix, surface_color};
use yncorkit_colors::{Color, contrast};
use yncorkit_platform::bar::{Front, WindowsLook};

pub const LIGHT: u32 = 0xffffff;
pub const DARK: u32 = 0x17181c;
const UNKNOWN: u32 = 0x26272c;
const STEPS: u32 = 20;
const STAY: f32 = 1.25;
const STRONGEST: f32 = 0.9;
pub const FALL: f32 = 0.6;

#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    Empty,
    Plain { first: u32, second: u32, angle: f32, alpha: f32 },
    Tones(Vec<u32>),
    Glow { tones: Vec<u32>, base: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    pub body: Body,
    pub zones: Vec<Zone>,
    pub veil: (u32, f32),
    pub ink: u32,
    pub accent: u32,
    pub highlight: u32,
    pub has_edge: bool,
    pub light: Option<u32>,
    pub has_border: bool,
}

pub struct Around<'a> {
    pub front: Front,
    pub tones: &'a [u32],
    pub zones: &'a [Zone],
    pub windows: WindowsLook,
    pub last_ink: u32,
    pub is_lifted: bool,
    pub is_plain: bool,
}

pub fn used_fill(style: &ColorStyle, front: Front, is_lifted: bool, is_plain: bool) -> Fill {
    let special = match front {
        Front::Desktop => style.on_desktop,
        Front::Filling => style.on_filled,
        Front::Window => Special::Same,
    };
    let fill = match special {
        Special::Same => style.fill,
        Special::Clear => Fill::Clear,
        Special::Solid => Fill::Solid,
        Special::Glass => Fill::Glass,
    };
    match fill {
        _ if is_plain => Fill::Theme,
        Fill::Clear if is_lifted => Fill::Windows,
        fill => fill,
    }
}

pub fn surface(style: &ColorStyle, around: &Around) -> Surface {
    let fill = used_fill(style, around.front, around.is_lifted, around.is_plain);
    let alpha = style.opacity as f32 / 100.;
    let plain = |first, second, angle| Body::Plain { first, second, angle, alpha };
    let (body, backs) = match fill {
        Fill::Windows => {
            let color = around.windows.color;
            (Body::Plain { first: color, second: color, angle: 0., alpha: 1. }, vec![color])
        }
        Fill::Ambience => {
            let base = mix(around.windows.color, 0, style.dim as f32 / 100.);
            let part = style.glow as f32 / 100. * STRONGEST;
            let tones: Vec<_> = around.tones.iter().map(|tone| mix(base, *tone, part)).collect();
            let far = tones.iter().map(|tone| mix(*tone, base, FALL));
            let backs = tones.iter().copied().chain(far).chain([base]).collect();
            (Body::Glow { tones, base }, backs)
        }
        Fill::Soft => (Body::Tones(around.tones.to_vec()), around.tones.to_vec()),
        Fill::Theme => {
            let color = surface_color();
            (Body::Plain { first: color, second: color, angle: 0., alpha: 1. }, vec![color])
        }
        Fill::Solid => (plain(style.first, style.first, 0.), over(&[style.first], around.tones, alpha)),
        Fill::Gradient => {
            let colors = [style.first, style.second];
            (plain(style.first, style.second, style.angle as f32), over(&colors, around.tones, alpha))
        }
        Fill::Glass => {
            let alpha = 0.25 + 0.5 * alpha;
            let body = Body::Plain { first: style.first, second: style.first, angle: 0., alpha };
            (body, over(&[style.first], around.tones, alpha))
        }
        Fill::Clear => (Body::Empty, around.tones.to_vec()),
    };
    let backs = if backs.is_empty() { vec![UNKNOWN] } else { backs };
    let ink = match style.ink {
        _ if around.is_plain => chosen_ink(&backs, 0),
        Ink::Auto => chosen_ink(&backs, around.last_ink),
        _ => fixed_ink(style),
    };
    let shade = shade_of(ink);
    let least = if fill == Fill::Soft { style.dim as f32 / 100. } else { 0. };
    let zones = if fill == Fill::Clear { around.zones.to_vec() } else { Vec::new() };
    let veil = if zones.is_empty() { guarded(&backs, ink, shade, least, style.guard) } else { 0. };
    let own = around.windows.accent.filter(|_| matches!(fill, Fill::Windows | Fill::Ambience));
    let highlight = own.unwrap_or_else(highlight_color);
    let middle = mix(average(&backs), shade, veil);
    let accent = accent_on(middle, ink, highlight);
    Surface {
        body,
        zones,
        veil: (shade, veil),
        ink,
        accent,
        highlight,
        has_edge: fill == Fill::Windows,
        light: style.has_light.then(|| style.light.unwrap_or(highlight)),
        has_border: style.has_border || around.is_plain,
    }
}

pub fn shade_of(ink: u32) -> u32 {
    if is_light(ink) { 0x000000 } else { 0xffffff }
}

pub fn fixed_ink(style: &ColorStyle) -> u32 {
    match style.ink {
        Ink::Dark => DARK,
        Ink::Own => style.own_ink,
        _ => LIGHT,
    }
}

pub fn accent_on(back: u32, ink: u32, highlight: u32) -> u32 {
    if difference(highlight, back) >= 2.5 { highlight } else { ink }
}

pub fn best_ink(back: u32, last: u32) -> u32 {
    chosen_ink(&[back], last)
}

fn over(colors: &[u32], tones: &[u32], alpha: f32) -> Vec<u32> {
    if tones.is_empty() || alpha >= 0.99 {
        return colors.to_vec();
    }
    let behind = average(tones);
    colors.iter().map(|color| mix(behind, *color, alpha)).collect()
}

pub fn guarded(backs: &[u32], ink: u32, shade: u32, least: f32, guard: Guard) -> f32 {
    let wanted = match guard {
        Guard::Off => return least,
        Guard::Balanced => 4.5,
        Guard::High => 7.,
    };
    let worst = |part: f32| {
        backs.iter().map(|back| difference(ink, mix(*back, shade, part))).fold(f32::MAX, f32::min)
    };
    (0..=STEPS)
        .map(|step| least + (0.92 - least).max(0.) * step as f32 / STEPS as f32)
        .find(|part| worst(*part) >= wanted)
        .unwrap_or(0.92_f32.max(least))
}

fn chosen_ink(backs: &[u32], last: u32) -> u32 {
    let middle = average(backs);
    let [light, dark] = [LIGHT, DARK].map(|ink| difference(ink, middle));
    let (light, dark) = match last {
        LIGHT => (light * STAY, dark),
        DARK => (light, dark * STAY),
        _ => (light, dark),
    };
    if light * 1.5 >= dark { LIGHT } else { DARK }
}

pub fn is_light(color: u32) -> bool {
    difference(color, 0x000000) > difference(color, 0xffffff)
}

pub fn difference(first: u32, second: u32) -> f32 {
    contrast(Color::from(first), Color::from(second))
}

pub fn average(colors: &[u32]) -> u32 {
    let count = colors.len().max(1) as u32;
    let channel = |shift: u32| colors.iter().map(|color| color >> shift & 0xff).sum::<u32>() / count;
    channel(16) << 16 | channel(8) << 8 | channel(0)
}

pub fn part_of(tones: &[u32], from: f32, to: f32) -> Vec<u32> {
    if tones.is_empty() {
        return Vec::new();
    }
    let last = tones.len() - 1;
    let place = |part: f32| part.clamp(0., 1.) * last as f32;
    let at = |place: f32| {
        let first = place as usize;
        mix(tones[first], tones[(first + 1).min(last)], place - first as f32)
    };
    let (from, to) = (place(from), place(to).max(place(from)));
    let count = ((to - from).round() as usize).clamp(1, last.max(1)) + 1;
    (0..count).map(|step| at(from + (to - from) * step as f32 / (count - 1) as f32)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn around(tones: &[u32]) -> Around<'_> {
        let windows = WindowsLook::default();
        Around { front: Front::Window, tones, zones: &[], windows, last_ink: 0, is_lifted: false, is_plain: false }
    }

    #[test]
    fn writing_is_readable_on_every_color() {
        for guard in [Guard::Balanced, Guard::High] {
            let least = if guard == Guard::High { 6.9 } else { 4.45 };
            for fill in [Fill::Soft, Fill::Clear, Fill::Ambience] {
                for color in [0x000000, 0xffffff, 0x808080, 0xff0000, 0xffff00, 0x3060ff, 0x9a9a40] {
                    let style = ColorStyle { fill, guard, ..ColorStyle::default() };
                    let tones = [color, mix(color, 0x808080, 0.3)];
                    let made = surface(&style, &around(&tones));
                    let tones = match &made.body {
                        Body::Glow { tones, base } => vec![tones[0], tones[1], *base],
                        _ => tones.to_vec(),
                    };
                    for tone in tones {
                        let seen = mix(tone, made.veil.0, made.veil.1);
                        assert!(difference(made.ink, seen) >= least, "{fill:?} {color:06x}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_soft_bar_keeps_the_color_of_a_dark_window() {
        let style = ColorStyle { fill: Fill::Soft, ..ColorStyle::default() };
        assert_eq!(surface(&style, &around(&[0x1c1b22; 8])).veil.1, 0.);
        let unguarded = ColorStyle { guard: Guard::Off, ..style };
        assert_eq!(surface(&unguarded, &around(&[0xffff00; 8])).veil.1, 0.);
    }

    #[test]
    fn special_places_have_their_own_fill() {
        let style = ColorStyle { on_desktop: Special::Clear, on_filled: Special::Solid, ..ColorStyle::default() };
        let at = |front| used_fill(&style, front, false, false);
        assert_eq!([Front::Desktop, Front::Filling, Front::Window].map(at), [Fill::Clear, Fill::Solid, Fill::Windows]);
        assert_eq!(used_fill(&style, Front::Desktop, true, false), Fill::Windows);
        assert_eq!(used_fill(&style, Front::Desktop, true, true), Fill::Theme);
    }

    #[test]
    fn a_bar_like_windows_takes_its_colors() {
        let windows = WindowsLook { color: 0x792216, accent: Some(0xed9771), is_light: false };
        let made = surface(&ColorStyle::default(), &Around { windows, ..around(&[0xffffff]) });
        assert_eq!((made.ink, made.accent, made.veil.1), (LIGHT, 0xed9771, 0.));
        assert!(matches!(made.body, Body::Plain { first: 0x792216, .. }));
        let light = WindowsLook { color: 0xeeeeee, accent: None, is_light: true };
        assert_eq!(surface(&ColorStyle::default(), &Around { windows: light, ..around(&[]) }).ink, DARK);
    }

    #[test]
    fn the_ambience_lies_over_the_color_of_windows() {
        let windows = WindowsLook { color: 0x202020, accent: Some(0xed9771), is_light: false };
        let around = Around { windows, ..around(&[0xc03020; 4]) };
        let glow = |glow| {
            let style = ColorStyle { fill: Fill::Ambience, glow, ..ColorStyle::default() };
            match surface(&style, &around).body {
                Body::Glow { tones, base: 0x202020 } => tones[0] >> 16,
                _ => 0,
            }
        };
        assert!(glow(100) > glow(50) && glow(50) > 0x20);
        let style = ColorStyle { fill: Fill::Ambience, ..ColorStyle::default() };
        assert_eq!(surface(&style, &around).accent, 0xed9771);
    }

    #[test]
    fn a_piece_takes_its_own_part_of_the_line() {
        let tones = [0x000000, 0x202020, 0x404040, 0x606060, 0x808080];
        assert_eq!(part_of(&tones, 0., 1.), tones);
        assert_eq!(part_of(&tones, 0.5, 1.), tones[2..]);
        assert!(part_of(&[], 0., 1.).is_empty());
        assert_eq!(part_of(&tones, 0.25, 0.25), [0x202020, 0x202020]);
    }

    #[test]
    fn the_ink_does_not_flicker_between_two_tones() {
        let style = ColorStyle { fill: Fill::Soft, ..ColorStyle::default() };
        let mut last = 0;
        let mut changes = 0;
        for turn in 0..40 {
            let tone = if turn % 2 == 0 { 0x9c9c9c } else { 0xa2a2a2 };
            let ink = surface(&style, &Around { last_ink: last, ..around(&[tone]) }).ink;
            changes += usize::from(last != 0 && ink != last);
            last = ink;
        }
        assert_eq!(changes, 0);
    }
}
