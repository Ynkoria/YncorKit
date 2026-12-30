use crate::main_window::MainWindow;
use crate::safety::backup::Kind;
use crate::taskbar::settings::BarSettings;
use gpui::*;

impl MainWindow {
    pub fn toggle_taskbar(&mut self, is_on: bool, cx: &mut Context<Self>) {
        self.switch_drawn(|bar| &mut bar.enabled, is_on, cx);
    }

    pub fn toggle_corners(&mut self, is_on: bool, cx: &mut Context<Self>) {
        self.switch_drawn(|bar| &mut bar.corners.enabled, is_on, cx);
    }

    pub fn toggle_frame(&mut self, is_on: bool, cx: &mut Context<Self>) {
        self.switch_drawn(|bar| &mut bar.frame.enabled, is_on, cx);
    }

    pub fn close_drawn(&mut self, cx: &mut Context<Self>) {
        self.toggle_taskbar(false, cx);
        self.toggle_corners(false, cx);
        self.toggle_frame(false, cx);
    }

    fn switch_drawn(&mut self, part: fn(&mut BarSettings) -> &mut bool, is_on: bool, cx: &mut Context<Self>) {
        if *part(&mut self.settings.taskbar) == is_on {
            return;
        }
        if is_on {
            self.back_up(Kind::Risk, cx);
        }
        *part(&mut self.settings.taskbar) = is_on;
        self.save_settings(cx);
        self.apply_wheel(cx);
        cx.notify();
    }

    pub fn hide_windows_bar(&mut self, is_on: bool, cx: &mut Context<Self>) {
        if self.settings.taskbar.hides_windows == is_on {
            return;
        }
        if is_on {
            self.back_up(Kind::Risk, cx);
        }
        self.settings.taskbar.hides_windows = is_on;
        self.bar_changed(cx);
    }

    pub fn toggle_above(&mut self, program: &str, cx: &mut Context<Self>) {
        let program = program.to_owned();
        self.change_bar(|bar| bar.toggle_above(&program), cx);
    }

    pub fn windows_bar_stays(&mut self, cx: &mut Context<Self>) {
        self.hide_windows_bar(false, cx);
        self.show_problem("problem.windows_bar_stays", cx);
    }

    pub fn taskbar_failed(&mut self, cx: &mut Context<Self>) {
        self.close_drawn(cx);
        self.show_problem("problem.taskbar_stopped", cx);
    }
}
