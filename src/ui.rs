use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    widgets::{Block, BorderType, Paragraph, Widget, Wrap},
};

use crate::{
    app::{App, AppState, MainMenuSelection, MainMenuState},
    consts::GAME_TITLE,
};

impl Widget for &App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [top_bar, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(area);

        render_top_bar(self.version, top_bar, buf);
        match &self.mode {
            AppState::MainMenu(menu) => render_main_menu(menu, body, buf),
            AppState::InRun(_) => {}
        }
    }
}

fn render_top_bar(version: &'static str, area: Rect, buf: &mut Buffer) {
    Paragraph::new(GAME_TITLE)
        .alignment(Alignment::Center)
        .render(area, buf);

    let version_area = Rect {
        x: area.x,
        y: area.y,
        width: area.width,
        height: 1,
    };
    Paragraph::new(format!("v{}", version)).render(version_area, buf);
}

fn panel_block(title: &'static str) -> Block<'static> {
    Block::bordered()
        .title(title)
        .title_alignment(Alignment::Center)
        .border_type(BorderType::Rounded)
}

fn render_main_menu(menu: &MainMenuState, area: Rect, buf: &mut Buffer) {
    let mut lines = vec![String::new(), String::new()];

    let all = MainMenuSelection::all();
    let items = all
        .iter()
        .map(|item| item.label().to_string())
        .collect::<Vec<_>>();
    lines.extend(format_selectable_list(
        &items,
        all.iter()
            .position(|item| *item == menu.selected)
            .unwrap_or(0),
    ));

    if let Some(notice) = &menu.notice {
        lines.push(String::new());
        lines.push(notice.clone());
    }

    Paragraph::new(lines.join("\n"))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true })
        .block(panel_block("Main Menu"))
        .render(area, buf);
}

fn format_selectable_list(items: &[String], selected_index: usize) -> Vec<String> {
    items
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let marker = if idx == selected_index { ">" } else { " " };
            format!("{} {}", marker, item)
        })
        .collect()
}
