use gpui::*;
use super::MainWindow;
use yncorkit_startup::{StartupApp, startup_apps};

#[derive(Default)]
pub struct Startup {
    pub apps: Option<Vec<StartupApp>>,
    task: Option<Task<()>>,
}

impl Startup {
    pub fn is_reading(&self) -> bool {
        self.task.is_some()
    }
}

impl MainWindow {
    pub fn read_startup(&mut self, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async { startup_apps() });
        self.startup.task = Some(cx.spawn(async move |this, cx| {
            let apps = job.await;
            let _ = this.update(cx, |this, cx| {
                this.startup = Startup { apps: Some(apps), task: None };
                cx.notify();
            });
        }));
        cx.notify();
    }
}
