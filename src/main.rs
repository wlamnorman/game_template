pub(crate) mod app;
pub(crate) mod consts;
pub(crate) mod core {
    pub(crate) mod phases;
    pub(crate) mod player;
}
pub(crate) mod event;
pub(crate) mod ui;

use crate::app::App;
fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::setup().run(terminal);
    ratatui::restore();
    result
}
