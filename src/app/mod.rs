pub(crate) mod input;
pub(crate) mod main_menu;
use crate::core::phases::RunState;
use crate::event::{AppEvent, Event, EventHandler};
pub(crate) use main_menu::{MainMenuSelection, MainMenuState};
use rand::Rng;
use ratatui::DefaultTerminal;

// RunState is kept inline for now; revisit boxing if app state becomes large
#[allow(clippy::large_enum_variant)]
pub(crate) enum AppState {
    MainMenu(MainMenuState),
    InRun(RunState),
}

pub(crate) struct App {
    pub(crate) version: &'static str,
    pub(crate) running: bool,
    pub(crate) events: EventHandler,
    pub(crate) mode: AppState,
}

impl App {
    pub(crate) fn setup() -> Self {
        Self {
            running: true,
            version: env!("CARGO_PKG_VERSION"),
            events: EventHandler::new(),
            mode: AppState::MainMenu(MainMenuState::new()),
        }
    }

    pub(crate) fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub(crate) fn handle_events(&mut self) -> color_eyre::Result<()> {
        match self.events.next()? {
            Event::Tick => self.tick(),
            Event::Crossterm(event) => match event {
                crossterm::event::Event::Key(key_event)
                    if key_event.kind == crossterm::event::KeyEventKind::Press =>
                {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            },
            Event::App(app_event) => match app_event {
                AppEvent::Quit => self.quit(),
            },
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub(crate) fn tick(&mut self) {
        // No-op for now. Keep ticks available for future animations/timers.
    }

    pub(crate) fn quit(&mut self) {
        self.running = false;
    }

    fn activate_main_menu_selection(&mut self) {
        let selected = match &self.mode {
            AppState::MainMenu(menu) => menu.selected,
            AppState::InRun(_) => {
                unreachable!("app should never be InRun when activating main menu selection")
            }
        };

        match selected {
            MainMenuSelection::StartNewRun => {
                let seed = rand::rng().random();
                self.mode = AppState::InRun(RunState::new(Some(seed)))
            }
            MainMenuSelection::Leaderboards => {
                if let AppState::MainMenu(menu) = &mut self.mode {
                    menu.notice = Some("Leaderboards are not implemented yet.".to_string());
                }
            }
            MainMenuSelection::LoadRun => {
                if let AppState::MainMenu(menu) = &mut self.mode {
                    menu.notice = Some("Load Run is not implemented yet.".to_string());
                }
            }
        }
    }
}
