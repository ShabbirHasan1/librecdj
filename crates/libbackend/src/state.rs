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

#[derive(Debug, Clone)]
pub struct DeletePlaylistItemPopup {
    pub selected: usize,
    pub filename: String,
}
