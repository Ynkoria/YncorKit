use gpui::*;
use super::{MAX_SHOWN, MainWindow, Page};
use yncorkit_notebook::{Day, Note, Screenshot, Video, screenshots_folder, videos_folder, notes_folder};
use yncorkit_platform::folders;
use yncorkit_platform::time::local;

pub const RECENT: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Note,
    Screenshot,
    Video,
}

impl Kind {
    pub const ALL: [Self; 3] = [Self::Note, Self::Screenshot, Self::Video];

    pub fn name(self) -> &'static str {
        match self {
            Self::Note => "notes",
            Self::Screenshot => "screenshots",
            Self::Video => "videos",
        }
    }

    pub fn page(self) -> Page {
        match self {
            Self::Note => Page::Notes,
            Self::Screenshot => Page::Screenshots,
            Self::Video => Page::Videos,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SavedOrder {
    #[default]
    Newest,
    Oldest,
    Name,
}

impl SavedOrder {
    pub const ALL: [Self; 3] = [Self::Newest, Self::Oldest, Self::Name];

    pub fn name(self) -> &'static str {
        match self {
            Self::Newest => "newest",
            Self::Oldest => "oldest",
            Self::Name => "name",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Item<'a> {
    Note(&'a str, &'a Note),
    Screenshot(&'a Screenshot),
    Video(&'a Video),
}

impl<'a> Item<'a> {
    pub fn kind(self) -> Kind {
        match self {
            Self::Note(..) => Kind::Note,
            Self::Screenshot(_) => Kind::Screenshot,
            Self::Video(_) => Kind::Video,
        }
    }

    pub fn title(self) -> &'a str {
        match self {
            Self::Note(_, note) => note.text.lines().next().unwrap_or_default(),
            Self::Screenshot(shot) => &shot.name,
            Self::Video(video) => &video.name,
        }
    }

    pub fn text(self) -> &'a str {
        match self {
            Self::Note(_, note) => &note.text,
            _ => self.title(),
        }
    }

    pub fn size(self) -> u64 {
        match self {
            Self::Note(..) => 0,
            Self::Screenshot(shot) => shot.size,
            Self::Video(video) => video.size,
        }
    }

    pub fn moment(self) -> (String, String) {
        let time = match self {
            Self::Note(date, note) => return (date.to_owned(), note.time.clone()),
            Self::Screenshot(shot) => shot.modified,
            Self::Video(video) => video.modified,
        };
        local(time).map_or_else(Default::default, |time| {
            (time.date(), format!("{:02}:{:02}:{:02}", time.hour, time.minute, time.second))
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum OpenList {
    Order,
    New,
    Item(usize),
}

#[derive(Default)]
pub struct Library {
    pub kind: Option<Kind>,
    pub order: SavedOrder,
    pub shows_all: bool,
    pub open_list: Option<OpenList>,
    pub changed: Option<Kind>,
}

impl MainWindow {
    pub fn saved_items(&self, kind: Kind) -> Vec<Item<'_>> {
        match kind {
            Kind::Note => {
                let days = self.notes.iter().flatten();
                let notes = days.flat_map(|day: &Day| {
                    day.notes.iter().map(|note| Item::Note(&day.date, note))
                });
                notes.collect()
            }
            Kind::Screenshot => {
                self.gallery.screenshots.iter().flatten().map(Item::Screenshot).collect()
            }
            Kind::Video => self.videos.list.iter().flatten().map(Item::Video).collect(),
        }
    }

    pub fn is_library_read(&self) -> bool {
        self.notes.is_some() && self.gallery.screenshots.is_some() && self.videos.list.is_some()
    }

    pub fn sorted_items(&self, kinds: &[Kind], order: SavedOrder) -> Vec<Item<'_>> {
        let mut items: Vec<_> = kinds.iter().flat_map(|kind| self.saved_items(*kind)).collect();
        match order {
            SavedOrder::Newest => items.sort_by_cached_key(|item| std::cmp::Reverse(item.moment())),
            SavedOrder::Oldest => items.sort_by_cached_key(|item| item.moment()),
            SavedOrder::Name => items.sort_by_cached_key(|item| item.title().to_lowercase()),
        }
        items
    }

    pub fn pictures_wanted(&self) -> usize {
        if self.page == Page::Saved && !self.library.shows_all { RECENT } else { MAX_SHOWN }
    }

    pub fn change_library(&mut self, change: impl FnOnce(&mut Library), cx: &mut Context<Self>) {
        let was_whole = self.library.shows_all;
        change(&mut self.library);
        if self.library.shows_all && !was_whole {
            self.refresh_notes(cx);
        }
        cx.notify();
    }

    pub fn toggle_saved_view(&mut self, as_list: bool, cx: &mut Context<Self>) {
        self.settings.saved_as_list = as_list;
        self.save_settings(cx);
        cx.notify();
    }

    pub fn saved_folder(&self) -> Option<std::path::PathBuf> {
        match self.library.kind {
            Some(Kind::Note) => notes_folder().ok(),
            Some(Kind::Screenshot) => screenshots_folder().ok(),
            Some(Kind::Video) => videos_folder().ok(),
            None => folders::app_data().ok(),
        }
    }
}
