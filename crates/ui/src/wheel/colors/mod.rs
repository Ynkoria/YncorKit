mod palette;
mod recent;
mod strip;
mod theory;

use crate::color_chooser::{Chosen, ColorChooser};
use crate::main_window::MainWindow;
use crate::style::*;
use crate::text_box::{Submitted, TextBox};
use gpui::*;
use super::control::native_window;
use super::cover::open_popup;
use super::{ColorFormat, Tool, cover};
use yncorkit_colors::{Color, Palette, Rule};
use yncorkit_platform::journal;
use yncorkit_platform::overlay::{Dock, self};
use yncorkit_platform::screen;
use yncorkit_platform::shortcut::ScreenPoint;

const TOP: f32 = 44.;
const STRIP: (f32, f32) = (260., 46.);
const OPEN: (f32, f32) = (380., 660.);

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Chooser,
    Palette,
    Theory,
}

pub struct ColorPanel {
    main: Entity<MainWindow>,
    at: ScreenPoint,
    is_open: bool,
    tab: Tab,
    color: Color,
    recent: Vec<Color>,
    palette: Palette,
    input: Entity<TextBox>,
    copied: Option<SharedString>,
    chooser: Entity<ColorChooser>,
    focus: FocusHandle,
    _subscriptions: [Subscription; 2],
}

struct Opened(WindowHandle<ColorPanel>);

impl Global for Opened {}

pub fn show(color: Color, is_open: bool, main: &Entity<MainWindow>, cx: &mut App) {
    let at = screen::pointer();
    let opened = cx.try_global::<Opened>().map(|opened| opened.0);
    let updated = opened.is_some_and(|window| {
        let updated = window.update(cx, |panel, window, cx| {
            panel.at = at;
            panel.pick(color, cx);
            panel.set_open(is_open || panel.is_open, window, cx);
        });
        updated.is_ok()
    });
    if !updated {
        let main = main.clone();
        let place = move |native| overlay::dock(native, at, dock(is_open, false));
        open_popup(cx, place, move |window, cx| {
            ColorPanel::new(color, is_open, at, main, window, cx)
        });
    }
}

pub fn remember(color: Color, main: &Entity<MainWindow>, cx: &mut App) {
    if recent::add(&mut recent::load(), color).is_err() {
        main.update(cx, |main, cx| main.show_problem("problem.colors_not_saved", cx));
    }
}

fn dock(is_open: bool, takes_focus: bool) -> Dock {
    let (width, height) = if is_open { OPEN } else { STRIP };
    Dock {
        top: TOP,
        width: Some(width),
        height: Some(height),
        takes_focus,
    }
}

impl ColorPanel {
    fn new(
        color: Color,
        is_open: bool,
        at: ScreenPoint,
        main: Entity<MainWindow>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        if let Some(handle) = window.window_handle().downcast::<Self>() {
            cx.set_global(Opened(handle));
        }
        let hint = main.read(cx).text("colors.write");
        let input = cx.new(|cx| TextBox::writing(hint, cx));
        let chooser = cx.new(|_| ColorChooser::new(color, 170., 18.));
        let submitted = cx.subscribe(&input, |this, input, _: &Submitted, cx| {
            if let Some(color) = Color::parse(input.read(cx).text()) {
                this.pick(color, cx);
            }
        });
        let chosen = cx.subscribe(&chooser, |this, _, chosen: &Chosen, cx| {
            this.set_color(chosen.0, cx);
        });
        let mut panel = Self {
            main,
            at,
            is_open,
            tab: Tab::Chooser,
            color,
            recent: recent::load(),
            palette: Palette::new(color, Rule::Analogous),
            input,
            copied: None,
            chooser,
            focus: cx.focus_handle(),
            _subscriptions: [submitted, chosen],
        };
        panel.pick(color, cx);
        panel
    }

    fn text(&self, name: &str, cx: &App) -> SharedString {
        self.main.read(cx).text(name)
    }

    fn pick(&mut self, color: Color, cx: &mut Context<Self>) {
        self.set_color(color, cx);
        if recent::add(&mut self.recent, color).is_err() {
            self.main.update(cx, |main, cx| main.show_problem("problem.colors_not_saved", cx));
        }
    }

    fn set_color(&mut self, color: Color, cx: &mut Context<Self>) {
        self.color = color;
        self.chooser.update(cx, |chooser, cx| chooser.show(color, cx));
        self.copied = None;
        self.palette.build(color);
        self.input.update(cx, |input, cx| input.set_text(&color.hex(), cx));
        cx.notify();
    }

    fn set_open(&mut self, is_open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.is_open = is_open;
        let at = self.at;
        if let Some(native) = native_window(window) {
            cx.spawn(async move |_, _| {
                if let Err(error) = overlay::dock(native, at, dock(is_open, is_open)) {
                    journal::note(format_args!("Could not move the color panel: {error}"));
                }
            })
            .detach();
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn copy(&mut self, text: String, cx: &mut Context<Self>) {
        self.copied = Some(text.clone().into());
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        cx.notify();
    }

    fn pick_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_open(false, window, cx);
        let main = self.main.clone();
        cx.defer(move |cx| cover::open(Tool::ColorPicker, &main, cx));
    }

    fn press_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let is_writing = self.input.read(cx).focus.is_focused(window);
        match event.keystroke.key.as_str() {
            "escape" => self.set_open(false, window, cx),
            "space" if !is_writing && self.tab == Tab::Palette => self.shuffle(cx),
            _ => {}
        }
    }

    fn details(&self, cx: &mut Context<Self>) -> Div {
        let formats = [ColorFormat::Hex, ColorFormat::Rgb, ColorFormat::Hsl];
        let rows = formats.into_iter().enumerate().map(|(index, format)| {
            let text = format.write(self.color);
            let shown = SharedString::from(text.clone());
            let is_copied = self.copied.as_ref() == Some(&shown);
            let shown = if is_copied { self.text("wheel.copied", cx) } else { shown };
            button(("format", index), ButtonKind::Plain, None, shown)
                .w_full()
                .on_click(cx.listener(move |this, _, _, cx| this.copy(text.clone(), cx)))
        });
        let rows: Vec<_> = rows.collect();
        div()
            .flex()
            .gap(px(12.))
            .child(
                div()
                    .w(px(104.))
                    .rounded(corner_size(9.))
                    .border_1()
                    .border_color(line_color())
                    .bg(rgb(self.color.number())),
            )
            .child(div().flex().flex_col().flex_1().gap(px(6.)).children(rows))
    }

    fn tabs(&self, cx: &mut Context<Self>) -> Div {
        let tabs = [(Tab::Chooser, "chooser"), (Tab::Palette, "palette"), (Tab::Theory, "theory")];
        let tabs = tabs.map(|(tab, name)| {
            let kind = if self.tab == tab { ButtonKind::Accent } else { ButtonKind::Plain };
            button(name, kind, None, self.text(&format!("colors.{name}"), cx))
                .flex_1()
                .px(px(4.))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.tab = tab;
                    window.focus(&this.focus, cx);
                    cx.notify();
                }))
        });
        div().flex().gap(px(6.)).children(tabs)
    }

    fn swatch(&self, id: impl Into<ElementId>, color: Color, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(color.hex())
            .tab_index(0)
            .bg(rgb(color.number()))
            .border_1()
            .border_color(shade(0x30))
            .cursor_pointer()
            .hover(|style| style.border_color(rgb(text_color())))
            .focus_visible(|style| style.border_color(rgb(text_color())))
            .on_click(cx.listener(move |this, _, _, cx| {
                let text = this.main.read(cx).settings.tools.color_format.write(color);
                this.set_color(color, cx);
                this.copy(text, cx);
            }))
    }

    fn recent_colors(&self, cx: &mut Context<Self>) -> Div {
        let colors = self.recent.iter().enumerate();
        let colors = colors.map(|(index, color)| {
            self.swatch(("recent", index), *color, cx).size(px(26.)).rounded_full()
        });
        let colors: Vec<_> = colors.collect();
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .pt(px(12.))
            .border_t_1()
            .border_color(line_color())
            .child(muted(12.5).child(self.text("colors.recent", cx)))
            .child(div().flex().flex_wrap().gap(px(8.)).children(colors))
    }

    fn body(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let pick = self.text("colors.pick", cx);
        let tab = match self.tab {
            Tab::Chooser => div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(self.chooser.clone())
                .child(self.input.clone()),
            Tab::Palette => self.palette_maker(cx),
            Tab::Theory => self.theory(cx),
        };
        div()
            .id("colors")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(12.))
            .p(px(14.))
            .overflow_y_scroll()
            .child(self.details(cx))
            .child(
                button("pick", ButtonKind::Accent, Some(icon!("picker")), pick)
                    .on_click(cx.listener(|this, _, window, cx| this.pick_again(window, cx))),
            )
            .child(self.tabs(cx))
            .child(tab)
            .child(self.recent_colors(cx))
    }
}

impl Render for ColorPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = self.is_open.then(|| self.body(cx));
        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded_l(corner_size(if self.is_open { 12. } else { 11. }))
            .border_1()
            .border_r_0()
            .border_color(faded(highlight_color(), 0x80))
            .bg(if self.is_open { faded(surface_color(), 0xf4) } else { rgb(self.color.number()) })
            .font(app_font())
            .text_size(font_size(13.5))
            .text_color(rgb(text_color()))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event, window, cx| this.press_key(event, window, cx)))
            .child(self.strip(cx))
            .children(body)
    }
}
