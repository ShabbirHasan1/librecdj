use std::path::{Path, PathBuf};
use tracing::debug;

use crossbeam::channel::{self, Receiver, Sender};

use crate::{read_metadata, Metadata};

#[derive(Debug, Clone)]
pub enum LibraryItem {
    Dir(String),
    File {
        name: String,
        metadata: Option<Metadata>,
    },
}

#[derive(Default, Debug)]
pub struct LibraryState {
    pub path: String,
    pub selected: usize,
    pub items: Vec<LibraryItem>,
}

pub enum LibraryAction {
    Select,
    Back,
    Up,
    Down,
    Refresh,
}

pub struct Library {
    state_rx: Receiver<LibraryState>,
    action_tx: Sender<LibraryAction>,
}

impl Library {
    pub fn new() -> Self {
        let (action_tx, action_rx) = channel::bounded(2);
        let (state_tx, state_rx) = channel::bounded(2);
        Self::start_backend(
            "/home/kerle/Musik/Techno/2023/März".to_string(),
            state_tx,
            action_rx,
        );

        action_tx
            .send(LibraryAction::Refresh)
            .expect("Failed sending refresh");

        Self {
            action_tx,
            state_rx,
        }
    }
    fn start_backend(
        path: String,
        state_tx: Sender<LibraryState>,
        action_rx: Receiver<LibraryAction>,
    ) {
        std::thread::spawn(move || {
            let mut path = PathBuf::from(path);
            let mut items: Vec<LibraryItem> = vec![];
            let mut selected = 0;
            loop {
                if let Ok(action) = action_rx.recv() {
                    match action {
                        LibraryAction::Select => {
                            if let LibraryItem::Dir(name) = &items[selected] {
                                path = path.join(name);
                                items = refresh(&path);
                                selected = 0;
                            };
                        }
                        LibraryAction::Back => {
                            if let Some(parent) = path.parent() {
                                let parent_name =
                                    path.file_name().unwrap().to_string_lossy().to_string();
                                path = parent.to_path_buf();
                                items = refresh(&path);
                                selected = items
                                    .iter()
                                    .position(|p| {
                                        if let LibraryItem::Dir(p) = p {
                                            *p == parent_name
                                        } else {
                                            false
                                        }
                                    })
                                    .unwrap_or(0);
                            };
                        }
                        LibraryAction::Up => {
                            selected = if selected > 0 { selected - 1 } else { 0 };
                            debug!("selected {}", selected);
                        }
                        LibraryAction::Down => selected = (selected + 1).min(items.len() - 1),
                        LibraryAction::Refresh => items = refresh(&path),
                    }
                    let current_state = LibraryState {
                        path: path.to_string_lossy().into_owned(),
                        selected,
                        items: items.clone(),
                    };
                    debug!("LibraryState: {:?}", current_state);
                    state_tx
                        .send(current_state)
                        .expect("Error sending library state");
                }
            }
        });
    }

    pub fn dispatch(
        &mut self,
        action: LibraryAction,
    ) -> Result<(), crossbeam::channel::SendError<LibraryAction>> {
        self.action_tx.send(action)
    }

    pub fn update(&self, state_to_update: &mut LibraryState) {
        if let Ok(state) = self.state_rx.try_recv() {
            *state_to_update = state;
        }
    }
}
fn refresh(path: &Path) -> Vec<LibraryItem> {
    if let Ok(dir_items) = path.read_dir() {
        return dir_items
            .filter_map(|f| {
                if let Ok(f) = f {
                    let name = f.file_name().to_string_lossy().into_owned();
                    let file_type = f.file_type().expect("Failed getting file type");
                    return Some(if file_type.is_dir() {
                        LibraryItem::Dir(name)
                    } else {
                        let metadata = read_metadata(path.join(&name).to_str().unwrap());
                        LibraryItem::File { name, metadata }
                    });
                }

                None
            })
            .collect();
    };
    vec![]
}
