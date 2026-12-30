use crate::text_box::{Changed, Submitted, TextBox};
use crate::wheel::{LARGEST, SMALLEST, WheelSettings, self};
use gpui::*;
use std::time::{Duration, Instant};
use super::{KeyChoice, MainWindow, Topic};
use yncorkit_platform::shortcut::Shortcut;

const SAVED_TIME: Duration = Duration::from_millis(1600);

pub struct WheelEditor {
    pub draft: WheelSettings,
    pub slice: usize,
    pub recording: bool,
    pub ordering: bool,
    pub shows_openings: bool,
    pub played_at: Option<Instant>,
    pub just_saved: bool,
    _saved: Option<Task<()>>,
    pub taken: Option<Shortcut>,
    pub recorder: FocusHandle,
    pub size: Entity<TextBox>,
    _subscriptions: [Subscription; 3],
}

impl WheelEditor {
    pub fn new(
        saved: &WheelSettings,
        hint: SharedString,
        window: &mut Window,
        cx: &mut Context<MainWindow>,
    ) -> Self {
        let size = cx.new(|cx| TextBox::writing(hint, cx).compact());
        size.update(cx, |input, cx| input.set_text(&saved.size.to_string(), cx));
        let focus = size.read(cx).focus.clone();
        let _subscriptions = [
            cx.subscribe(&size, |this, _, _: &Changed, cx| {
                let written = this.written_size(cx);
                if let Some(size) = written.filter(|size| (SMALLEST..=LARGEST).contains(size)) {
                    this.change_wheel(|draft| draft.size = size, cx);
                }
            }),
            cx.subscribe(&size, |this, _, _: &Submitted, cx| this.finish_size(cx)),
            cx.on_blur(&focus, window, |this, _, cx| this.finish_size(cx)),
        ];
        Self {
            draft: saved.clone(),
            slice: 0,
            recording: false,
            ordering: false,
            shows_openings: false,
            played_at: None,
            just_saved: false,
            _saved: None,
            taken: None,
            recorder: cx.focus_handle(),
            size,
            _subscriptions,
        }
    }
}

impl MainWindow {
    pub fn apply_wheel(&mut self, cx: &mut Context<Self>) {
        let state = [self.settings.taskbar.is_wanted(), self.is_safe()];
        wheel::apply(&self.settings.wheel, state, &self.translation, cx);
        self.update_bar(cx);
        self.update_copies(cx);
        self.update_video_keys(cx);
    }

    pub fn change_wheel(
        &mut self,
        change: impl FnOnce(&mut WheelSettings),
        cx: &mut Context<Self>,
    ) {
        self.wheel.just_saved = false;
        change(&mut self.wheel.draft);
        self.wheel.slice = self.wheel.slice.min(self.wheel.draft.slices.len() - 1);
        let size = self.wheel.draft.size;
        if self.written_size(cx) != Some(size) {
            self.wheel.size.update(cx, |input, cx| input.set_text(&size.to_string(), cx));
        }
        cx.notify();
    }

    fn written_size(&self, cx: &App) -> Option<usize> {
        self.wheel.size.read(cx).text().trim().trim_matches('%').trim().parse().ok()
    }

    fn finish_size(&mut self, cx: &mut Context<Self>) {
        let size = self.written_size(cx).unwrap_or(self.wheel.draft.size);
        self.change_wheel(|draft| draft.size = size.clamp(SMALLEST, LARGEST), cx);
    }

    pub fn save_wheel(&mut self, cx: &mut Context<Self>) {
        self.stop_recording(cx);
        self.wheel.taken = None;
        self.settings.wheel = self.wheel.draft.clone();
        self.settings.theme = self.theme.draft.clone();
        self.save_settings(cx);
        self.apply_wheel(cx);
        self.show_saved(cx);
    }

    pub fn show_saved(&mut self, cx: &mut Context<Self>) {
        self.wheel.just_saved = true;
        self.wheel._saved = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVED_TIME).await;
            let _ = this.update(cx, |this, cx| {
                this.wheel.just_saved = false;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub fn reset_wheel(&mut self, cx: &mut Context<Self>) {
        self.stop_recording(cx);
        self.reset_theme(cx);
        self.change_wheel(
            |draft| {
                *draft = WheelSettings {
                    enabled: draft.enabled,
                    tray: draft.tray,
                    ..WheelSettings::default()
                };
            },
            cx,
        );
    }

    pub fn reset_slices(&mut self, cx: &mut Context<Self>) {
        self.wheel.ordering = false;
        self.change_wheel(
            |draft| {
                let usual = WheelSettings::default();
                (draft.slices, draft.motion, draft.opening) = (usual.slices, usual.motion, usual.opening);
            },
            cx,
        );
    }

    pub fn swap_slices(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        self.wheel.slice = to;
        self.change_wheel(
            |draft| {
                if from.max(to) < draft.slices.len() {
                    draft.slices.swap(from, to);
                }
            },
            cx,
        );
    }

    pub fn switch_wheel(
        &mut self,
        change: impl Fn(&mut WheelSettings),
        cx: &mut Context<Self>,
    ) {
        change(&mut self.settings.wheel);
        change(&mut self.wheel.draft);
        self.save_settings(cx);
        self.apply_wheel(cx);
        cx.notify();
    }

    pub fn toggle_recording(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.wheel.recording {
            self.stop_recording(cx);
            return;
        }
        self.wheel.recording = true;
        self.wheel.taken = None;
        self.listen_for_keys(window, cx);
    }

    pub fn toggle_video_key_choice(
        &mut self,
        choice: KeyChoice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let was_choosing = self.filming.choosing;
        self.stop_recording(cx);
        if was_choosing == Some(choice) {
            return;
        }
        self.filming.choosing = Some(choice);
        self.listen_for_keys(window, cx);
    }

    fn listen_for_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.wheel.recorder, cx);
        wheel::record(true, cx);
        cx.notify();
    }

    pub fn stop_recording(&mut self, cx: &mut Context<Self>) {
        if self.wheel.recording || self.filming.choosing.is_some() {
            self.wheel.recording = false;
            self.filming.choosing = None;
            wheel::record(false, cx);
            cx.notify();
        }
    }

    pub fn record_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if !self.wheel.recording && self.filming.choosing.is_none() {
            return;
        }
        cx.stop_propagation();
        let keys = &event.keystroke;
        if keys.key == "escape" {
            self.stop_recording(cx);
            return;
        }
        let modifiers = [
            (keys.modifiers.control, "Ctrl"),
            (keys.modifiers.alt, "Alt"),
            (keys.modifiers.shift, "Shift"),
        ];
        let mut parts: Vec<_> = modifiers
            .into_iter()
            .filter(|(pressed, _)| *pressed)
            .map(|(_, name)| name)
            .collect();
        parts.push(&keys.key);
        if let Some(shortcut) = Shortcut::parse(&parts.join("+")) {
            self.shortcut_recorded(shortcut, cx);
        }
    }

    pub fn shortcut_recorded(&mut self, shortcut: Shortcut, cx: &mut Context<Self>) {
        if self.wheel.recording {
            self.stop_recording(cx);
            self.change_wheel(|draft| draft.set_shortcut(shortcut), cx);
        } else if let Some(choice) = self.filming.choosing {
            self.choose_video_key(choice, shortcut, cx);
        }
    }

    pub fn shortcut_taken(&mut self, shortcut: Shortcut, cx: &mut Context<Self>) {
        if [self.filming.key, self.filming.pause_key, self.filming.replay_key].contains(&Some(shortcut)) {
            return self.video_key_taken(shortcut, cx);
        }
        if self.is_mod_key(shortcut) {
            return self.show_problem("mods.message.key_taken", cx);
        }
        self.wheel.taken = Some(shortcut);
        let text = self.text("wheel.shortcut_taken").replace("{shortcut}", &shortcut.text());
        self.notifications.add(Topic::Wheel, self.text("menu.wheel"), Some(text.into()));
        cx.notify();
    }
}
