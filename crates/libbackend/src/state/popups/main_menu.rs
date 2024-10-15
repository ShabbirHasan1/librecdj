#[derive(Debug, PartialEq, Clone)]
pub struct MainMenuState {}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {}
    }
}

impl MainMenuState {
    // pub fn on_key(&mut self, key: KeyEvent) -> bool {
    //     if key.code == KeyCode::F(1) && key.kind == KeyEventKind::Press {
    //         return false;
    //     }
    //     true
    // }
}
