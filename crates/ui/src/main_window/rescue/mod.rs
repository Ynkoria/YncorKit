mod backups;
mod dialog;

use super::{Dialog, MainWindow};
use crate::safety::backup::{self, Backup, Kind, STEADY_AFTER};
use crate::safety::{Crash, Paused, Risky, guard, is_safe_mode_asked, is_suspect};
use crate::settings::Settings;
use crate::wheel::show_pin;
use gpui::*;
use gpui_renderer_d3d11::stay_on_software;

#[derive(Clone, PartialEq)]
pub enum Rescue {
    Crash(Crash),
    Damaged,
    Asked,
}

#[derive(Default)]
pub struct Backups {
    pub known: Vec<Backup>,
    pub is_open: bool,
    _steady: Option<Task<()>>,
}

#[derive(Default)]
pub struct Safety {
    rescue: Option<Rescue>,
    chosen: Vec<Risky>,
    is_copied: bool,
    is_shown: bool,
}

impl Safety {
    pub fn begin(settings: &mut Settings, is_damaged: bool) -> Self {
        let crash = Crash::take();
        let is_asked = is_safe_mode_asked();
        let is_new = crash.is_some() || is_asked || is_damaged;
        if crash.is_some() || is_asked {
            let place = crash.as_ref().map_or("", |crash| crash.place.as_str());
            settings.pause_risky(is_suspect(Risky::Wheel, place));
        }
        let rescue = match crash {
            Some(crash) => Rescue::Crash(crash),
            None if is_asked => Rescue::Asked,
            None if is_damaged => Rescue::Damaged,
            None if settings.waiting().is_empty() => {
                settings.paused = Paused::default();
                return Self::default();
            }
            None => Crash::last().map_or(Rescue::Asked, Rescue::Crash),
        };
        stay_on_software(rescue != Rescue::Damaged);
        let place = match &rescue {
            Rescue::Crash(crash) => crash.place.clone(),
            _ => String::new(),
        };
        let chosen = settings.waiting().into_iter().filter(|risky| !is_suspect(*risky, &place));
        Self { chosen: chosen.collect(), rescue: Some(rescue), is_copied: false, is_shown: !is_new }
    }
}

impl MainWindow {
    pub fn is_safe(&self) -> bool {
        self.safety.rescue.as_ref().is_some_and(|rescue| *rescue != Rescue::Damaged)
    }

    pub fn refuses_in_safe_mode(&mut self, cx: &mut Context<Self>) -> bool {
        let is_safe = self.is_safe();
        if is_safe {
            self.show_problem("safe.refused", cx);
        }
        is_safe
    }

    pub fn begin_safely(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.backups._steady = Some(cx.spawn(async move |this, cx| {
            cx.background_spawn(async { backup::keep_for_new_version() }).await;
            cx.background_executor().timer(STEADY_AFTER).await;
            let _ = this.update(cx, |this, cx| this.back_up(Kind::Steady, cx));
        }));
        self.name_window(window);
        if self.safety.rescue.is_some() && !self.safety.is_shown {
            self.save_settings(cx);
            self.open_rescue(window, cx);
        }
    }

    fn name_window(&self, window: &mut Window) {
        let name = self.text("app.name");
        let safe = self.is_safe().then(|| format!("{name} • {}", self.text("safe.name")));
        window.set_window_title(safe.as_deref().unwrap_or(&name));
    }

    pub fn open_rescue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rescue) = self.safety.rescue.clone() else {
            return;
        };
        self.backups.known = backup::all();
        self.safety.is_copied = false;
        self.open_dialog(Dialog::Rescue(rescue), window, cx);
    }

    pub fn open_last_report(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(crash) = Crash::newest() else {
            return self.show_message("report.none", cx);
        };
        self.safety.is_copied = false;
        self.open_dialog(Dialog::Report { crash, returns: false }, window, cx);
    }

    pub fn reopen_safely(&mut self, cx: &mut Context<Self>) {
        if self.filming.is_working() {
            return self.show_problem("safe.busy", cx);
        }
        if guard::return_after_leaving(true) {
            cx.quit();
        } else {
            self.show_problem("safe.not_reopened", cx);
        }
    }

    fn set_risky(&mut self, risky: Risky, cx: &mut Context<Self>) {
        if risky.is_on(&self.settings) {
            return;
        }
        match risky {
            Risky::Taskbar => self.toggle_taskbar(true, cx),
            Risky::Corners => self.toggle_corners(true, cx),
            Risky::Frame => self.toggle_frame(true, cx),
            Risky::WindowsBar => self.hide_windows_bar(true, cx),
            Risky::Mods => self.toggle_developer(cx),
            Risky::Wheel => self.switch_wheel(|wheel| wheel.enabled = true, cx),
            Risky::MediaPin => {
                let used = self.settings.paused.media_pin;
                self.change_tools(|tools| tools.media_pin = used, cx);
                let main = cx.entity();
                cx.defer(move |cx| show_pin(&main, cx));
            }
        }
    }

    fn choose_risky(&mut self, risky: Risky, cx: &mut Context<Self>) {
        let chosen = &mut self.safety.chosen;
        match chosen.iter().position(|known| *known == risky) {
            Some(place) => drop(chosen.remove(place)),
            None => chosen.push(risky),
        }
        cx.notify();
    }

    fn finish_rescue(&mut self, opens: bool, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = std::mem::take(&mut self.safety).chosen;
        for risky in self.settings.waiting() {
            if opens && chosen.contains(&risky) {
                self.set_risky(risky, cx);
            }
        }
        self.settings.paused = Paused::default();
        stay_on_software(false);
        self.save_settings(cx);
        self.apply_wheel(cx);
        self.name_window(window);
        self.close_dialog(cx);
        cx.notify();
    }
}

impl Settings {
    pub fn waiting(&self) -> Vec<Risky> {
        let is_waiting = |risky: &Risky| risky.is_offered() && self.paused.has(*risky) && !risky.is_on(self);
        Risky::ALL.into_iter().filter(is_waiting).collect()
    }
}

