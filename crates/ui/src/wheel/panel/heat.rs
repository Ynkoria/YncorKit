use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;
use super::graph::{Series, graph};
use super::rows;
use super::system::System;
use yncorkit_platform::heat::{Heat, Part};

const GRAPH_HEIGHT: f32 = 62.;
const HOTTEST: f32 = 100.;
const ACROSS: usize = 2;

#[derive(Default)]
pub struct Warmth {
    readings: Vec<(Heat, Series)>,
}

impl Warmth {
    pub fn add(&mut self, heat: Vec<Heat>) {
        let mut earlier = std::mem::take(&mut self.readings);
        for (index, heat) in heat.into_iter().enumerate() {
            let is_same = earlier.get(index).is_some_and(|(known, _)| {
                (known.part, &known.name) == (heat.part, &heat.name)
            });
            let mut series = match earlier.get_mut(index).filter(|_| is_same) {
                Some((_, series)) => std::mem::take(series),
                None => Series::default(),
            };
            if let Some(degrees) = heat.degrees {
                series.add(degrees / HOTTEST);
            }
            self.readings.push((heat, series));
        }
    }
}

fn picture(part: Part) -> (Svg, &'static str) {
    match part {
        Part::Processor => (icon!("chip"), "system.processor"),
        Part::Graphics => (icon!("display"), "system.graphics"),
        Part::Disk => (icon!("disk"), "system.storage"),
    }
}

fn warning_color(part: Part, degrees: f32) -> u32 {
    let (warm, hot) = if part == Part::Disk { (60., 70.) } else { (75., 85.) };
    if degrees >= hot {
        alert_color()
    } else if degrees >= warm {
        caution_color()
    } else {
        good_color()
    }
}

pub fn heat_rows(system: &System, main: &MainWindow, color: u32) -> Vec<Div> {
    let mut known = Vec::new();
    let mut unknown = Vec::new();
    for (heat, series) in &system.warmth.readings {
        match heat.degrees {
            Some(degrees) => known.push(heat_tile(heat, degrees, series, main, color)),
            None => unknown.push(unknown_row(heat, main)),
        }
    }
    let mut lines = Vec::new();
    let mut tiles = known.into_iter().peekable();
    while tiles.peek().is_some() {
        lines.push(rows::tiles().children(tiles.by_ref().take(ACROSS)));
    }
    lines.extend(unknown);
    lines
}

fn heat_tile(heat: &Heat, degrees: f32, series: &Series, main: &MainWindow, color: u32) -> Div {
    let (icon, name) = picture(heat.part);
    let light = warning_color(heat.part, degrees);
    let value = main.counted_text("system.degrees", degrees.round() as usize);
    let heading = div()
        .flex()
        .items_center()
        .gap(px(7.))
        .child(icon.flex_shrink_0().size(px(17.)).text_color(rgb(color)))
        .child(title(13., main.text(name)).truncate());
    let numbers = div()
        .flex()
        .items_center()
        .gap(px(9.))
        .child(title(24., value))
        .child(div().size(px(9.)).rounded_full().bg(rgb(light)));
    rows::tile()
        .child(heading)
        .child(rows::faint(11.5).truncate().child(SharedString::from(heat.name.clone())))
        .child(numbers)
        .child(div().h(px(GRAPH_HEIGHT)).mt(px(6.)).child(graph(series.clone(), 1., light)))
}

fn unknown_row(heat: &Heat, main: &MainWindow) -> Div {
    let (icon, name) = picture(heat.part);
    let (reason, name) = match heat.part {
        Part::Processor => ("system.needs_driver", main.text(name)),
        _ => ("system.gives_no_heat", format!("{} • {}", main.text(name), heat.name).into()),
    };
    rows::row(icon, muted_color(), name, main.text(reason))
        .child(rows::faint(12.5).flex_shrink_0().child(main.text("system.unreadable")))
}

#[cfg(test)]
mod tests {
    use super::{Heat, Part, Warmth};

    #[test]
    fn the_history_belongs_to_one_part() {
        let heat = |name: &str, degrees| {
            vec![Heat { part: Part::Disk, name: name.to_owned(), degrees: Some(degrees) }]
        };
        let mut warmth = Warmth::default();
        warmth.add(heat("first", 80.));
        warmth.add(heat("first", 40.));
        assert_eq!(warmth.readings[0].1.largest(), 0.8);
        warmth.add(heat("second", 40.));
        assert_eq!(warmth.readings[0].1.largest(), 0.4);
    }
}
