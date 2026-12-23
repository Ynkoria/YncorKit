use std::{fs, io};
use yncorkit_actions::{app_data, safe_file};
use yncorkit_colors::Color;

const FILE_NAME: &str = "colors.txt";
const MAX_COLORS: usize = 16;

pub fn load() -> Vec<Color> {
    let content = app_data().ok().and_then(|folder| fs::read_to_string(folder.join(FILE_NAME)).ok());
    let content = content.unwrap_or_default();
    content.lines().filter_map(Color::parse).take(MAX_COLORS).collect()
}

pub fn add(colors: &mut Vec<Color>, color: Color) -> io::Result<()> {
    colors.retain(|known| *known != color);
    colors.insert(0, color);
    colors.truncate(MAX_COLORS);
    save(colors)
}

fn save(colors: &[Color]) -> io::Result<()> {
    let content: String = colors.iter().map(|color| color.hex() + "\n").collect();
    safe_file::write(&app_data()?.join(FILE_NAME), &content)
}
