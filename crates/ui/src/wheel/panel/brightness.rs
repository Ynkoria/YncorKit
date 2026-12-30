use crate::latest::Latest;
use crate::style::*;
use gpui::*;
use std::time::Duration;
use super::super::WheelWindow;
use super::{Panel, rows};
use yncorkit_platform::brightness::{Screen, change_brightness, read_brightness};

const PRESETS: [u32; 5] = [10, 25, 50, 75, 100];
const SETTLE: Duration = Duration::from_millis(90);

#[derive(Default)]
pub struct Brightness {
    screens: Option<Vec<(Screen, u32)>>,
    has_failed: bool,
    _reading: Option<Task<()>>,
    changes: Latest<Screen, u32>,
}

impl Brightness {
    pub fn start(cx: &mut Context<WheelWindow>) -> Self {
        let job = cx.background_spawn(async { read_brightness() });
        let reading = cx.spawn(async move |this, cx| {
            let screens = job.await;
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = &mut this.panel {
                    panel.brightness.screens = Some(screens);
                    cx.notify();
                }
            });
        });
        Self { _reading: Some(reading), ..Self::default() }
    }
}

impl WheelWindow {
    pub fn brightness_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let step = main.settings.tools.brightness_step.clamp(1, 50);
        let heading = rows::heading(main.text("wheel.tool.brightness"), None);
        let all = main.text("brightness.all_screens");
        let shown: Vec<_> =
            panel.brightness.screens.iter().flatten().map(|(_, percent)| *percent).collect();
        let note = match &panel.brightness.screens {
            _ if panel.brightness.has_failed => Some(main.text("brightness.change_failed")),
            None => Some(main.text("brightness.reading")),
            Some(screens) if screens.is_empty() => Some(main.text("brightness.none")),
            _ => None,
        };
        let screens: Vec<_> = panel
            .brightness
            .screens
            .iter()
            .flatten()
            .map(|(screen, percent)| {
                let name = match screen {
                    Screen::BuiltIn => main.text("brightness.built_in"),
                    Screen::External(index) => main.counted_text("brightness.screen", index + 1),
                };
                (*screen, *percent, name, main.counted_text("system.percent", *percent as usize))
            })
            .collect();
        let rows: Vec<_> = screens
            .into_iter()
            .enumerate()
            .map(|(index, (screen, percent, name, written))| {
                let slider = slider(
                    ("brightness", index),
                    name.clone(),
                    (100 / step + 1) as usize,
                    ((percent + step / 2) / step) as usize,
                    self.light(),
                    cx.listener(move |this, place: &usize, _, cx| {
                        this.change_screen(screen, *place as u32 * step, cx);
                    }),
                );
                rows::line()
                    .child(icon!("sun").flex_shrink_0().size(px(19.)).text_color(rgb(self.light())))
                    .child(title(13.5, name).w(px(130.)).truncate())
                    .child(div().flex_1().child(slider))
                    .child(rows::faint(13.).w(px(40.)).text_right().child(written))
            })
            .collect();
        let presets = (!rows.is_empty()).then(|| {
            let same = shown.first().filter(|first| shown.iter().all(|percent| percent == *first));
            let presets = PRESETS.map(|percent| {
                let text = panel.main.read(cx).counted_text("system.percent", percent as usize);
                let is_used = same == Some(&percent);
                segment(("preset", percent as usize), None, text, is_used, self.light()).on_click(
                    cx.listener(move |this, _, _, cx| this.change_all_screens(percent, cx)),
                )
            });
            rows::line()
                .child(title(13.5, all).w(px(160.)).truncate())
                .child(segments().flex_1().children(presets))
        });
        rows::card()
            .child(heading)
            .children(rows)
            .children(presets)
            .children(note.map(rows::note))
            .pb(px(5.))
    }

    fn change_all_screens(&mut self, percent: u32, cx: &mut Context<Self>) {
        let screens = self.panel.as_ref().and_then(|panel| panel.brightness.screens.as_ref());
        let screens: Vec<_> = screens.into_iter().flatten().map(|(screen, _)| *screen).collect();
        for screen in screens {
            self.change_screen(screen, percent, cx);
        }
    }

    fn change_screen(&mut self, screen: Screen, percent: u32, cx: &mut Context<Self>) {
        let Some(brightness) = self.panel.as_mut().map(|panel| &mut panel.brightness) else {
            return;
        };
        let known = brightness.screens.iter_mut().flatten().find(|(known, _)| *known == screen);
        if let Some((_, known)) = known {
            *known = percent;
        }
        let change = brightness.changes.put(screen, percent);
        let changes = brightness.changes.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            if changes.changes() != change {
                return;
            }
            let job = cx.background_spawn(async move {
                changes.run(|screen, percent| change_brightness(*screen, *percent).is_ok())
            });
            let Some(is_good) = job.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = &mut this.panel {
                    panel.brightness.has_failed = !is_good;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}
