use super::settings::{ColorStyle, Guard, Ink};
use super::surface::{Surface, accent_on, best_ink, difference, fixed_ink, guarded, shade_of};
use crate::style::mix;
use yncorkit_platform::bar::Region;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub from: f32,
    pub to: f32,
    pub color: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub ink: u32,
    pub accent: u32,
    pub plate: Option<u32>,
}

pub fn zones(regions: &[Region], scale: f32) -> Vec<Zone> {
    let zone = |region: &Region| Zone {
        from: region.from as f32 / scale,
        to: region.to as f32 / scale,
        color: region.color,
    };
    regions.iter().map(zone).collect()
}

pub fn paint_at(style: &ColorStyle, surface: &Surface, place: Option<(f32, f32)>, last_ink: u32) -> Paint {
    let usual = Paint { ink: surface.ink, accent: surface.accent, plate: None };
    let Some((from, to)) = place else {
        return usual;
    };
    let width = |zone: &Zone| zone.to.min(to) - zone.from.max(from);
    let under: Vec<_> = surface.zones.iter().filter(|zone| width(zone) > 0.).collect();
    let Some(widest) = under.iter().max_by(|first, second| width(first).total_cmp(&width(second))) else {
        return usual;
    };
    let ink = match style.ink {
        Ink::Auto => best_ink(widest.color, last_ink),
        _ => fixed_ink(style),
    };
    let least = match style.guard {
        Guard::Off => 0.,
        Guard::Balanced => 3.,
        Guard::High => 4.5,
    };
    let is_hard = under.iter().any(|zone| difference(ink, zone.color) < least);
    let plate = is_hard.then(|| {
        let shade = shade_of(ink);
        mix(widest.color, shade, guarded(&[widest.color], ink, shade, 0., style.guard))
    });
    Paint { ink, accent: accent_on(plate.unwrap_or(widest.color), ink, surface.highlight), plate }
}

pub fn toward(shown: &[Region], wanted: &[Region]) -> Vec<Region> {
    let width = |regions: &[Region]| regions.last().map_or(0, |region| region.to);
    if width(shown) != width(wanted) {
        return wanted.to_vec();
    }
    let mut edges: Vec<i32> = shown.iter().chain(wanted).flat_map(|region| [region.from, region.to]).collect();
    edges.sort_unstable();
    edges.dedup();
    let at = |regions: &[Region], place: i32| {
        regions.iter().find(|region| place < region.to).map_or(0, |region| region.color)
    };
    let mut made: Vec<Region> = Vec::new();
    for pair in edges.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let color = nearer(at(shown, from), at(wanted, from));
        match made.last_mut() {
            Some(last) if last.color == color && !wanted.iter().any(|region| region.from == from) => last.to = to,
            _ => made.push(Region { from, to, color }),
        }
    }
    made
}

pub fn nearer(shown: u32, wanted: u32) -> u32 {
    stepped(shown, wanted, |way| if way.abs() < 8 { way } else { way * 5 / 8 })
}

pub fn drifting(shown: &[u32], wanted: &[u32]) -> Vec<u32> {
    if shown.len() != wanted.len() {
        return wanted.to_vec();
    }
    let step = |way: i32| if way.abs() < 8 { way.signum() } else { way / 8 };
    shown.iter().zip(wanted).map(|(shown, wanted)| stepped(*shown, *wanted, step)).collect()
}

pub fn is_near(shown: &[u32], wanted: &[u32], room: u32) -> bool {
    let is_near = |(shown, wanted): (&u32, &u32)| {
        [16, 8, 0].into_iter().all(|shift| (shown >> shift & 0xff).abs_diff(wanted >> shift & 0xff) <= room)
    };
    shown.len() == wanted.len() && shown.iter().zip(wanted).all(is_near)
}

fn stepped(shown: u32, wanted: u32, step: impl Fn(i32) -> i32) -> u32 {
    let channel = |shift: u32| {
        let [from, to] = [shown, wanted].map(|color| (color >> shift & 0xff) as i32);
        ((from + step(to - from)) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

#[cfg(test)]
mod tests {
    use super::super::surface::{Around, Body, DARK, LIGHT, surface};
    use super::*;
    use crate::taskbar::settings::Fill;
    use yncorkit_platform::bar::{Front, WindowsLook};

    fn region(from: i32, to: i32, color: u32) -> Region {
        Region { from, to, color }
    }

    fn made(style: &ColorStyle, regions: &[Region]) -> Surface {
        let zones = zones(regions, 1.);
        let around = Around {
            front: Front::Window,
            tones: &[],
            zones: &zones,
            windows: WindowsLook::default(),
            last_ink: 0,
            is_lifted: false,
            is_plain: false,
        };
        surface(style, &around)
    }

    #[test]
    fn a_clear_bar_knows_the_colors_behind_it() {
        let style = ColorStyle { fill: Fill::Clear, ..ColorStyle::default() };
        let regions = [region(0, 282, 0x1f1f1f), region(282, 1920, 0x191919)];
        let surface = made(&style, &regions);
        assert_eq!((&surface.body, &surface.zones), (&Body::Empty, &zones(&regions, 1.)));
        assert_eq!(surface.veil.1, 0.);
    }

    #[test]
    fn writing_follows_the_zone_under_it() {
        let style = ColorStyle { fill: Fill::Clear, ..ColorStyle::default() };
        let surface = made(&style, &[region(0, 100, 0xffffff), region(100, 200, 0x101010)]);
        let at = |from, to| paint_at(&style, &surface, Some((from, to)), 0);
        assert_eq!((at(10., 60.).ink, at(10., 60.).plate), (DARK, None));
        assert_eq!((at(120., 160.).ink, at(120., 160.).plate), (LIGHT, None));
        assert_eq!((at(60., 180.).ink, at(60., 180.).plate), (LIGHT, Some(0x101010)));
        let bare = ColorStyle { guard: Guard::Off, ..style.clone() };
        assert_eq!(paint_at(&bare, &surface, Some((60., 180.)), 0).plate, None);
        assert_eq!(paint_at(&style, &surface, None, 0).plate, None);
    }

    #[test]
    fn the_glow_drifts_slowly_and_arrives() {
        let wanted = [0xff8000, 0x102030];
        let mut shown = vec![0x000000, 0xffffff];
        assert!(is_near(&shown, &[0x030303, 0xfcfcfc], 3) && !is_near(&shown, &wanted, 3));
        let mut steps = 0;
        while shown != wanted && steps < 100 {
            shown = drifting(&shown, &wanted);
            steps += 1;
        }
        assert!((15..45).contains(&steps), "{steps}");
        assert_eq!(drifting(&[], &wanted), wanted);
    }

    #[test]
    fn colors_flow_and_edges_stay_sharp() {
        let wanted = vec![region(0, 50, 0xff8000), region(50, 200, 0x102030)];
        let mut shown = vec![region(0, 120, 0x000000), region(120, 200, 0xffffff)];
        assert_eq!(toward(&shown[..1], &wanted), wanted);
        let mut steps = 0;
        while shown != wanted && steps < 20 {
            shown = toward(&shown, &wanted);
            assert_eq!((shown[0].from, shown[shown.len() - 1].to), (0, 200));
            steps += 1;
        }
        assert!((2..9).contains(&steps));
    }
}
