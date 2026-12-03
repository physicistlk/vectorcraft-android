//! The Android file service: `craft::host::Files` over the in-app picker.
//!
//! VectorCraft 0.25 reaches every file dialog through the host's [`Files`] service
//! (`craft::host::Files`), so the port supplies one instead of redirecting a removed
//! `Services::start_pick`: the desktop implementation (craft-dialogs) sits on `rfd`,
//! which has no Android backend, and the shipped `rfd` crate compiles no dialog
//! implementation for this target at all.
//!
//! Picks are queued, never blocking the frame: [`Files::pick`] registers a dialog with
//! [`crate::file_picker`] (drawn with egui, see its module docs) and returns the ticket at
//! once; the answer is collected from the dialog's channel when the app next asks for it
//! ([`Files::take_answer`], and [`Files::pending_pick`] for the service's own bookkeeping).
//! Reads and writes are ordinary file-system calls.
//!
//! What the picker can reach is what the app's process can read by path: its own folder with
//! no permission, and shared storage where "All files access" was granted (`file_picker`
//! probes each root and only offers the ones it can read). Android's own Storage Access
//! Framework is still future work — `android-activity` 0.6 exposes no
//! `startActivityForResult`.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError};

use craft::host::{FileError, PickAnswer, PickId, PickRequest, Picked, PendingPick, WriteIntent};

use crate::file_picker;

/// A pick the picker is showing, and where its answer goes.
struct Pending {
    request: PickRequest,
    /// The picker's answer: the chosen paths, empty for cancelled.
    answer: Receiver<Vec<PathBuf>>,
    /// Bytes to write at the chosen path (a `Files::save`), when the answer names one.
    bytes: Option<Vec<u8>>,
}

#[derive(Default)]
struct State {
    next: u64,
    /// Picks asked for and not answered yet, oldest first.
    pending: Vec<(PickId, Pending)>,
    /// Answers the app has not taken yet.
    answered: VecDeque<PickAnswer>,
    /// The folder each purpose was last answered in.
    folders: HashMap<String, PathBuf>,
}

/// The file service VectorCraft's host uses on Android.
pub struct AndroidFiles {
    state: Mutex<State>,
}

impl AndroidFiles {
    /// A service with no pick queued.
    pub fn new() -> Self {
        Self { state: Mutex::new(State::default()) }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Default for AndroidFiles {
    fn default() -> Self {
        Self::new()
    }
}

/// The picker kind and title for a request.
fn dialog_for(request: &PickRequest) -> (file_picker::Kind, String) {
    use craft::host::PickKind;
    let (kind, fallback) = match request.kind {
        PickKind::Open => (file_picker::Kind::Open, "Open"),
        PickKind::OpenMany => (file_picker::Kind::OpenMany, "Open"),
        PickKind::Folder => (file_picker::Kind::Folder, "Choose Folder"),
        PickKind::Save => (file_picker::Kind::Save, "Save As"),
    };
    (kind, request.title.clone().unwrap_or_else(|| fallback.to_string()))
}

/// Every extension the request's filters offer, or `None` when it names none (every file
/// listed). The picker lists the union, so a format the app reads is never hidden behind
/// another filter's list.
fn extensions_of(request: &PickRequest) -> Option<Vec<String>> {
    let mut all: Vec<String> = request.filters.iter().flat_map(|f| f.extensions.iter().cloned()).collect();
    all.sort();
    all.dedup();
    (!all.is_empty()).then_some(all)
}

/// The path `path` names with `extension` when it has none yet.
fn with_extension(mut path: PathBuf, extension: Option<&String>) -> PathBuf {
    if let Some(extension) = extension
        && path.extension().is_none()
    {
        path.set_extension(extension);
    }
    path
}

/// Write `bytes` at `path` through a temporary file in the same folder, then rename.
fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), FileError> {
    let tmp = path.with_extension(format!("{}.tmp", path.extension().and_then(|e| e.to_str()).unwrap_or("")));
    std::fs::write(&tmp, bytes).map_err(|e| error_with_path(e, path))?;
    std::fs::rename(&tmp, path).map_err(|e| error_with_path(e, path))
}

/// A filesystem error with the path it happened to, so the message names the file.
fn error_with_path(error: std::io::Error, path: &Path) -> FileError {
    match FileError::from(error) {
        FileError::NotFound(_) => FileError::NotFound(path.to_owned()),
        FileError::PermissionDenied(_) => FileError::PermissionDenied(path.to_owned()),
        other => other,
    }
}

impl AndroidFiles {
    /// Collect the answers that arrived since the last call.
    fn poll(state: &mut State) {
        let open = std::mem::take(&mut state.pending);
        let mut still = Vec::with_capacity(open.len());
        for (id, pending) in open {
            match pending.answer.try_recv() {
                Ok(paths) => Self::settle(state, id, pending, paths),
                Err(TryRecvError::Empty) => still.push((id, pending)),
                Err(TryRecvError::Disconnected) => Self::settle(state, id, pending, Vec::new()),
            }
        }
        state.pending = still;
    }

    /// Turn the picker's answer into the ticket's, applying the save extension and writing bytes.
    fn settle(state: &mut State, id: PickId, pending: Pending, paths: Vec<PathBuf>) {
        let extension = pending.request.suggested_extension.as_ref();
        let paths: Vec<PathBuf> = paths.into_iter().map(|p| with_extension(p, extension)).collect();
        if let Some(first) = paths.first()
            && let Some(folder) = first.parent()
        {
            state.folders.insert(pending.request.purpose.clone(), folder.to_path_buf());
        }
        let picked = match (pending.bytes, paths.first()) {
            // A save writes the bytes it carried, then answers with the file it made.
            (Some(bytes), Some(path)) => match write_atomically(path, &bytes) {
                Ok(()) => Picked::Saved { path: path.clone(), file_type: None },
                Err(e) => Picked::Failed(e.to_string()),
            },
            // A save with nowhere to write is the user backing out.
            (Some(_), None) => Picked::Cancelled,
            (None, Some(_)) => Picked::Paths(paths),
            (None, None) => Picked::Cancelled,
        };
        state.answered.push_back(PickAnswer { id, request: pending.request, picked });
    }

    /// Queue a pick and return its ticket.
    fn queue(&self, request: PickRequest, bytes: Option<Vec<u8>>) -> PickId {
        let (kind, title) = dialog_for(&request);
        let extensions = extensions_of(&request);
        let mut state = self.lock();
        state.next += 1;
        let id = PickId(state.next);
        let answer = file_picker::request(kind, &title, extensions, request.file_name.clone());
        state.pending.push((id, Pending { request, answer, bytes }));
        id
    }
}

impl craft::host::Files for AndroidFiles {
    fn pick(&self, request: PickRequest) -> PickId {
        self.queue(request, None)
    }

    fn take_answer(&self, id: PickId) -> Option<Picked> {
        let mut state = self.lock();
        Self::poll(&mut state);
        let at = state.answered.iter().position(|a| a.id == id)?;
        Some(state.answered.remove(at)?.picked)
    }

    fn forget(&self, id: PickId) {
        let mut state = self.lock();
        let before = state.pending.len();
        state.pending.retain(|(ticket, _)| *ticket != id);
        if state.pending.len() != before {
            // The service's own cancel: the picker's answer for this ticket is no longer wanted.
            file_picker::cancel();
        }
        state.answered.retain(|a| a.id != id);
    }

    fn pending_pick(&self) -> Option<PendingPick> {
        let mut state = self.lock();
        Self::poll(&mut state);
        state.pending.first().map(|(_, pending)| PendingPick { request: pending.request.clone(), sheet: false })
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        std::fs::read(path).map_err(|e| error_with_path(e, path))
    }

    fn write(&self, path: &Path, bytes: &[u8], _intent: WriteIntent) -> Result<bool, FileError> {
        write_atomically(path, bytes)?;
        // No page took the bytes: they were written here.
        Ok(false)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn last_folder(&self, purpose: &str) -> Option<PathBuf> {
        self.lock().folders.get(purpose).cloned()
    }

    fn save(&self, request: PickRequest, bytes: Vec<u8>) -> PickId {
        self.queue(request, Some(bytes))
    }

    fn can_pick(&self) -> bool {
        true
    }

    fn browser_saves(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft::host::Files as _;

    /// The filters the app asks with for `file.open` must offer every format it reads; `.ai`
    /// was the one reported missing on a tablet, so it is pinned here. The picker lists the
    /// union of these extensions, so a narrower request would hide a readable file.
    #[test]
    fn the_open_request_offers_ai() {
        let mut request = PickRequest::open("open");
        for (name, extensions) in vectorcraft_engine::cmd::fileio::open_filters() {
            request = request.filter(name, extensions);
        }
        let extensions = extensions_of(&request).expect("the Open request filters offer extensions");
        assert!(extensions.iter().any(|e| e == "ai"), "\"ai\" is not among the Open request's extensions: {extensions:?}");
    }

    /// A save's answer carries the path it wrote and no panel type: the picker has no type list
    /// to report an index into, and the app records the file only when it is `Saved`.
    #[test]
    fn a_save_writes_and_answers_saved() {
        let dir = std::env::temp_dir().join("vectorcraft-android-files-save");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("art.svg");

        let files = AndroidFiles::new();
        let id = files.save(PickRequest::save("export").file_name("art.svg"), b"<svg/>".to_vec());
        // Stand in for the user: take the pending pick and settle it on the chosen path.
        let mut state = files.lock();
        let at = state.pending.iter().position(|(ticket, _)| *ticket == id).expect("the save is pending");
        let (_, pending) = state.pending.remove(at);
        AndroidFiles::settle(&mut state, id, pending, vec![path.clone()]);
        drop(state);

        assert_eq!(files.take_answer(id), Some(Picked::Saved { path: path.clone(), file_type: None }));
        assert_eq!(std::fs::read(&path).unwrap(), b"<svg/>");
        // The dialog this test queued is still in the thread-local picker; close it so a later
        // test on this thread does not find it.
        file_picker::cancel();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
