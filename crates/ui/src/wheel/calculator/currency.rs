use crate::style::*;
use gpui::prelude::*;
use gpui::*;
use std::fs;
use std::path::Path;
use std::time::Duration;
use super::history::faint;
use super::{Calculator, chosen};
use yncorkit_actions::app_data;
use yncorkit_calculator::{Rates, format_result};
use yncorkit_platform::download::download;
use yncorkit_platform::journal;

const ADDRESS: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";
const FILE_NAME: &str = "rates.xml";
const FRESH_FOR: Duration = Duration::from_secs(4 * 60 * 60);

#[derive(Default)]
pub struct Currency {
    pub rates: Option<Rates>,
    pub from: String,
    pub to: String,
    picking: Option<Side>,
    is_old: bool,
    loading: Option<Task<()>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    From,
    To,
}

impl Currency {
    pub fn new(from: String, to: String) -> Self {
        Self { from, to, ..Self::default() }
    }
}

impl Calculator {
    pub fn load_rates(&mut self, cx: &mut Context<Self>) {
        if self.currency.loading.is_some() || (self.currency.rates.is_some() && !self.currency.is_old) {
            return;
        }
        let job = cx.background_spawn(async { rates() });
        self.currency.loading = Some(cx.spawn(async move |this, cx| {
            let (rates, is_old) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.currency.rates = rates;
                this.currency.is_old = is_old;
                this.currency.loading = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub fn currency(&self, cx: &mut Context<Self>) -> Div {
        let currency = &self.currency;
        let swap = button("swap", ButtonKind::Plain, None, "⇄".into()).on_click(cx.listener(
            |this, _, window, cx| {
                std::mem::swap(&mut this.currency.from, &mut this.currency.to);
                this.save_currency(window, cx);
            },
        ));
        let sides = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(self.side(Side::From, &currency.from, cx))
            .child(swap)
            .child(self.side(Side::To, &currency.to, cx));
        let codes = currency.picking.zip(currency.rates.as_ref()).map(|(side, rates)| {
            let used = if side == Side::From { &currency.from } else { &currency.to };
            let codes = rates.codes().map(|code| self.code(side, code, code == used, cx));
            div().flex().flex_wrap().gap(px(5.)).children(codes.collect::<Vec<_>>())
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(sides)
            .children(codes)
            .child(self.rates_note(cx))
    }

    fn side(&self, side: Side, code: &str, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = if side == Side::From { "from" } else { "to" };
        let kind = chosen(self.currency.picking == Some(side));
        button(id, kind, None, code.to_owned().into())
            .flex_1()
            .h(px(38.))
            .text_size(font_size(16.))
            .on_click(cx.listener(move |this, _, _, cx| {
                let open = this.currency.picking == Some(side);
                this.currency.picking = (!open).then_some(side);
                cx.notify();
            }))
    }

    fn code(&self, side: Side, code: &str, used: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let text = SharedString::from(code.to_owned());
        let code = text.clone();
        button(text.clone(), chosen(used), None, text).px(px(8.)).on_click(cx.listener(
            move |this, _, window, cx| {
                match side {
                    Side::From => this.currency.from = code.to_string(),
                    Side::To => this.currency.to = code.to_string(),
                }
                this.currency.picking = None;
                this.save_currency(window, cx);
            },
        ))
    }

    fn save_currency(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (from, to) = (self.currency.from.clone(), self.currency.to.clone());
        self.main.update(cx, |main, cx| {
            main.settings.tools.currency_from = from;
            main.settings.tools.currency_to = to;
            main.save_settings(cx);
        });
        self.focus_input(window, cx);
        cx.notify();
    }

    fn rates_note(&self, cx: &mut Context<Self>) -> Div {
        let currency = &self.currency;
        let note = faint(12.).flex().flex_col().gap(px(3.));
        let Some(rates) = &currency.rates else {
            let is_loading = currency.loading.is_some();
            let text = if is_loading { "rates_loading" } else { "rates_failed" };
            let retry = self.text("calculator.retry", cx);
            return note.child(self.text(&format!("calculator.{text}"), cx)).when(!is_loading, |note| {
                note.items_start().child(
                    button("retry", ButtonKind::Plain, None, retry)
                        .on_click(cx.listener(|this, _, _, cx| this.load_rates(cx))),
                )
            });
        };
        let rate = rates.rate(&currency.from, &currency.to).map(|rate| {
            let rate = format_result((rate * 1e4).round() / 1e4, &self.decimal);
            format!("1 {} = {rate} {}", currency.from, currency.to)
        });
        let date = rates.date.split('-').rev().collect::<Vec<_>>().join(".");
        let source = self.text("calculator.rates_source", cx).replace("{date}", &date);
        let old = currency.is_old.then(|| {
            div().text_color(rgb(alert_color())).child(self.text("calculator.rates_old", cx))
        });
        note.children(rate.map(|rate| div().text_color(rgb(text_color())).text_size(font_size(13.5)).child(rate)))
            .child(source)
            .children(old)
    }
}

fn rates() -> (Option<Rates>, bool) {
    let path = app_data().ok().map(|folder| folder.join(FILE_NAME));
    let saved = path.as_deref().and_then(|path| fs::read_to_string(path).ok());
    let saved = saved.and_then(|content| Rates::read(&content));
    if saved.is_some() && path.as_deref().is_some_and(is_fresh) {
        return (saved, false);
    }
    let page = download(ADDRESS)
        .inspect_err(|error| journal::note(format_args!("Could not download the exchange rates: {error}")))
        .ok()
        .and_then(|page| String::from_utf8(page).ok());
    let Some((page, rates)) = page.and_then(|page| Rates::read(&page).map(|rates| (page, rates))) else {
        return (saved, true);
    };
    if let Some(Err(error)) = path.map(|path| fs::write(path, page)) {
        journal::note(format_args!("Could not keep the exchange rates: {error}"));
    }
    (Some(rates), false)
}

fn is_fresh(path: &Path) -> bool {
    let changed = fs::metadata(path).and_then(|details| details.modified());
    changed.is_ok_and(|time| time.elapsed().is_ok_and(|age| age < FRESH_FOR))
}
