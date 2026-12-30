use gpui::*;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use crate::main_window::MainWindow;
use crate::main_window::videos::capture_of;
use yncorkit_notebook::{encode, save_screenshot};
use yncorkit_platform::journal;
use yncorkit_editor::Crop;
use yncorkit_video::{Picture, picture_at, strip};

const COUNT: u32 = 12;
const THUMBNAIL: (u32, u32) = (160, 90);
const WHOLE: (u32, u32) = (7680, 4320);

impl MainWindow {
    pub fn read_strip(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let source = path.clone();
        let job = cx.background_spawn(async move { strip_of(&source) });
        cx.spawn(async move |this, cx| {
            let Some(image) = job.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(editor) = &mut this.editor {
                    editor.strips.insert(path, image);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn save_film_picture(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = &self.editor else {
            return;
        };
        let Some((index, place)) = editor.film.find(editor.frame) else {
            return;
        };
        let piece = &editor.film.pieces[index];
        let (path, crop) = (piece.path.clone(), editor.film.crop);
        let place = piece.middle_of(place);
        let job = cx.background_spawn(async move {
            let picture = picture_at(&path, place, WHOLE).map_err(io::Error::other)?;
            let picture = if let Some(crop) = crop { cut(&picture, crop) } else { picture };
            save_screenshot(&encode(&capture_of(picture))?)
        });
        cx.spawn(async move |this, cx| {
            let saved = job.await;
            let _ = this.update(cx, |this, cx| {
                match (saved, &mut this.editor) {
                    (Ok(()), Some(editor)) => editor.message = Some("editor.picture_saved"),
                    (Err(error), _) => {
                        journal::note(format_args!("Could not save the picture: {error}"));
                        this.show_problem("wheel.screenshot_failed", cx);
                    }
                    _ => {}
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn strip_of(path: &Path) -> Option<Arc<Image>> {
    let mut pictures = Vec::new();
    strip(path, COUNT, THUMBNAIL, |_, picture| {
        pictures.push(picture);
        true
    })
    .ok()?;
    let png = encode(&capture_of(side_by_side(&pictures)?)).ok()?;
    Some(Arc::new(Image::from_bytes(ImageFormat::Png, png)))
}

fn side_by_side(pictures: &[Picture]) -> Option<Picture> {
    let first = pictures.first()?;
    let (row, height) = (first.width as usize * 4, first.height);
    let mut pixels = Vec::with_capacity(row * height as usize * pictures.len());
    for line in 0..height as usize {
        for picture in pictures {
            pixels.extend_from_slice(picture.pixels.get(line * row..(line + 1) * row)?);
        }
    }
    Some(Picture { width: first.width * pictures.len() as u32, height, pixels })
}

fn cut(picture: &Picture, crop: Crop) -> Picture {
    let place = |part: f32, side: u32| (part.clamp(0., 1.) * side as f32).round() as usize;
    let (left, right) = (place(crop.left, picture.width), place(crop.right, picture.width));
    let (top, bottom) = (place(crop.top, picture.height), place(crop.bottom, picture.height));
    let row = picture.width as usize * 4;
    let lines = picture.pixels.chunks_exact(row).take(bottom).skip(top);
    let pixels = lines.flat_map(|line| &line[left * 4..right * 4]).copied().collect();
    Picture { width: (right - left) as u32, height: (bottom - top) as u32, pixels }
}

#[cfg(test)]
mod tests {
    use super::{cut, side_by_side};
    use yncorkit_editor::Crop;
    use yncorkit_video::Picture;

    fn picture() -> Picture {
        let pixels = (0..4u8).flat_map(|value| [value; 4]).collect();
        Picture { width: 2, height: 2, pixels }
    }

    #[test]
    fn a_cut_picture_keeps_only_the_chosen_part() {
        let part = cut(&picture(), Crop { left: 0.5, top: 0.5, right: 1., bottom: 1. });
        assert_eq!((part.width, part.height, part.pixels), (1, 1, vec![3; 4]));
    }

    #[test]
    fn pictures_are_joined_line_by_line() {
        let joined = side_by_side(&[picture(), picture()]);
        let firsts = joined.map(|joined| joined.pixels.iter().step_by(4).copied().collect::<Vec<_>>());
        assert_eq!(firsts, Some(vec![0, 1, 0, 1, 2, 3, 2, 3]));
    }
}
