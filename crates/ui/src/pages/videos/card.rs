use crate::language::format_size;
use crate::feature::Feature;
use crate::main_window::{Cover, MainWindow, written};
use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use super::super::notes::open_path;
use std::path::PathBuf;
use yncorkit_notebook::Video;

type Open = fn(&mut MainWindow, PathBuf, &mut Context<MainWindow>);

const CARD: (f32, f32) = (226., 130.);
const WIDEST: f32 = 263.;

impl MainWindow {
    pub fn video(&self, video: &Video, index: usize, cx: &mut Context<Self>) -> Div {
        let cover = self.videos.covers.get(&video.path);
        let removed = video.clone();
        let delete = icon_button(("delete", index), icon!("trash"), self.text("notes.delete"))
            .on_click(cx.listener(move |this, _, _, cx| this.remove_video(removed.clone(), cx)));
        let path = video.path.clone();
        let edit = self.has(Feature::Editor).then(|| {
            button(("edit", index), ButtonKind::Plain, Some(icon!("scissors")), self.text("video.edit"))
                .on_click(cx.listener(move |this, _, _, cx| this.open_editor(path.clone(), cx)))
        });
        let place = video.folder.clone();
        let folder = place.map(|place| {
            icon_button(("video_folder", index), icon!("folder"), self.text("video.folder"))
                .on_click(cx.listener(move |_, _, _, cx| open_path(place.clone(), cx)))
        });
        let open: Open = |_, path, cx| open_path(path, cx);
        self.video_card(video, cover, index, open, cx).flex_grow(1.).max_w(px(WIDEST)).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .children(folder)
                .child(div().flex_1())
                .children(edit)
                .child(delete),
        )
    }

    pub fn film_card(&self, video: &Video, index: usize, cx: &mut Context<Self>) -> Div {
        self.video_card(video, self.videos.covers.get(&video.path), index, Self::open_editor, cx)
    }

    fn video_card(
        &self,
        video: &Video,
        cover: Option<&Cover>,
        index: usize,
        open: Open,
        cx: &mut Context<Self>,
    ) -> Div {
        let size = format_size(&self.translation, video.size);
        let details = cover.map_or(size.clone(), |cover| format!("{} • {size}", format_of(cover)));
        panel()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .w(px(CARD.0))
            .p(px(8.))
            .child(self.video_picture(video, cover, index, open, cx))
            .child(
                div()
                    .child(div().text_size(font_size(12.5)).truncate().child(video.name.clone()))
                    .child(muted(11.5).truncate().child(details)),
            )
    }

    fn video_picture(
        &self,
        video: &Video,
        cover: Option<&Cover>,
        index: usize,
        open: Open,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let picture = match cover {
            Some(cover) => img(cover.image.clone())
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element(),
            None => icon!("video").size(px(22.)).text_color(rgb(muted_color())).into_any_element(),
        };
        let length = cover.map(|cover| {
            div()
                .absolute()
                .right(px(6.))
                .bottom(px(6.))
                .px(px(6.))
                .rounded(corner_size(5.))
                .bg(faded(surface_color(), 0xd8))
                .text_size(font_size(11.5))
                .child(written(cover.details.length, true))
        });
        let path = video.path.clone();
        div()
            .id(("open_video", index))
            .role(Role::Button)
            .aria_label(video.name.clone())
            .tab_index(0)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .h(px(CARD.1))
            .rounded(corner_size(8.))
            .overflow_hidden()
            .border_1()
            .border_color(line_color())
            .bg(shade(0x0c))
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(accent_color())))
            .focus_visible(|style| style.border_color(rgb(accent_color())))
            .child(picture)
            .children(length)
            .on_click(cx.listener(move |this, _, _, cx| open(this, path.clone(), cx)))
    }
}

fn format_of(cover: &Cover) -> String {
    let details = &cover.details;
    let codec = details.codec.map_or("", |codec| codec.name());
    format!("{}p{:.0} {codec}", details.width.min(details.height), details.rate)
}
