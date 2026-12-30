use crate::language::format_size;
use crate::main_window::MainWindow;
use crate::style::*;
use gpui::*;
use std::time::{Duration, Instant};
use super::super::WheelWindow;
use super::graph::{Series, graph};
use super::{Panel, Tool, rows};
use yncorkit_platform::network::{Adapter, AdapterKind, Traffic};

const PAUSE: Duration = Duration::from_secs(1);
const SMALLEST_TOP: f32 = 64. * 1024.;
const GRAPH_HEIGHT: f32 = 58.;
const SHORT_GRAPH: f32 = 24.;

#[derive(Default)]
pub struct Network {
    kind: Option<AdapterKind>,
    bits_per_second: u64,
    received: Series,
    sent: Series,
    has_failed: bool,
    _reading: Option<Task<()>>,
}

struct Reading {
    adapter: Adapter,
    traffic: Traffic,
    time: Instant,
}

impl Reading {
    fn take() -> Option<Self> {
        let adapter = Adapter::active().ok()?;
        let traffic = adapter.traffic().ok()?;
        Some(Self { adapter, traffic, time: Instant::now() })
    }

    fn since(&self, earlier: &Self) -> Option<(f32, f32)> {
        let seconds = self.time.duration_since(earlier.time).as_secs_f32();
        if seconds <= 0. || !self.adapter.is_same(&earlier.adapter) {
            return None;
        }
        let rate = |now: u64, before: u64| now.saturating_sub(before) as f32 / seconds;
        Some((
            rate(self.traffic.received, earlier.traffic.received),
            rate(self.traffic.sent, earlier.traffic.sent),
        ))
    }
}

impl Network {
    pub fn start(cx: &mut Context<WheelWindow>) -> Self {
        let reading = cx.spawn(async move |this, cx| {
            let mut earlier: Option<Reading> = None;
            loop {
                let now = cx.background_spawn(async { Reading::take() }).await;
                let shown = this.update(cx, |this, cx| {
                    if let Some(panel) = &mut this.panel {
                        panel.network.show(now.as_ref(), earlier.as_ref());
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    return;
                }
                earlier = now;
                cx.background_executor().timer(PAUSE).await;
            }
        });
        Self { _reading: Some(reading), ..Self::default() }
    }

    fn show(&mut self, now: Option<&Reading>, earlier: Option<&Reading>) {
        self.has_failed = now.is_none();
        self.kind = now.map(|now| now.adapter.kind);
        self.bits_per_second = now.map_or(0, |now| now.adapter.bits_per_second);
        if let Some((received, sent)) = now.zip(earlier).and_then(|(now, earlier)| now.since(earlier)) {
            self.received.add(received);
            self.sent.add(sent);
        }
    }
}

impl WheelWindow {
    pub fn network_card(&self, panel: &Panel, cx: &mut Context<Self>) -> Div {
        let main = panel.main.read(cx);
        let network = &panel.network;
        let state = match network.kind {
            _ if network.has_failed => main.text("network.none"),
            None => main.text("speed.checking"),
            Some(kind) => {
                let name = main.text(match kind {
                    AdapterKind::Cable => "network.cable",
                    AdapterKind::Wifi => "network.wifi",
                    AdapterKind::Tunnel => "network.vpn",
                    AdapterKind::Other => "network.other",
                });
                match written_link(network.bits_per_second) {
                    Some(speed) if kind != AdapterKind::Tunnel => {
                        main.text("network.link").replace("{name}", &name).replace("{speed}", &speed).into()
                    }
                    _ => name,
                }
            }
        };
        let top = network.received.largest().max(network.sent.largest()).max(SMALLEST_TOP);
        let height = if panel.tool == Tool::Internet { SHORT_GRAPH } else { GRAPH_HEIGHT };
        let tiles = [
            ("network.download", &network.received, self.light()),
            ("network.upload", &network.sent, accent_color()),
        ];
        let tiles = tiles.map(|(name, series, color)| {
            let speed = series.latest().map_or("...".into(), |speed| written_speed(main, speed));
            rows::tile()
                .child(rows::faint(12.).child(main.text(name)))
                .child(title(19., speed).truncate())
                .child(div().h(px(height)).mt(px(6.)).child(graph(series.clone(), top, color)))
        });
        rows::card()
            .flex_shrink_0()
            .child(rows::heading(main.text("network.title"), Some(state)))
            .child(rows::tiles().children(tiles))
    }
}

fn written_speed(main: &MainWindow, bytes: f32) -> SharedString {
    let size = format_size(&main.translation, bytes as u64);
    main.text("network.per_second").replace("{size}", &size).into()
}

fn written_link(bits: u64) -> Option<String> {
    let megabits = bits / 1_000_000;
    match megabits {
        0 => None,
        1..1000 => Some(format!("{megabits} Mbps")),
        _ if megabits.is_multiple_of(1000) => Some(format!("{} Gbps", megabits / 1000)),
        _ => Some(format!("{:.1} Gbps", megabits as f64 / 1000.)),
    }
}

#[cfg(test)]
mod tests {
    use super::written_link;

    #[test]
    fn link_speeds_are_short() {
        let written = [0, 866_000_000, 1_000_000_000, 2_500_000_000].map(written_link);
        let written = written.each_ref().map(Option::as_deref);
        assert_eq!(written, [None, Some("866 Mbps"), Some("1 Gbps"), Some("2.5 Gbps")]);
    }
}
