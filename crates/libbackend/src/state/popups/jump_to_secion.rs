use super::SectionItem;

#[derive(Debug)]
pub struct JumpToSectionState {
    pub selected: usize,

    pub items: Vec<SectionItem>,
}
