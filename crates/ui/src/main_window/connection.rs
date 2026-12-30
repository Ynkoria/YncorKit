use gpui::*;
use super::MainWindow;
use yncorkit_connection::{Cause, find_causes};

pub enum Connection {
    Checking,
    Checked(Vec<Cause>),
}

impl MainWindow {
    pub fn check_connection(&mut self, cx: &mut Context<Self>) {
        self.hide_secrets();
        let job = cx.background_spawn(async { find_causes() });
        self._checking = Some(cx.spawn(async move |this, cx| {
            let causes = job.await;
            let _ = this.update(cx, |this, cx| {
                this.connection = Some(Connection::Checked(causes));
                cx.notify();
            });
        }));
        self.connection = Some(Connection::Checking);
        cx.notify();
    }
}
