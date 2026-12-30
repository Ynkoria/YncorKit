use super::{Figure, Spot};
use crate::taskbar::visuals::kit::{mix, near, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Tones, WHITE};
use yncorkit_audio::Sound;

const ROADS: usize = 10;
const FILLING: u32 = 1;
const BOTH_WAYS: u32 = 2;
const MOST_SPARKS: usize = 26;
const BENDS: [&[[f32; 2]]; ROADS / 2] = [
    &[[205., 9.], [219., 23.]],
    &[[140., 18.], [166., 44.], [192., 44.]],
    &[[112., 27.], [160., 75.], [190., 75.]],
    &[[84., 36.], [158., 110.]],
    &[[64., 45.], [124., 105.]],
];

#[derive(Debug)]
pub struct Circuit {
    roads: Vec<Road>,
    random: Option<Random>,
    levels: [f32; ROADS],
    ends: [f32; ROADS],
    sparks: Vec<Spark>,
}

#[derive(Debug)]
struct Road {
    points: Vec<[f32; 2]>,
    lengths: Vec<f32>,
}

#[derive(Debug)]
struct Spark {
    road: usize,
    age: f32,
    speed: f32,
    comes: bool,
}

impl Road {
    fn new(points: Vec<[f32; 2]>) -> Self {
        let mut lengths = vec![0.];
        let mut whole = 0.;
        for pair in points.windows(2) {
            whole += (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
            lengths.push(whole);
        }
        Self { points, lengths }
    }

    fn long(&self) -> f32 {
        self.lengths.last().copied().unwrap_or_default()
    }

    fn end(&self) -> [f32; 2] {
        self.points.last().copied().unwrap_or_default()
    }

    fn at(&self, along: f32) -> [f32; 2] {
        let last = self.points.len() - 1;
        let to = (1..last).find(|to| self.lengths[*to] >= along).unwrap_or(last);
        let part = unit((along - self.lengths[to - 1]) / (self.lengths[to] - self.lengths[to - 1]));
        [0, 1].map(|side| mix(self.points[to - 1][side], self.points[to][side], part))
    }

    fn piece(&self, from: f32, to: f32) -> Shape {
        let mut points = vec![self.at(from)];
        let between = self.points.iter().zip(&self.lengths).filter(|(_, along)| **along > from && **along < to);
        points.extend(between.map(|(point, _)| *point));
        points.push(self.at(to));
        Shape::line_of(&points)
    }
}

impl Default for Circuit {
    fn default() -> Self {
        let road = |(place, bends): (usize, &&[[f32; 2]])| {
            let mut points = vec![[46., 9. + place as f32 * 9.]];
            points.extend_from_slice(bends);
            points
        };
        let across: Vec<_> = BENDS.iter().enumerate().map(road).collect();
        let down: Vec<Vec<_>> = across.iter().map(|road| road.iter().map(|[x, y]| [*y, *x]).collect()).collect();
        let roads = across.into_iter().chain(down).map(Road::new).collect();
        Self { roads, random: None, levels: [0.; ROADS], ends: [0.; ROADS], sparks: Vec::new() }
    }
}

impl Circuit {
    fn paint_road(&self, place: usize, road: &Road, is_filling: bool, tones: &Tones, pen: &mut Pen) {
        let (level, ink) = (self.levels[place], tones.at((place % 5) as f32 / 4.));
        let ([x, y], long) = (road.end(), road.long() - 7.);
        let whole = road.piece(0., long);
        pen.trace_round(&whole, 6.4, ink.dark(0.62));
        pen.trace_round(&whole, 2.6, ink.clear(if is_filling { 0.4 } else { 0.4 + 0.6 * level }));
        if is_filling {
            pen.trace_round(&road.piece(0., (long * level).max(4.)), 4.6, ink.light(0.2));
        }
        let end = if is_filling { self.ends[place].max(unit(level * 2.2 - 1.1)) } else { self.ends[place] };
        pen.dot(x, y, 9. + level * 4. + end * 5., ink.clear(0.12 + 0.2 * end));
        pen.dot(x, y, 7.8, ink.dark(0.45));
        pen.dot(x, y, 3. + 2.6 * level.max(end), ink.mix(WHITE, 0.75 * end));
    }

    fn paint_spark(&self, spark: &Spark, tones: &Tones, pen: &mut Pen) {
        let road = &self.roads[spark.road];
        let (at, way) = if spark.comes { (1. - spark.age, -1.) } else { (spark.age, 1.) };
        let (long, ink) = (road.long() - 6., tones.at((spark.road % 5) as f32 / 4.).light(0.45));
        for piece in 0..4 {
            let [first, last] = [piece, piece + 1].map(|piece| unit(at - way * piece as f32 * 0.045) * long);
            if first != last {
                let shape = road.piece(first.min(last), first.max(last));
                pen.trace_round(&shape, 4.4 - piece as f32 * 0.6, ink.clear(1. - piece as f32 * 0.24));
            }
        }
        let [x, y] = road.at(at * long);
        pen.dot(x, y, 3.4, WHITE);
    }
}

fn paint_chip(sound: &Sound, tones: &Tones, pen: &mut Pen) {
    let [light, middle, deep] = tones.0;
    let body = [-10., -10., 57., 57.];
    pen.rect(body, 7., deep.dark(0.68));
    let mut edge = Shape::default();
    edge.round(body, 7.);
    pen.trace(&edge, 1.8, middle);
    for pin in 0..5 {
        let along = 7. + pin as f32 * 9.;
        pen.rect([44., along, 7., 4.], 0., light);
        pen.rect([along, 44., 4., 7.], 0., light);
    }
    for cell in 0..9 {
        let (row, column) = (cell / 3, cell % 3);
        let level = sound.band(cell as f32 / 9. * 0.9);
        let ink = tones.at((row + column) as f32 / 4.).clear(0.25 + 0.75 * level);
        pen.rect([7. + row as f32 * 11., 7. + column as f32 * 11., 8., 8.], 2., ink);
    }
}

impl Figure for Circuit {
    fn step(&mut self, sound: &Sound, spot: &Spot) {
        let passed = spot.passed;
        let random = self.random.get_or_insert_with(|| Random::new(spot.seed(81, 1)));
        if sound.hit > 0. && spot.variant != FILLING {
            for spark in 0..4 {
                self.sparks.push(Spark {
                    road: ((random.next() * ROADS as f32) as usize).min(ROADS - 1),
                    age: 0.,
                    speed: 0.9 + 0.5 * random.next(),
                    comes: spot.variant == BOTH_WAYS && spark % 2 == 1,
                });
            }
        }
        for (road, level) in self.levels.iter_mut().enumerate() {
            let from = if road > 4 { 0.09 } else { 0.02 };
            *level = near(*level, sound.band((road % 5) as f32 * 0.19 + from), passed, 0.09);
            self.ends[road] = (self.ends[road] - passed * 1.7).max(0.);
        }
        for spark in &mut self.sparks {
            spark.age += passed * spark.speed * spot.choose(1.25, 0.55);
            if spark.age >= 1. && !spark.comes {
                self.ends[spark.road] = 1.;
            }
        }
        self.sparks.retain(|spark| spark.age < 1.);
        let extra = self.sparks.len().saturating_sub(MOST_SPARKS);
        self.sparks.drain(..extra);
    }

    fn paint(&self, sound: &Sound, spot: &Spot, tones: &Tones, pen: &mut Pen) {
        for (place, road) in self.roads.iter().enumerate() {
            self.paint_road(place, road, spot.variant == FILLING, tones, pen);
        }
        for spark in &self.sparks {
            self.paint_spark(spark, tones, pen);
        }
        paint_chip(sound, tones, pen);
    }
}
