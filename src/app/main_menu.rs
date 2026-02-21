pub(crate) struct MainMenuState {
    pub(crate) selected: MainMenuSelection,
    pub(crate) notice: Option<String>,
}

impl MainMenuState {
    pub(crate) fn new() -> Self {
        Self {
            selected: MainMenuSelection::StartNewRun,
            notice: None,
        }
    }

    pub(crate) fn next_selection(&mut self) {
        self.selected = self.selected.next();
    }

    pub(crate) fn prev_selection(&mut self) {
        self.selected = self.selected.prev();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MainMenuSelection {
    StartNewRun,
    Leaderboards,
    LoadRun,
}

impl MainMenuSelection {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::StartNewRun => "Start New Run",
            Self::Leaderboards => "Leaderboards (Not Implemented)",
            Self::LoadRun => "Load Run (Not Implemented)",
        }
    }

    pub(crate) fn all() -> [MainMenuSelection; 3] {
        [Self::StartNewRun, Self::Leaderboards, Self::LoadRun]
    }

    fn next(self) -> Self {
        match self {
            Self::StartNewRun => Self::Leaderboards,
            Self::Leaderboards => Self::LoadRun,
            Self::LoadRun => Self::StartNewRun,
        }
    }

    fn prev(self) -> Self {
        match self {
            Self::StartNewRun => Self::LoadRun,
            Self::Leaderboards => Self::StartNewRun,
            Self::LoadRun => Self::Leaderboards,
        }
    }
}
