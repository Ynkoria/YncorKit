use crate::Result;
use crate::com::ComSession;
use crate::file::{FoundFile, Skipped, is_real_folder, open_unchanged};
use std::cell::Cell;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use super::capacity::has_room;
use windows::Win32::Foundation::E_ABORT;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance,
};
use windows::Win32::UI::Shell::{
    FOF_ALLOWUNDO, FOF_NO_UI, FOFX_EARLYFAILURE, FOFX_RECYCLEONDELETE, FileOperation,
    IFileOperation, IFileOperationProgressSink, IFileOperationProgressSink_Impl, IShellItem,
    SHCreateItemFromParsingName, TSF_DELETE_RECYCLE_IF_POSSIBLE,
};
use windows::core::{HRESULT, HSTRING, PCWSTR, Ref, implement};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    ToBin,
    Deleted,
}

pub fn send(found: &FoundFile, root: &Path) -> std::result::Result<Sent, Skipped> {
    drop(open_unchanged(found, root)?);
    move_to_bin(&found.path, found.size)
}

pub fn send_folder(folder: &Path, size: u64, root: &Path) -> std::result::Result<Sent, Skipped> {
    let details = fs::symlink_metadata(folder).map_err(|_| Skipped::Missing)?;
    let (Ok(place), Ok(root)) = (fs::canonicalize(folder), fs::canonicalize(root)) else {
        return Err(Skipped::Denied);
    };
    if !is_real_folder(&details) || place.parent() != Some(&root) {
        return Err(Skipped::Changed);
    }
    move_to_bin(folder, size)
}

fn move_to_bin(path: &Path, size: u64) -> std::result::Result<Sent, Skipped> {
    if !has_room(path, size) {
        return Err(Skipped::NoRoomInBin);
    }
    match recycle(path) {
        Ok(_) if path.exists() => Err(Skipped::Denied),
        Ok(in_bin) => Ok(if in_bin { Sent::ToBin } else { Sent::Deleted }),
        Err(error) if error.code() == E_ABORT => Err(Skipped::NoRoomInBin),
        Err(_) => Err(Skipped::Denied),
    }
}

fn recycle(path: &Path) -> Result<bool> {
    let _com = ComSession::open(COINIT_APARTMENTTHREADED);
    let in_bin = Rc::new(Cell::new(false));
    let sink: IFileOperationProgressSink = OnlyRecycle(in_bin.clone()).into();
    unsafe {
        let operation: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)?;
        operation.SetOperationFlags(
            FOF_ALLOWUNDO | FOF_NO_UI | FOFX_RECYCLEONDELETE | FOFX_EARLYFAILURE,
        )?;
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        operation.DeleteItem(&item, &sink)?;
        operation.PerformOperations()?;
        if operation.GetAnyOperationsAborted()?.as_bool() {
            return Err(E_ABORT.into());
        }
    }
    Ok(in_bin.get())
}

#[implement(IFileOperationProgressSink)]
struct OnlyRecycle(Rc<Cell<bool>>);

impl IFileOperationProgressSink_Impl for OnlyRecycle_Impl {
    fn PreDeleteItem(&self, flags: u32, _: Ref<IShellItem>) -> Result<()> {
        if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 == 0 {
            return Err(E_ABORT.into());
        }
        Ok(())
    }

    fn PostDeleteItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: HRESULT,
        item_in_bin: Ref<IShellItem>,
    ) -> Result<()> {
        self.0.set(item_in_bin.is_some());
        Ok(())
    }

    fn StartOperations(&self) -> Result<()> {
        Ok(())
    }

    fn FinishOperations(&self, _: HRESULT) -> Result<()> {
        Ok(())
    }

    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Err(E_ABORT.into())
    }

    fn PostRenameItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Ok(())
    }

    fn PreMoveItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }

    fn PostMoveItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Ok(())
    }

    fn PreCopyItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }

    fn PostCopyItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Ok(())
    }

    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Err(E_ABORT.into())
    }

    fn PostNewItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: &PCWSTR,
        _: u32,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Ok(())
    }

    fn UpdateProgress(&self, _: u32, _: u32) -> Result<()> {
        Ok(())
    }

    fn ResetTimer(&self) -> Result<()> {
        Ok(())
    }

    fn PauseTimer(&self) -> Result<()> {
        Ok(())
    }

    fn ResumeTimer(&self) -> Result<()> {
        Ok(())
    }
}
