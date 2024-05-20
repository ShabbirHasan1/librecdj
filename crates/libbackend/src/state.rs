pub type SectionItem = (String, usize);

#[derive(Debug)]
pub struct MoveToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}

#[derive(Debug)]
pub struct JumpToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}
#[derive(Debug, PartialEq, Clone)]
pub struct MainMenuState {}

impl MainMenuState {
    // pub fn on_key(&mut self, key: KeyEvent) -> bool {
    //     if key.code == KeyCode::F(1) && key.kind == KeyEventKind::Press {
    //         return false;
    //     }
    //     true
    // }
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone)]
pub struct DeletePlaylistItemState {
    pub selected: usize,
    pub filename: String,
}
