use gpui::*;
use std::time::SystemTime;
use super::MainWindow;
use yncorkit_performance::Measurement;

#[derive(Default)]
pub struct Performance {
    pub measured: Option<Measurement>,
    pub time: Option<SystemTime>,
    task: Option<Task<()>>,
}

impl Performance {
    pub fn is_measuring(&self) -> bool {
        self.task.is_some()
    }
}

impl MainWindow {
    pub fn measure_performance(&mut self, cx: &mut Context<Self>) {
        if self.performance.is_measuring() {
            return;
        }
        let job = cx.background_spawn(async { Measurement::take() });
        self.performance.task = Some(cx.spawn(async move |this, cx| {
            let measured = job.await;
            let _ = this.update(cx, |this, cx| {
                this.performance = Performance {
                    measured: Some(measured),
                    time: Some(SystemTime::now()),
                    task: None,
                };
                cx.notify();
            });
        }));
        cx.notify();
    }
}
