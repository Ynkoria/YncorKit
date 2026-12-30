use crate::place::{Place, Root};
use crate::plan::Category;
use crate::walk::Walk;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::SystemTime;
use yncorkit_platform::file::FoundFile;
use yncorkit_platform::recycle_bin::{BinItem, BinSize, self};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub file: FoundFile,
    pub(crate) root: Arc<Root>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Contents {
    Files(Vec<Item>),
    Bin { size: BinSize, items: Vec<BinItem> },
}

impl Item {
    pub fn short_path(&self) -> &Path {
        let path = &self.file.path;
        path.strip_prefix(&self.root.path).unwrap_or(path)
    }

    pub fn name(&self) -> String {
        let name = self.file.path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    pub fn folder(&self) -> String {
        let root = self.root.path.file_name().unwrap_or_default();
        let folder = self.short_path().parent().unwrap_or(Path::new(""));
        let path = Path::new(root).join(folder);
        path.display().to_string().trim_end_matches('\\').to_owned()
    }
}

impl Contents {
    pub fn find(category: &Category, cancelled: &AtomicBool) -> Self {
        if category.place == Place::RecycleBin {
            let mut items = recycle_bin::contents();
            items.sort_by_key(|item| std::cmp::Reverse(item.size));
            let size = recycle_bin::size(None).unwrap_or_default();
            return Self::Bin { size, items };
        }
        let walk = Walk {
            place: category.place,
            min_age: category.min_age(),
            min_size: category.min_size(),
            now: SystemTime::now(),
            cancelled,
        };
        let roots = category.place.roots();
        let mut items: Vec<_> = roots.into_iter().flat_map(|root| walk.find(root)).collect();
        items.sort_unstable_by(|first, second| {
            let by_size = second.file.size.cmp(&first.file.size);
            by_size.then_with(|| first.file.path.cmp(&second.file.path))
        });
        Self::Files(items)
    }

    pub fn count(&self) -> usize {
        match self {
            Self::Files(items) => items.len(),
            Self::Bin { size, .. } => size.items,
        }
    }

    pub fn bytes(&self) -> u64 {
        match self {
            Self::Files(items) => items.iter().map(|item| item.file.size).sum(),
            Self::Bin { size, .. } => size.bytes,
        }
    }

    pub fn listed(&self) -> usize {
        match self {
            Self::Files(items) => items.len(),
            Self::Bin { items, .. } => items.len(),
        }
    }

    pub fn entry(&self, index: usize) -> Option<(&Path, u64)> {
        match self {
            Self::Files(items) => items
                .get(index)
                .map(|item| (item.short_path(), item.file.size)),
            Self::Bin { items, .. } => items.get(index).map(|item| (item.path.as_path(), item.size)),
        }
    }
}
