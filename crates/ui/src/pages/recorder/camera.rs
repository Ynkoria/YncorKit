use crate::main_window::MainWindow;
use crate::style::*;
use crate::wheel::VideoOptions;
use gpui::*;
use super::settings::{chips, fields};
use yncorkit_recorder::{CAMERA_SIZES, Corner};

const SIZE_NAMES: [&str; 3] = ["video.camera_small", "video.camera_medium", "video.camera_large"];

impl MainWindow {
    pub fn camera_section(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let section = self.video_section(icon!("camera"), "video.camera");
        if self.preview.cameras.is_empty() {
            return section.child(muted(12.5).child(self.text("video.camera_none")));
        }
        let switch = self.video_switch("video.camera_shown", used.camera, |used| &mut used.camera, cx);
        section
            .child(switch)
            .children(used.camera.then(|| self.camera_fields(cx)))
            .child(muted(12.).child(self.text("video.camera_note")))
    }

    fn camera_fields(&self, cx: &mut Context<Self>) -> Div {
        let used = &self.settings.tools.video;
        let known = &self.preview.cameras;
        let is_known = known.iter().any(|camera| Some(&camera.id) == used.camera_device.as_ref());
        let devices = known.iter().enumerate().map(|(number, camera)| {
            let id = camera.id.clone();
            let choose = move |options: &mut VideoOptions| options.camera_device = Some(id.clone());
            let is_used = used.camera_device.as_ref() == Some(&camera.id) || !is_known && number == 0;
            self.video_chip(("camera", number), camera.name.clone().into(), is_used, choose, cx)
        });
        let devices = chips().children(devices);
        let corners = Corner::ALL.map(|corner| {
            let choose = move |options: &mut VideoOptions| options.camera_corner = corner;
            let text = self.text(&format!("video.corner_{}", corner.name()));
            self.video_chip(corner.name(), text, used.camera_corner == corner, choose, cx)
        });
        let sizes = CAMERA_SIZES.into_iter().zip(SIZE_NAMES).map(|(size, name)| {
            let choose = move |options: &mut VideoOptions| options.camera_size = size;
            self.video_chip(name, self.text(name), used.camera_size() == size, choose, cx)
        });
        let sizes = chips().children(sizes);
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .children((known.len() > 1).then_some(devices))
            .child(
                fields()
                    .child(self.video_field("video.camera_corner", chips().children(corners)))
                    .child(self.video_field("video.camera_size", sizes)),
            )
    }
}
