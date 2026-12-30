use crate::language::Translation;
use crate::text_box::{Changed, TextBox};
use gpui::*;
use std::path::PathBuf;
use super::MainWindow;
use yncorkit_mods::{
    Folder, MAX_TEXT, Misfit, Mod, Path, Piece, Preview, Saved, Start, Step, load_all, preview,
    remove, save, start_menu,
};
use yncorkit_platform::journal;

const MAX_NAME: usize = 60;
const MAX_EARLIER: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub enum Dragged {
    New(Piece),
    Step(Path),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Selection {
    Start,
    Step(Path),
}

#[derive(Clone)]
struct Earlier {
    draft: Mod,
    file: Option<PathBuf>,
}

pub struct Developer {
    pub draft: Mod,
    pub file: Option<PathBuf>,
    pub saved: Vec<Saved>,
    pub shows_list: bool,
    pub shows_use: bool,
    pub selected: Option<Selection>,
    pub message: Option<&'static str>,
    pub preview: Option<Preview>,
    pub name: Entity<TextBox>,
    pub value: Entity<TextBox>,
    pub programs: Option<Vec<String>>,
    earlier: Vec<Earlier>,
    is_typing: bool,
    trial: Option<Task<()>>,
    _subscriptions: [Subscription; 2],
}

fn empty_mod(translation: &Translation) -> Mod {
    Mod { name: translation.get("mods.unnamed").to_string(), start: Start::Wheel, steps: Vec::new() }
}

pub fn written_text(step: &mut Step) -> Option<&mut String> {
    match step {
        Step::Ask { text: value }
        | Step::Notify { text: value }
        | Step::Note { text: value }
        | Step::CopyText { text: value }
        | Step::OpenPage { address: value }
        | Step::RenameFile { before: value } => Some(value),
        _ => None,
    }
}

impl Developer {
    pub fn new(translation: &Translation, cx: &mut Context<MainWindow>) -> Self {
        let name = cx.new(|cx| TextBox::writing(translation.get("mods.name"), cx));
        let value = cx.new(|cx| TextBox::writing(translation.get("mods.write"), cx));
        let _subscriptions = [
            cx.subscribe(&name, |this, input, _: &Changed, cx| {
                let name: String = input.read(cx).text().chars().take(MAX_NAME).collect();
                if name != this.developer.draft.name {
                    this.developer.draft.name = name;
                    this.developer.message = None;
                    cx.notify();
                }
            }),
            cx.subscribe(&value, |this, input, _: &Changed, cx| {
                let text = input.read(cx).text().chars().take(MAX_TEXT).collect();
                this.write_value(text, cx);
            }),
        ];
        Self {
            draft: empty_mod(translation),
            file: None,
            saved: Vec::new(),
            shows_list: false,
            shows_use: false,
            selected: None,
            message: None,
            preview: None,
            name,
            value,
            programs: None,
            earlier: Vec::new(),
            is_typing: false,
            trial: None,
            _subscriptions,
        }
    }

    pub fn is_trying(&self) -> bool {
        self.trial.is_some()
    }

    pub fn can_undo(&self) -> bool {
        !self.earlier.is_empty()
    }

    pub fn watched(&self) -> Option<Folder> {
        self.draft.start.watched_folder()
    }

    pub fn selected_step(&self) -> Option<(&Path, &Step)> {
        match self.selected.as_ref()? {
            Selection::Step(path) => Some((path, self.draft.step(path)?)),
            Selection::Start => None,
        }
    }

    fn remember(&mut self) {
        self.earlier.push(Earlier { draft: self.draft.clone(), file: self.file.clone() });
        if self.earlier.len() > MAX_EARLIER {
            self.earlier.remove(0);
        }
        self.is_typing = false;
    }

    fn changed(&mut self) {
        self.preview = None;
        self.trial = None;
        self.message = None;
    }
}

impl MainWindow {
    pub fn open_developer(&mut self, cx: &mut Context<Self>) {
        self.developer.saved = load_all();
        self.developer.shows_list = true;
        self.developer.shows_use = false;
        self.show_name(cx);
    }

    fn show_name(&mut self, cx: &mut Context<Self>) {
        let name = self.developer.draft.name.clone();
        self.developer.name.update(cx, |input, cx| input.set_text(&name, cx));
    }

    pub fn change_mod(&mut self, change: Result<Mod, Misfit>, cx: &mut Context<Self>) -> bool {
        let is_fine = change.is_ok();
        match change {
            Ok(changed) if changed != self.developer.draft => {
                self.developer.remember();
                self.developer.draft = changed;
                self.developer.changed();
            }
            Ok(_) => {}
            Err(misfit) => self.developer.message = Some(misfit.name()),
        }
        cx.notify();
        is_fine
    }

    pub fn select_piece(&mut self, selected: Option<Selection>, cx: &mut Context<Self>) {
        self.developer.selected = selected;
        self.developer.is_typing = false;
        let mut step = self.developer.selected_step().map(|(_, step)| step.clone());
        if matches!(step, Some(Step::OpenProgram { .. })) && self.developer.programs.is_none() {
            self.developer.programs = Some(start_menu());
        }
        let text = step.as_mut().and_then(written_text).cloned().unwrap_or_default();
        self.developer.value.update(cx, |input, cx| input.set_text(&text, cx));
        cx.notify();
    }

    fn write_value(&mut self, text: String, cx: &mut Context<Self>) {
        let Some(Selection::Step(path)) = self.developer.selected.clone() else {
            return cx.notify();
        };
        let mut changed = self.developer.draft.clone();
        let Some(written) = changed.step_mut(&path).and_then(written_text) else {
            return cx.notify();
        };
        if *written == text {
            return;
        }
        *written = text;
        if !self.developer.is_typing {
            self.developer.remember();
            self.developer.is_typing = true;
        }
        self.developer.draft = changed;
        self.developer.changed();
        cx.notify();
    }

    pub fn change_start(&mut self, start: Start, cx: &mut Context<Self>) {
        let changed = Mod { start, ..self.developer.draft.clone() };
        let change = changed.check().map(|()| changed);
        if self.change_mod(change, cx) {
            self.select_piece(Some(Selection::Start), cx);
        }
    }

    pub fn change_step(&mut self, step: Step, cx: &mut Context<Self>) {
        let Some(Selection::Step(path)) = self.developer.selected.clone() else {
            return;
        };
        let mut changed = self.developer.draft.clone();
        if let Some(place) = changed.step_mut(&path) {
            *place = step;
            let change = changed.check().map(|()| changed);
            self.change_mod(change, cx);
        }
    }

    pub fn add_piece(&mut self, piece: Piece, cx: &mut Context<Self>) {
        let place = match &self.developer.selected {
            Some(Selection::Step(path)) => path.next(),
            _ => Path { parents: Vec::new(), index: self.developer.draft.steps.len() },
        };
        self.drop_piece(&Dragged::New(piece), place, cx);
    }

    pub fn drop_piece(&mut self, dragged: &Dragged, place: Path, cx: &mut Context<Self>) {
        let draft = &self.developer.draft;
        let (change, place) = match dragged {
            Dragged::New(piece) => {
                if let Some(start) = piece.start() {
                    return self.change_start(start, cx);
                }
                let step = piece.step(self.developer.watched().is_some());
                let change = step.ok_or(Misfit::NoPlace).and_then(|step| draft.insert(&place, step));
                (change, place)
            }
            Dragged::Step(from) => match draft.transfer(from, &place) {
                Ok((changed, place)) => (Ok(changed), place),
                Err(Misfit::InsideItself) => return,
                Err(misfit) => (Err(misfit), place),
            },
        };
        if self.change_mod(change, cx) {
            self.select_piece(Some(Selection::Step(place)), cx);
        }
    }

    pub fn remove_piece(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Some(changed) = self.developer.draft.remove(path) {
            self.select_piece(None, cx);
            self.change_mod(Ok(changed), cx);
        }
    }

    pub fn undo_mod_change(&mut self, cx: &mut Context<Self>) {
        if let Some(earlier) = self.developer.earlier.pop() {
            self.developer.draft = earlier.draft;
            self.developer.file = earlier.file;
            self.developer.changed();
            self.developer.shows_list = false;
            self.select_piece(None, cx);
            self.show_name(cx);
        }
    }

    pub fn open_mod(
        &mut self,
        opened: Option<(Mod, Option<PathBuf>)>,
        cx: &mut Context<Self>,
    ) {
        let (draft, file) = opened.unwrap_or_else(|| (empty_mod(&self.translation), None));
        self.developer.remember();
        self.developer.draft = draft;
        self.developer.file = file;
        self.developer.changed();
        self.developer.shows_list = false;
        self.select_piece(None, cx);
        self.show_name(cx);
    }

    pub fn toggle_mod_list(&mut self, cx: &mut Context<Self>) {
        self.developer.shows_list = !self.developer.shows_list;
        self.developer.message = None;
        if self.developer.shows_list {
            self.developer.saved = load_all();
        }
        cx.notify();
    }

    pub fn save_mod(&mut self, cx: &mut Context<Self>) {
        if self.developer.draft.name.trim().is_empty() {
            self.developer.message = Some("needs_name");
            return cx.notify();
        }
        let file = self.developer.file.as_ref();
        let was_active =
            self.automation.active.iter().any(|saved| Some(&saved.path) == file);
        self.developer.message = Some(match save(&self.developer.draft, self.developer.file.clone()) {
            Ok(path) => {
                self.developer.file = Some(path);
                self.restart_mods(cx);
                if was_active { "saved_off" } else { "saved" }
            }
            Err(error) => {
                journal::note(format_args!("Could not save the mod: {error}"));
                "not_saved"
            }
        });
        cx.notify();
    }

    pub fn remove_mod(&mut self, saved: &Saved, cx: &mut Context<Self>) {
        self.developer.message = Some(match remove(&saved.path) {
            Ok(()) => {
                if self.developer.file.as_ref() == Some(&saved.path) {
                    self.developer.file = None;
                }
                self.forget_mod(&saved.path, cx);
                "removed"
            }
            Err(error) => {
                journal::note(format_args!("Could not remove the mod: {error}"));
                "not_removed"
            }
        });
        self.developer.saved = load_all();
        cx.notify();
    }

    pub fn try_mod(&mut self, cx: &mut Context<Self>) {
        let made = self.developer.draft.clone();
        let job = cx.background_spawn(async move { preview(&made) });
        self.developer.preview = None;
        self.developer.trial = Some(cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.developer.preview = Some(result);
                this.developer.trial = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}
