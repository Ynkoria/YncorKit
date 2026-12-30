use crate::taskbar::visuals::kit::{life, unit};
use crate::taskbar::visuals::random::Random;
use crate::taskbar::visuals::shape::Shape;
use crate::taskbar::visuals::{Pen, Stage, Tones, Visual, WHITE};
use std::collections::VecDeque;
use yncorkit_audio::Sound;

const BALLS: [usize; 3] = [3, 1, 7];
const HEIGHTS: [f32; 4] = [16., 27., 12., 24.];
const SIZES: [f32; 4] = [6.5, 5., 5.4, 7.];
const TRAIL: usize = 9;
const FASTEST: f32 = 170.;
const STEPS: usize = 4;

pub struct Pinball {
    key: (f32, u32),
    random: Random,
    bumpers: Vec<Bumper>,
    balls: Vec<Ball>,
    flip: f32,
}

struct Bumper {
    at: [f32; 2],
    size: f32,
    level: f32,
    flash: f32,
    wave: f32,
}

struct Ball {
    at: [f32; 2],
    speed: [f32; 2],
    trail: VecDeque<[f32; 2]>,
}

impl Default for Pinball {
    fn default() -> Self {
        Self { key: (0., 0), random: Random::new(43), bumpers: Vec::new(), balls: Vec::new(), flip: 0. }
    }
}

impl Pinball {
    fn build(&mut self, width: f32, variant: u32) {
        self.key = (width, variant);
        self.random = Random::new(43);
        let count = ((width / 34.).round() as usize).max(3);
        let bumper = |place: usize| Bumper {
            at: [(place as f32 + 0.5) * width / count as f32, HEIGHTS[place % 4]],
            size: SIZES[place % 4],
            level: 0.,
            flash: 0.,
            wave: 9.,
        };
        self.bumpers = (0..count).map(bumper).collect();
        let count = BALLS[variant as usize % BALLS.len()] * (width / 420.).round().max(1.) as usize;
        let random = &mut self.random;
        let ball = |place: usize| Ball {
            at: [(place as f32 + 0.6) * width / count as f32, 7.],
            speed: [(random.next() - 0.5) * 90., 0.],
            trail: VecDeque::new(),
        };
        self.balls = (0..count).map(ball).collect();
    }
}

impl Ball {
    fn fall(&mut self, passed: f32, life: f32, [width, height]: [f32; 2], random: &mut Random) {
        let is_alive = life > 0.05;
        self.speed[1] += 150. * passed;
        self.at[0] += self.speed[0] * passed;
        self.at[1] += self.speed[1] * passed;
        if self.at[0] < 3. {
            (self.at[0], self.speed[0]) = (3., self.speed[0].abs());
        }
        if self.at[0] > width - 3. {
            (self.at[0], self.speed[0]) = (width - 3., -self.speed[0].abs());
        }
        if self.at[1] < 4. {
            (self.at[1], self.speed[1]) = (4., self.speed[1].abs() * 0.7);
        }
        if self.at[1] > height - 8. {
            self.at[1] = height - 8.;
            let back = self.speed[1].abs();
            self.speed[1] = if is_alive { -back * 0.5 - (40. + 60. * life) } else { -back * 0.3 };
            self.speed[0] *= if is_alive { 0.99 } else { 0.9 };
            if is_alive && self.speed[0].abs() < 30. {
                self.speed[0] += (random.next() - 0.5) * 90.;
            }
        }
    }

    fn bounce(&mut self, bumper: &mut Bumper, life: f32) {
        let away = [self.at[0] - bumper.at[0], self.at[1] - bumper.at[1]];
        let (reach, far) = (bumper.size + 2.6 + bumper.level * 1.6, away[0].hypot(away[1]).max(0.01));
        if far >= reach {
            return;
        }
        let way = away.map(|side| side / far);
        let into = self.speed[0] * way[0] + self.speed[1] * way[1];
        self.at = [bumper.at[0] + way[0] * reach, bumper.at[1] + way[1] * reach];
        if into < 0. {
            let push = -into * 1.7 + life * (26. + 80. * bumper.level);
            self.speed = [self.speed[0] + way[0] * push, self.speed[1] + way[1] * push];
            if life > 0.05 {
                (bumper.flash, bumper.wave) = (1., 0.);
            }
        }
    }
}

impl Visual for Pinball {
    fn step(&mut self, sound: &Sound, stage: &Stage) {
        let (width, height) = (stage.width, stage.height);
        if self.key != (width, stage.variant) {
            self.build(width, stage.variant);
        }
        let life = life(sound);
        let has_hit = sound.hit > 0.;
        self.flip = if has_hit { 1. } else { self.flip * (-stage.passed / stage.choose(0.14, 0.3)).exp() };
        for bumper in &mut self.bumpers {
            bumper.level = sound.band(unit(bumper.at[0] / width) * 0.95);
            bumper.flash *= (-stage.passed / stage.choose(0.28, 0.7)).exp();
            bumper.wave += stage.passed * stage.choose(2., 1.);
        }
        let passed = stage.passed / STEPS as f32 * stage.choose(1., 0.5);
        for ball in &mut self.balls {
            for _ in 0..STEPS {
                ball.fall(passed, life, [width, height], &mut self.random);
                self.bumpers.iter_mut().for_each(|bumper| ball.bounce(bumper, life));
            }
            if has_hit && ball.at[1] > height * 0.45 {
                ball.speed[1] = -stage.choose(105. + 45. * sound.hit, 70.);
                ball.speed[0] += (self.random.next() - 0.5) * 70.;
            }
            let speed = ball.speed[0].hypot(ball.speed[1]);
            if speed > FASTEST {
                ball.speed = ball.speed.map(|side| side * FASTEST / speed);
            }
            ball.trail.push_back(ball.at);
            while ball.trail.len() > TRAIL {
                ball.trail.pop_front();
            }
        }
    }

    fn paint(&self, _: &Sound, stage: &Stage, tones: &Tones, pen: &mut Pen) {
        let (width, height) = (stage.width, stage.height);
        let pin = tones.0[2].dark(0.66);
        for column in 0..(width / 12.).ceil() as usize {
            for row in 0..4 {
                let x = 6. + column as f32 * 12. + (row % 2) as f32 * 6.;
                pen.dot(x, 6. + row as f32 * 10., 0.7, pin);
            }
        }
        pen.rect([0., 0., width, 1.6], 0., tones.0[1].dark(0.35));
        let count = ((width / 75.).round() as usize).max(2);
        let each = width / count as f32;
        let arm = tones.0[0].dark(0.35).mix(tones.0[0].light(0.3), self.flip);
        for pair in 0..count {
            for side in [-1., 1.] {
                let x = (pair as f32 + 0.5) * each + side * each * 0.4;
                let (sin, cos) = (0.3 - self.flip * 0.75).sin_cos();
                let tip = [x - side * cos * each * 0.27, height - 5.5 + sin * each * 0.14];
                pen.trace_round(&Shape::line_of(&[[x, height - 5.5], tip]), 3.4, arm);
                pen.dot(x, height - 5.5, 1.1, tones.0[2].dark(0.7));
            }
        }
        for bumper in &self.bumpers {
            let ink = tones.at(bumper.at[0] / width);
            let ([x, y], radius) = (bumper.at, bumper.size + bumper.level * 1.6);
            let glow = unit(bumper.level * 0.75 + bumper.flash * 0.6);
            if bumper.wave < 1. {
                pen.ring([x, y, radius + bumper.wave * 9.], 1.5, ink.clear(0.75 * (1. - bumper.wave)));
            }
            pen.dot(x, y, radius + 3., ink.clear(0.24 * glow));
            pen.dot(x, y, radius, ink.dark(0.45).mix(ink, glow));
            pen.dot(x, y, radius * 0.7, ink.dark(0.72));
            pen.dot(x, y, radius * (0.24 + 0.24 * glow), ink.dark(0.3).mix(ink.light(0.6), glow));
        }
        for ball in &self.balls {
            for (place, [x, y]) in ball.trail.iter().enumerate() {
                let place = place as f32;
                pen.dot(*x, *y, 0.8 + place * 0.2, tones.0[0].clear(0.05 + 0.035 * place));
            }
            let [x, y] = ball.at;
            pen.dot(x, y, 2.7, tones.0[0].light(0.55));
            pen.dot(x - 0.8, y - 0.9, 0.9, WHITE);
        }
    }
}
