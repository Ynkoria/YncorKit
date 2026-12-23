use yncorkit_calculator::{Alphabet, Picture};
use yncorkit_platform::glyphs::Pen;
use yncorkit_platform::screen::Capture;

const HEIGHT: i32 = 64;
const FONTS: [&str; 10] = [
    "Segoe UI",
    "Arial",
    "Calibri",
    "Consolas",
    "Times New Roman",
    "Cambria Math",
    "Verdana",
    "Tahoma",
    "Georgia",
    "Trebuchet MS",
];

pub fn known_letters() -> Alphabet {
    let mut alphabet = Alphabet::default();
    for font in FONTS {
        for bold in [false, true] {
            if let Some(pen) = Pen::new(font, HEIGHT, bold) {
                alphabet.add(|letter| picture(&pen.draw(letter)));
            }
        }
    }
    alphabet
}

pub fn picture(capture: &Capture) -> Picture {
    Picture::from_pixels(capture.width as usize, capture.height as usize, &capture.pixels)
}
