use crate::state::Playlist;

#[derive(Debug)]
pub struct AddToPlaylistState {
    pub selected: usize,

    pub items: Vec<Playlist>,
}
