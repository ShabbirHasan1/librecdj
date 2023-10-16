use tracing::debug;

use crate::library::{Library, LibraryAction, LibraryEvent, LibraryState};

pub struct MultiLibrary {
    library_views: [Library; 4],
    selected_library_index: usize,
}

impl MultiLibrary {
    pub fn new() -> Self {
        Self {
            library_views: [
                Library::new(),
                Library::new(),
                Library::new(),
                Library::new(),
            ],
            selected_library_index: 0,
        }
    }

    pub fn dispatch(
        &mut self,
        action: LibraryAction,
    ) -> Result<(), crossbeam::channel::SendError<LibraryAction>> {
        self.selected_library_mut().dispatch(action)
    }

    pub fn update(&self, state_to_update: &mut LibraryState) {
        debug!(
            "Updating library state from {}",
            self.selected_library_index
        );
        self.selected_library().update(state_to_update)
    }
    pub fn event(&self) -> Option<LibraryEvent> {
        self.selected_library().event()
    }

    pub fn selected_library(&self) -> &Library {
        &self.library_views[self.selected_library_index]
    }

    pub fn selected_library_mut(&mut self) -> &mut Library {
        &mut self.library_views[self.selected_library_index]
    }

    pub fn set_selected_library(&mut self, library_index: usize) -> Result<(), ()> {
        if library_index > self.library_views.len() {
            return Err(());
        }
        self.selected_library_index = library_index;
        debug!("Switching library index to {library_index}");
        Ok(())
    }
    pub fn selected_library_index(&self) -> usize {
        self.selected_library_index
    }
}
