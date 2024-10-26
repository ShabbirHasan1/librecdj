use libmetadata::{read_metadata, Metadata};
use serde::{Deserialize, Serialize};
use std::{
    env,
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, LineWriter, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU16, Ordering},
        Arc,
    },
};

use path_clean::PathClean;

use crossbeam::channel::{self, Receiver, Sender};

#[derive(Debug, Clone)]
pub enum LibraryItem {
    Dir(String),
    File {
        name: String,
        path: String,
        metadata: Option<Metadata>,
    },
    Section {
        name: String,
    },
}

impl LibraryItem {
    pub fn is_dir(&self) -> bool {
        if let LibraryItem::Dir(_) = self {
            return true;
        }
        false
    }

    #[allow(unused)]
    pub fn is_file(&self) -> bool {
        if let LibraryItem::File { .. } = self {
            return true;
        }
        false
    }
    #[allow(unused)]
    pub fn is_section(&self) -> bool {
        if let LibraryItem::Section { .. } = self {
            return true;
        }
        false
    }

    pub fn name(&self) -> &str {
        match &self {
            LibraryItem::Dir(name) => name,
            LibraryItem::File { name, .. } => name,
            LibraryItem::Section { name } => name,
        }
    }
}

pub type M3USections = Vec<usize>;

#[derive(Default, Debug)]
pub struct LibraryState {
    pub path: String,
    pub selected: usize,
    pub items: Vec<LibraryItem>,
    pub sections: M3USections,
}

impl LibraryState {
    pub fn selected(&self) -> Option<(usize, &LibraryItem)> {
        let selected = self.selected;
        self.items.get(selected).map(|i| (selected, i))
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub enum Position {
    Relative(i32),
    StartOfSection(usize),
    EndOfSection(usize),
    Start,
    End,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub enum LibraryCommand {
    Select {
        load: Option<(usize, bool)>,
    },
    Back,
    Refresh,
    Move {
        position: Position,
        load: Option<(usize, bool)>,
    },
    MoveItem(Position),
    RemoveItem,
}

pub enum LibraryEvent {
    Load {
        deck_index: usize,
        path: String,
        metadata: Option<Metadata>,
        name: String,
        play: bool,
    },
}

#[derive(Clone)]
pub struct Library {
    state_rx: Receiver<LibraryState>,
    action_tx: Sender<LibraryCommand>,
    recv_event: Receiver<LibraryEvent>,
    pub(crate) ui_height: Option<Arc<AtomicU16>>,
}

impl Library {
    pub fn new() -> Self {
        let (action_tx, action_rx) = channel::bounded(2);
        let (state_tx, state_rx) = channel::bounded(2);
        let (send_event, recv_event) = channel::bounded(64);
        Self::start_backend(
            env::var("LIBRARY").unwrap_or("/home/k/Musik/Techno/".to_string()),
            state_tx,
            action_rx,
            send_event,
        );

        action_tx
            .send(LibraryCommand::Refresh)
            .expect("Failed sending refresh");

        Self {
            action_tx,
            state_rx,
            recv_event,
            ui_height: None,
        }
    }
    
    fn start_backend(
        path: String,
        state_tx: Sender<LibraryState>,
        action_rx: Receiver<LibraryCommand>,
        send_event: Sender<LibraryEvent>,
    ) {
        std::thread::spawn(move || {
            let mut path = PathBuf::from(path);
            let mut items: Vec<LibraryItem> = vec![];
            let mut selected = 0;
            let mut is_playlist = false;
            let mut sections: M3USections = vec![];
            loop {
                if let Ok(action) = action_rx.recv() {
                    match action {
                        LibraryCommand::Select { load } => {
                            let item = match items.get(selected) {
                                Some(item) => item,
                                None => continue,
                            };
                            match item {
                                LibraryItem::Dir(name) => {
                                    path = path.join(name);
                                    items = refresh_folder(&path);
                                    selected = 0;
                                    is_playlist = false;
                                }
                                LibraryItem::File { name, .. } => {
                                    if name.ends_with(".m3u") || name.ends_with(".m3u8") {
                                        let m3u_path = path.join(name);
                                        if let Ok((m3u_items, m3u_sections)) =
                                            refresh_m3u(&m3u_path)
                                        {
                                            path = m3u_path;
                                            items = m3u_items;
                                            sections = m3u_sections;
                                            selected = 0;
                                            is_playlist = true;
                                        }
                                    } else if load.is_some() {
                                        Library::load_audio_file(
                                            &items[selected],
                                            load,
                                            &send_event,
                                        );
                                    }
                                }
                                _ => {}
                            };
                        }
                        LibraryCommand::Back => {
                            if let Some(parent) = path.parent() {
                                let parent_name =
                                    path.file_name().unwrap().to_string_lossy().to_string();
                                path = parent.to_path_buf();
                                items = refresh_folder(&path);
                                selected = items
                                    .iter()
                                    .position(|p| {
                                        if is_playlist {
                                            if let LibraryItem::File { name, .. } = p {
                                                return name == &parent_name;
                                            }
                                        } else if let LibraryItem::Dir(p) = p {
                                            return *p == parent_name;
                                        }
                                        false
                                    })
                                    .unwrap_or(0);
                                sections.clear();
                                is_playlist = false;
                            };
                        }
                        LibraryCommand::Move { position, load } => {
                            if items.is_empty() {
                                continue;
                            }
                            selected = match position {
                                Position::Relative(relative) => (selected as i32 + relative)
                                    .clamp(0, (items.len() as i32 - 1).max(0))
                                    as usize,
                                Position::Start => 0,
                                Position::End => items.len() - 1,
                                Position::EndOfSection(_) => continue,
                                Position::StartOfSection(section_id) => {
                                    match sections.get(section_id) {
                                        Some(section_pos) => *section_pos,
                                        None => {
                                            error!("Tried moving section with section_id={section_id} but id does not exist");
                                            0
                                        }
                                    }
                                }
                            };

                            Library::load_audio_file(&items[selected], load, &send_event);
                        }
                        LibraryCommand::MoveItem(position) => {
                            if !is_playlist {
                                continue;
                            }
                            let items_len = items.len() as i32;
                            let item = items.remove(selected);
                            let insert_pos = match position {
                                Position::Relative(relative) => {
                                    let insert_pos = (selected as i32 + relative)
                                        .clamp(0, items_len - 1)
                                        as usize;
                                    selected = insert_pos;
                                    insert_pos
                                }
                                Position::Start => 0,
                                Position::End => (items_len - 1) as usize,
                                Position::EndOfSection(section_id) => {
                                    match sections.get(section_id) {
                                        Some(_section_pos) => {
                                            if section_id == sections.len() - 1 {
                                                (items_len - 1) as usize
                                            } else {
                                                (sections[section_id + 1]) as usize
                                            }
                                        }
                                        None => {
                                            error!("Tried moving library item to section with section_id={section_id} but id does not exist");
                                            0
                                        }
                                    }
                                }
                                Position::StartOfSection(_) => continue,
                            };
                            items.insert(insert_pos, item);
                            sections = refresh_sections(&items);
                            write_m3u(&path, &items).expect("Failed writing m3u");
                        }
                        LibraryCommand::RemoveItem => {
                            if !is_playlist {
                                continue;
                            }
                            items.remove(selected);
                            debug!("{:?}", items);
                            sections = refresh_sections(&items);
                            write_m3u(&path, &items).expect("Failed writing m3u");
                        }
                        LibraryCommand::Refresh => {
                            (items, sections) = if is_playlist {
                                refresh_m3u(&path).unwrap()
                            } else {
                                (refresh_folder(&path), vec![])
                            }
                        }
                    }
                    let current_state = LibraryState {
                        path: path.to_string_lossy().into_owned(),
                        selected,
                        sections: sections.clone(),
                        items: items.clone(),
                    };
                    state_tx
                        .send(current_state)
                        .expect("Error sending library state");
                }
            }
        });
    }

    fn load_audio_file(
        selected_item: &LibraryItem,
        load: Option<(usize, bool)>,
        send_event: &Sender<LibraryEvent>,
    ) {
        if let Some((deck_index, play)) = load {
            if let LibraryItem::File {
                name,
                path,
                metadata,
            } = selected_item
            {
                if name.ends_with(".mp3")
                    || name.ends_with(".aiff")
                    || name.ends_with(".aif")
                    || name.ends_with(".flac")
                    || name.ends_with(".wav")
                {
                    send_event
                        .send(LibraryEvent::Load {
                            deck_index,
                            path: path.clone(),
                            name: name.clone(),
                            metadata: metadata.clone(),
                            play,
                        })
                        .expect("Failed sending event");
                }
            }
        }
    }

    pub fn dispatch(
        &mut self,
        action: LibraryCommand,
    ) -> Result<(), crossbeam::channel::TrySendError<LibraryCommand>> {
        self.action_tx.try_send(action)
    }

    pub fn update(&self, state_to_update: &mut LibraryState) {
        if let Ok(state) = self.state_rx.try_recv() {
            *state_to_update = state;
        }
    }

    pub fn event(&self) -> Option<LibraryEvent> {
        self.recv_event.try_recv().ok()
    }

    // Share the library height of the ui with the backend.
    // This is needed for some calculations.
    // The AtomicU16 should contain the information how many library
    // items can be displayed. This Atomic should get updated when
    // the ui resizes.
    pub fn set_ui_height_arc(&mut self, height: Option<Arc<AtomicU16>>) {
        self.ui_height = height;
    }

    pub fn ui_height(&self) -> Option<u16> {
        self.ui_height.as_ref().map(|a| a.load(Ordering::Relaxed))
    }
}

fn refresh_folder(path: &Path) -> Vec<LibraryItem> {
    if let Ok(dir_items) = path.read_dir() {
        let mut items: Vec<LibraryItem> = dir_items
            .filter_map(|f| {
                if let Ok(f) = f {
                    let name = f.file_name().to_string_lossy().into_owned();
                    let file_type = f.file_type().expect("Failed getting file type");
                    if name.starts_with('.') && !env::var("SHOW_HIDDEN_FILES").is_ok() {
                        return None;
                    }
                    return Some(if file_type.is_dir() {
                        LibraryItem::Dir(name)
                    } else {
                        let path = path.join(&name).to_string_lossy().to_string();
                        let metadata = read_metadata(&path).ok();
                        LibraryItem::File {
                            name,
                            metadata,
                            path,
                        }
                    });
                }

                None
            })
            .collect();
        let items_len = items.len();
        items.sort_by(|a, b| {
            fn weighting(item: &LibraryItem, items_len: usize) -> usize {
                match item {
                    LibraryItem::Dir(name) => name.chars().next().unwrap() as usize,
                    LibraryItem::File { metadata, .. } => {
                        if let Some(metadata) = &metadata {
                            'z' as usize + items_len + metadata.bpm as usize
                        } else {
                            'z' as usize + items_len
                        }
                    }
                    LibraryItem::Section { .. } => unreachable!(),
                }
            }
            if a.is_dir() || b.is_dir() {
                a.name().partial_cmp(b.name()).unwrap()
            } else {
                weighting(a, items_len)
                    .partial_cmp(&weighting(b, items_len))
                    .unwrap()
            }
        });
        return items;
    };
    vec![]
}

fn refresh_m3u(path: &Path) -> Result<(Vec<LibraryItem>, M3USections), ()> {
    if !path.is_file() {
        error!("path is not file: {:?}", path);
        return Err(());
    }

    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) => {
            error!("failed opening file: {}", err);
            return Err(());
        }
    };
    let reader = BufReader::new(file);
    let mut items = vec![];
    for file_path_str in reader.lines() {
        let file_path_str = file_path_str.unwrap();

        if file_path_str.starts_with("#EXTSECT:") {
            let section_name = file_path_str
                .split(':')
                .skip(1)
                .take(1)
                .collect::<Vec<&str>>();

            if let Some(name) = section_name.first() {
                items.push(LibraryItem::Section {
                    name: name.to_string(),
                });
            }
            continue;
        } else if file_path_str.starts_with('#') {
            continue;
        }
        let file_path = Path::new(&file_path_str);
        debug!("path={path:?}");
        debug!("file_path={file_path:?}");
        let file_path = match file_path.is_absolute() {
            true => file_path.to_path_buf(),
            false => {
                let canoncial_path = path.join("..").join(file_path);
                canoncial_path.to_path_buf().clean()
            }
        };
        debug!("file_path={file_path:?}");
        let file_path_str = file_path.display().to_string();
        if !file_path.is_file() {
            continue;
        }
        let metadata = read_metadata(&file_path_str).ok();
        items.push(LibraryItem::File {
            name: file_path.file_name().unwrap().to_string_lossy().to_string(),
            path: file_path_str,
            metadata,
        });
    }
    let sections = refresh_sections(&items);
    Ok((items, sections))
}

fn refresh_sections(items: &Vec<LibraryItem>) -> M3USections {
    let mut sections = vec![];

    for (pos, item) in items.iter().enumerate() {
        if let LibraryItem::Section { name: _ } = item {
            sections.push(pos);
        }
    }
    sections
}

fn write_m3u(m3u_path: &Path, items: &Vec<LibraryItem>) -> Result<(), ()> {
    if !m3u_path.is_file() {
        error!("path is not file: {:?}", m3u_path);
        return Err(());
    }

    let file = match OpenOptions::new().write(true).truncate(true).open(m3u_path) {
        Ok(file) => file,
        Err(err) => {
            error!("failed opening file: {}", err);
            return Err(());
        }
    };
    let mut file = LineWriter::new(file);

    for item in items {
        let line = match item {
            LibraryItem::Dir(_) => unreachable!(),
            LibraryItem::File { path, .. } => path.to_string(),
            LibraryItem::Section { name } => format!("#EXTSECT:{}", name),
        };
        if let Err(err) = file.write_all(format!("{}\n", line).as_bytes()) {
            error!("failed writing: {} {:?}", err, m3u_path);
        }
    }
    Ok(())
}

pub fn add_to_m3u(m3u_path: &Path, file_path: &Path) -> Result<(), ()> {
    if !m3u_path.is_file() {
        error!("path is not file: {:?}", m3u_path);
        return Err(());
    }

    let mut file = match OpenOptions::new().append(true).open(m3u_path) {
        Ok(file) => file,
        Err(err) => {
            error!("failed opening file: {}", err);
            return Err(());
        }
    };
    file.write(format!("{}\n", file_path.to_string_lossy()).as_bytes())
        .map_err(|_| ())?;
    Ok(())
}
