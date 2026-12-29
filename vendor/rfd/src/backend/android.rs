//! Android: no native file or message dialog.
//!
//! Android's own pickers are the Storage Access Framework (a `startActivityForResult`
//! flow that `android-activity` 0.6 does not expose) and the share sheet; there is no
//! modal `NSOpenPanel`-style API to call synchronously. `rfd` upstream compiles no
//! backend at all for a target that is neither Linux/BSD, macOS, Windows nor wasm32,
//! which makes the crate fail to build for Android (`FileDialog: FilePickerDialogImpl
//! is not satisfied`) even though nothing ever shows a native dialog there.
//!
//! This backend is the honest answer: every dialog reports "nothing chosen" (the same
//! value the crate returns when a user cancels), so an app that draws its own picker
//! — VectorCraft's `apps/vectorcraft-android/src/file_picker.rs` — compiles and works,
//! and one that does not simply sees a cancelled dialog instead of a build error.

use crate::backend::{
    AsyncFilePickerDialogImpl, AsyncFileSaveDialogImpl, AsyncFolderPickerDialogImpl,
    AsyncMessageDialogImpl, DialogFutureType, FilePickerDialogImpl, FileSaveDialogImpl,
    FolderPickerDialogImpl, MessageDialogImpl,
};
use crate::{FileDialog, FileHandle, MessageDialog, MessageDialogResult};
use std::path::PathBuf;

impl FilePickerDialogImpl for FileDialog {
    fn pick_file(self) -> Option<PathBuf> {
        None
    }

    fn pick_files(self) -> Option<Vec<PathBuf>> {
        None
    }
}

impl FileSaveDialogImpl for FileDialog {
    fn save_file(self) -> Option<PathBuf> {
        None
    }
}

impl FolderPickerDialogImpl for FileDialog {
    fn pick_folder(self) -> Option<PathBuf> {
        None
    }

    fn pick_folders(self) -> Option<Vec<PathBuf>> {
        None
    }
}

impl MessageDialogImpl for MessageDialog {
    fn show(self) -> MessageDialogResult {
        MessageDialogResult::Cancel
    }
}

impl AsyncFilePickerDialogImpl for FileDialog {
    fn pick_file_async(self) -> DialogFutureType<Option<FileHandle>> {
        Box::pin(std::future::ready(None))
    }

    fn pick_files_async(self) -> DialogFutureType<Option<Vec<FileHandle>>> {
        Box::pin(std::future::ready(None))
    }
}

impl AsyncFolderPickerDialogImpl for FileDialog {
    fn pick_folder_async(self) -> DialogFutureType<Option<FileHandle>> {
        Box::pin(std::future::ready(None))
    }

    fn pick_folders_async(self) -> DialogFutureType<Option<Vec<FileHandle>>> {
        Box::pin(std::future::ready(None))
    }
}

impl AsyncFileSaveDialogImpl for FileDialog {
    fn save_file_async(self) -> DialogFutureType<Option<FileHandle>> {
        Box::pin(std::future::ready(None))
    }
}

impl AsyncMessageDialogImpl for MessageDialog {
    fn show_async(self) -> DialogFutureType<MessageDialogResult> {
        Box::pin(std::future::ready(MessageDialogResult::Cancel))
    }
}
