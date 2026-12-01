use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Clone, serde::Serialize)]
pub struct FileChangedPayload {
    pub path: String,
}

static WATCHER_STATE: once_cell::sync::Lazy<Mutex<Option<WatcherState>>> =
    once_cell::sync::Lazy::new(|| Mutex::new(None));

struct WatcherState {
    watcher: RecommendedWatcher,
    debounce: HashMap<PathBuf, Instant>,
    watched_paths: Vec<PathBuf>,
}

pub fn watch_file(path: PathBuf, app: AppHandle) {
    let mut guard = match WATCHER_STATE.lock() {
        Ok(g) => g,
        Err(_) => return,
    };

    // If we already have a watcher, just add the new path
    if let Some(ref mut state) = *guard {
        if state.watched_paths.contains(&path) {
            return; // Already watching
        }
        let _ = state.watcher.watch(&path, RecursiveMode::NonRecursive);
        state.watched_paths.push(path);
        return;
    }

    // Create a new watcher
    let app_clone = app.clone();
    let watcher = notify::recommended_watcher(move |res: Result<Event, _>| {
        let event = match res {
            Ok(e) => e,
            Err(_) => return,
        };

        match event.kind {
            EventKind::Modify(_) | EventKind::Create(_) => {}
            _ => return,
        }

        for changed_path in event.paths {
            let now = Instant::now();
            let mut guard = match WATCHER_STATE.lock() {
                Ok(g) => g,
                Err(_) => return,
            };
            if let Some(ref mut state) = *guard {
                if !state.watched_paths.contains(&changed_path) {
                    continue;
                }
                let last = state.debounce.get(&changed_path).copied();
                if let Some(t) = last {
                    if now.duration_since(t) < Duration::from_millis(500) {
                        continue;
                    }
                }
                state.debounce.insert(changed_path.clone(), now);
            } else {
                continue;
            }

            let _ = app_clone.emit(
                "file-changed",
                FileChangedPayload {
                    path: changed_path.to_string_lossy().into_owned(),
                },
            );
        }
    });

    if let Ok(mut watcher) = watcher {
        let _ = watcher.watch(&path, RecursiveMode::NonRecursive);
        let state = WatcherState {
            watcher,
            debounce: HashMap::new(),
            watched_paths: vec![path],
        };
        *guard = Some(state);
    }
}

pub fn unwatch_all() {
    if let Ok(mut guard) = WATCHER_STATE.lock() {
        *guard = None;
    }
}
