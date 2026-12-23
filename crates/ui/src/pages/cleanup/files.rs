use crate::language::format_size;
use crate::main_window::{Found, MainWindow};
use crate::style::*;
use gpui::*;
use std::sync::Arc;
use yncorkit_plugins::cleanup::Contents;

const FILE_HEIGHT: f32 = 24.;
const LARGE_FILE_HEIGHT: f32 = 46.;
const MAX_SHOWN: usize = 7;

impl MainWindow {
    pub fn file_list(&self, index: usize, found: &Found, cx: &mut Context<Self>) -> Option<Div> {
        let contents = found.contents.clone()?;
        if self.streaming() {
            return Some(self.hidden_names());
        }
        let count = contents.listed();
        let rows = cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _, _| {
            range.map(|file| this.file_row(&contents, file)).collect::<Vec<_>>()
        });
        let height = FILE_HEIGHT * count.min(MAX_SHOWN) as f32;
        Some(
            div()
                .mt(px(6.))
                .mx(px(6.))
                .px(px(10.))
                .py(px(4.))
                .rounded(corner_size(6.))
                .bg(shade(0x0f))
                .child(uniform_list(("file_list", index), count, rows).h(px(height))),
        )
    }

    fn file_row(&self, contents: &Contents, file: usize) -> Div {
        let (path, size) = contents
            .entry(file)
            .map(|(path, size)| (path.display().to_string(), size))
            .unwrap_or_default();
        muted(12.)
            .flex()
            .items_center()
            .gap(px(10.))
            .w_full()
            .h(px(FILE_HEIGHT))
            .child(div().flex_1().min_w_0().truncate().child(path))
            .child(div().flex_shrink_0().child(format_size(&self.translation, size)))
    }

    pub fn large_files(&self, index: usize, found: &Found, cx: &mut Context<Self>) -> Div {
        let area = div().px(px(8.)).pb(px(6.)).border_t_1().border_color(line_color());
        let Some(contents) = &found.contents else {
            return area.child(note(self.text("cleanup.measuring")));
        };
        if contents.listed() == 0 {
            return area.child(note(self.text("cleanup.no_large_files")));
        }
        if self.streaming() {
            return area.child(self.hidden_names());
        }
        let (count, contents) = (contents.listed(), contents.clone());
        let rows = cx.processor(move |this: &mut Self, range: std::ops::Range<usize>, _, cx| {
            range
                .map(|file| this.large_file_row(index, &contents, file, cx))
                .collect::<Vec<_>>()
        });
        let height = LARGE_FILE_HEIGHT * count.min(MAX_SHOWN) as f32;
        area.child(uniform_list(("large_list", index), count, rows).h(px(height)))
    }

    fn large_file_row(
        &self,
        index: usize,
        contents: &Arc<Contents>,
        file: usize,
        cx: &mut Context<Self>,
    ) -> Div {
        let row = div().w_full().h(px(LARGE_FILE_HEIGHT));
        let Contents::Files(items) = &**contents else {
            return row;
        };
        let Some(item) = items.get(file) else {
            return row;
        };
        let picked = self
            .cleanup
            .as_ref()
            .and_then(|cleanup| cleanup.found.get(index))
            .is_some_and(|found| found.picked.contains(&file));
        let mark = checkbox(("large_file", file), picked, item.name().into())
            .flex_1()
            .min_w_0()
            .py(px(2.))
            .text_size(font_size(13.))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_cleanup(cx, |cleanup| {
                    if let Some(found) = cleanup.found.get_mut(index)
                        && !found.picked.remove(&file)
                    {
                        found.picked.insert(file);
                    }
                });
            }));
        let size = format_size(&self.translation, item.file.size);
        row.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(mark)
                .child(muted(12.5).flex_shrink_0().pr(px(8.)).child(size)),
        )
        .child(muted(11.5).pl(px(35.)).truncate().child(item.folder()))
    }

    fn hidden_names(&self) -> Div {
        note(self.text("cleanup.names_hidden"))
    }
}

fn note(text: SharedString) -> Div {
    muted(12.5).px(px(6.)).py(px(8.)).child(text)
}
