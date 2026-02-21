use crossterm::event::{KeyCode, KeyEvent};

use crate::app::{App, AppState};
use crate::core::phases::PhaseState::{Combat, Shop};
use crate::event::AppEvent;

impl App {
    pub(crate) fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        // Global key events: these lead to actions independent of AppState
        if key_event.code == KeyCode::Esc {
            // TODO: Later on this should open a "escape menu" where
            // the player can choose between continue, save, load, and quit
            // where quit leads to a yes/no with no as default
            // to avoid mistakenly quitting
            self.events.send(AppEvent::Quit);
            return Ok(());
        }

        match &self.mode {
            AppState::MainMenu(_) => self.handle_main_menu_key(key_event.code),
            AppState::InRun(run_state) => match run_state.phase {
                Shop(_) => self.handle_shop_key_event(key_event.code),
                Combat(_) => self.handle_combat_key_event(key_event.code),
            },
        }

        Ok(())
    }

    fn handle_main_menu_key(&mut self, key_code: KeyCode) {
        match key_code {
            KeyCode::Up => {
                if let AppState::MainMenu(menu) = &mut self.mode {
                    menu.prev_selection();
                    menu.notice = None;
                }
            }
            KeyCode::Down => {
                if let AppState::MainMenu(menu) = &mut self.mode {
                    menu.next_selection();
                    menu.notice = None;
                }
            }
            KeyCode::Enter => self.activate_main_menu_selection(),
            _ => {}
        }
    }

    fn handle_shop_key_event(&mut self, key_code: KeyCode) {
        match key_code {
            _ => {}
        }
    }

    fn handle_combat_key_event(&mut self, key_code: KeyCode) {
        match key_code {
            _ => {}
        }
    }
}
