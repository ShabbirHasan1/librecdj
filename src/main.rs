use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use crossterm::cursor;
use crossterm::terminal;
use tui_logger;


#[macro_use]
extern crate log;

use std::{
    error::Error,
    io,
    time::Duration,
};
use tui::{
    backend::CrosstermBackend,
    Terminal,
};

mod app;
pub use app::*;
mod audio_clip;
pub use audio_clip::*;
mod audio_deck;
pub use audio_deck::*;
mod audio_engine;
pub use audio_engine::*;
mod jack_backend;
pub use jack_backend::*;

const APP_NAME: &str = "LibreCDJ";
fn app_name() -> &'static str {
    &APP_NAME
}

// hack around https://github.com/Windfisch/rust-assert-no-alloc/issues/7
#[cfg(not(all(windows, target_env = "gnu")))]
#[global_allocator]
static A: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

const GC_PERIOD: Duration = Duration::from_secs(1);

fn register_panic_hook() {
    std::panic::set_hook(Box::new(move |panic_info| {
        let mut stdout = io::stdout();

        execute!(stdout, cursor::MoveTo(0, 0)).unwrap();
        execute!(stdout, terminal::Clear(terminal::ClearType::All)).unwrap();

        execute!(stdout, terminal::LeaveAlternateScreen).unwrap();
        execute!(stdout, cursor::Show).unwrap();

        terminal::disable_raw_mode().unwrap();
		better_panic::Settings::auto().create_panic_handler()(panic_info);
    }));
}

fn main() -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    register_panic_hook();

    tui_logger::init_logger(log::LevelFilter::Trace).unwrap();
    tui_logger::set_default_level(log::LevelFilter::Trace);
    tui_logger::set_log_file("./log").unwrap();

    let (to_gui_tx, from_audio_rx) = rtrb::RingBuffer::<AudioEngineToGUIMessage>::new(2048);
    let (to_audio_tx, from_gui_rx) = rtrb::RingBuffer::<GuiToAudioMessage>::new(2048);
    let audio_engine = AudioEngine::new(to_gui_tx, from_gui_rx);
    let _jack_backend = JackBackend::new(audio_engine);

    // create app and run it
    let tick_rate = Duration::from_secs_f64(1.0 / 30.0);
    let mut garbage_collector = basedrop::Collector::new();
    let app = App::new(to_audio_tx, from_audio_rx, garbage_collector.handle());

    std::thread::spawn(move || loop {
        garbage_collector.collect();
        std::thread::sleep(GC_PERIOD);
    });

    let res = run_app_loop(&mut terminal, app, tick_rate);

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

