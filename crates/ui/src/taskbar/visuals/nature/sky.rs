use std::f32::consts::PI;

type Stars = &'static [[f32; 2]];
type Links = &'static [[usize; 2]];

#[derive(Clone, Copy)]
pub struct Sign(Stars, Links);

pub struct Figure {
    pub wide: f32,
    pub stars: Vec<[f32; 2]>,
    pub links: Links,
}

pub const SKIES: [[Sign; 4]; 3] = [
    [HUNTER, QUEEN, TWINS, BULL],
    [SWAN, SCORPION, LYRE, BEAR],
    [BEAR, LION, HERDSMAN, QUEEN],
];

impl Sign {
    pub fn figure(self) -> Figure {
        let Self(stars, links) = self;
        let middle = stars.iter().map(|star| star[1]).sum::<f32>() / stars.len() as f32 * PI / 180.;
        let flat: Vec<[f32; 2]> =
            stars.iter().map(|[hour, height]| [-hour * 15. * middle.cos(), -height]).collect();
        let least = |side: usize| flat.iter().fold(f32::MAX, |least, star| least.min(star[side]));
        let most = |side: usize| flat.iter().fold(f32::MIN, |most, star| most.max(star[side]));
        let (left, top) = (least(0), least(1));
        let grow = 1. / (most(1) - top);
        let wide = (most(0) - left) * grow;
        let fit = (1.75 / wide).min(1.);
        let place = |[x, y]: &[f32; 2]| {
            [(x - left) * grow * fit, (y - top) * grow * fit + (1. - fit) / 2.]
        };
        Figure { wide: wide * fit, stars: flat.iter().map(place).collect(), links }
    }
}

const HUNTER: Sign = Sign(
    &[[5.92, 7.4], [5.42, 6.35], [5.68, -1.94], [5.6, -1.2], [5.53, -0.3], [5.8, -9.67], [5.24, -8.2], [5.585, 9.93]],
    &[[7, 0], [7, 1], [0, 2], [1, 4], [2, 3], [3, 4], [2, 5], [4, 6], [5, 6]],
);

const QUEEN: Sign = Sign(
    &[[0.15, 59.15], [0.675, 56.54], [0.945, 60.72], [1.43, 60.24], [1.906, 63.67]],
    &[[0, 1], [1, 2], [2, 3], [3, 4]],
);

const TWINS: Sign = Sign(
    &[[7.577, 31.89], [7.755, 28.03], [6.629, 16.4], [6.732, 25.13], [6.383, 22.5], [7.335, 21.98], [7.068, 20.57]],
    &[[0, 1], [0, 3], [3, 4], [1, 5], [5, 6], [6, 2]],
);

const BULL: Sign = Sign(
    &[[4.6, 16.5], [5.438, 28.6], [5.627, 21.14], [4.33, 15.63], [4.38, 17.54], [4.477, 19.18], [4.01, 12.49]],
    &[[6, 3], [3, 0], [0, 2], [3, 4], [4, 5], [5, 1]],
);

const SWAN: Sign = Sign(
    &[[20.69, 45.28], [20.37, 40.26], [19.94, 35.08], [19.51, 27.96], [20.77, 33.97], [19.75, 45.13]],
    &[[0, 1], [1, 2], [2, 3], [4, 1], [1, 5]],
);

const LYRE: Sign = Sign(
    &[[18.616, 38.78], [18.746, 37.6], [18.908, 36.9], [18.98, 32.69], [18.835, 33.36]],
    &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 1]],
);

const SCORPION: Sign = Sign(
    &[[16.09, -19.8], [16.005, -22.62], [15.98, -26.11], [16.35, -25.59], [16.49, -26.43], [16.598, -28.2], [16.836, -34.29], [16.864, -38.05], [16.91, -42.36], [17.2, -43.24], [17.62, -43.], [17.79, -40.13], [17.56, -37.1]],
    &[[0, 1], [1, 2], [1, 3], [3, 4], [4, 5], [5, 6], [6, 7], [7, 8], [8, 9], [9, 10], [10, 11], [11, 12]],
);

const BEAR: Sign = Sign(
    &[[11.06, 61.75], [11.03, 56.38], [11.9, 53.69], [12.26, 57.03], [12.9, 55.96], [13.4, 54.93], [13.79, 49.31]],
    &[[0, 1], [1, 2], [2, 3], [3, 0], [3, 4], [4, 5], [5, 6]],
);

const LION: Sign = Sign(
    &[[10.14, 11.97], [10.122, 16.76], [10.333, 19.84], [10.278, 23.42], [9.879, 26.], [9.764, 23.77], [11.818, 14.57], [11.235, 20.52], [11.237, 15.43]],
    &[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [2, 7], [7, 6], [6, 8], [8, 0], [7, 8]],
);

const HERDSMAN: Sign = Sign(
    &[[14.26, 19.18], [14.75, 27.07], [15.258, 33.3], [15.03, 40.39], [14.535, 38.3], [14.53, 30.37], [13.91, 18.4]],
    &[[6, 0], [0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 0]],
);
