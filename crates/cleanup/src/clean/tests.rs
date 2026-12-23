use crate::place::{Place, Root};
use crate::walk::Walk;
use std::fs::{File, FileTimes};
use std::os::windows::fs::{FileTimesExt, OpenOptionsExt};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use std::{env, io, process};
use super::*;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> io::Result<Self> {
        let path = env::temp_dir().join(format!("yncorkit-{name}-{}", process::id()));
        fs::create_dir_all(path.join("inside/nested"))?;
        fs::create_dir_all(path.join("outside"))?;
        Ok(Self(path))
    }

    fn write(&self, name: &str, age: Duration) -> io::Result<PathBuf> {
        let path = self.0.join(name);
        fs::write(&path, "1234")?;
        let time = SystemTime::now() - age;
        let times = FileTimes::new().set_modified(time).set_accessed(time);
        File::options()
            .write(true)
            .open(&path)?
            .set_times(times.set_created(time))?;
        Ok(path)
    }

    fn link(&self, name: &str, target: &str) -> io::Result<()> {
        let path = |name: &str| self.0.join(name.replace('/', "\\"));
        let output = Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .args([path(name), path(target)])
            .output()?;
        assert!(output.status.success());
        Ok(())
    }

    fn find(&self, name: &str, lock: Option<PathBuf>) -> Vec<Item> {
        let walk = Walk {
            place: Place::UserTemp,
            min_age: DAY,
            min_size: 0,
            now: SystemTime::now(),
            cancelled: &AtomicBool::new(false),
        };
        walk.find(Root {
            path: self.0.join(name),
            lock,
        })
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn delete(items: Vec<Item>) -> Report {
    clean(vec![Choice::Delete(items)], &Progress::default())
}

#[test]
fn only_old_files_inside_the_folder_are_deleted() -> io::Result<()> {
    let folder = Folder::new("age")?;
    let new = folder.write("inside/new", Duration::ZERO)?;
    let precious = folder.write("outside/precious", DAY * 3)?;
    let old = folder.write("inside/old", DAY * 3)?;
    folder.write("inside/nested/old", DAY * 3)?;
    folder.link("inside/link", "outside")?;

    let items = folder.find("inside", None);
    assert_eq!(items.len(), 2);
    let report = delete(items);
    assert_eq!(report.deleted, Amount { files: 2, bytes: 8 });
    assert!(new.exists() && precious.exists() && !old.exists());
    assert!(!folder.0.join("inside/nested").exists());
    assert!(folder.0.join("inside").exists());
    assert_eq!(folder.find("inside/link", None), []);
    Ok(())
}

#[test]
fn a_folder_swapped_for_a_link_is_not_followed() -> io::Result<()> {
    let folder = Folder::new("swap")?;
    let time = Duration::from_secs(3 * 24 * 60 * 60);
    folder.write("inside/nested/same", time)?;
    let items = folder.find("inside", None);
    fs::rename(folder.0.join("inside/nested"), folder.0.join("outside/moved"))?;
    folder.link("inside/nested", "outside/moved")?;
    let report = delete(items);
    assert_eq!((report.deleted.files, report.left), (0, 1));
    assert!(folder.0.join("outside/moved/same").exists());
    Ok(())
}

#[test]
fn paths_outside_the_root_are_refused() -> io::Result<()> {
    let folder = Folder::new("root")?;
    let precious = folder.write("outside/precious", DAY * 3)?;
    let mut items = folder.find("outside", None);
    for path in ["inside", "inside/../inside", "outsid"] {
        for item in &mut items {
            item.root = Arc::new(Root {
                path: folder.0.join(path),
                lock: None,
            });
        }
        assert_eq!(delete(items.clone()).left, 1);
        let recycled = clean(vec![Choice::Recycle(items.clone())], &Progress::default());
        assert_eq!((recycled.recycled.files, recycled.left), (0, 1));
    }
    assert!(precious.exists());
    Ok(())
}

#[test]
fn open_changed_and_missing_files_are_skipped() -> io::Result<()> {
    let folder = Folder::new("skip")?;
    let open = folder.write("inside/open", DAY * 3)?;
    let changed = folder.write("inside/changed", DAY * 3)?;
    let missing = folder.write("inside/missing", DAY * 3)?;
    let items = folder.find("inside", None);
    let _open = File::open(&open)?;
    fs::write(&changed, "new content")?;
    fs::remove_file(missing)?;
    let report = delete(items);
    assert_eq!((report.deleted.files, report.in_use, report.left), (0, 1, 1));
    assert!(open.exists() && changed.exists());
    Ok(())
}

#[test]
fn a_running_browser_keeps_its_files() -> io::Result<()> {
    let folder = Folder::new("lock")?;
    let kept = folder.write("inside/page", DAY * 3)?;
    let lock = folder.write("outside/lockfile", DAY)?;
    let items = folder.find("inside", Some(lock.clone()));
    let running = File::options().write(true).share_mode(0).open(&lock)?;
    assert_eq!(delete(items.clone()).in_use, 1);
    assert!(kept.exists());
    drop(running);
    assert_eq!(delete(items).deleted.files, 1);
    Ok(())
}

#[test]
fn a_stopped_cleaning_deletes_nothing_more() -> io::Result<()> {
    let folder = Folder::new("stop")?;
    let kept = folder.write("inside/old", DAY * 3)?;
    let progress = Progress::default();
    progress.cancelled.store(true, Ordering::Relaxed);
    let report = clean(vec![Choice::Delete(folder.find("inside", None))], &progress);
    assert!(report.stopped && kept.exists());
    Ok(())
}
