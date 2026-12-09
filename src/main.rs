mod app;
mod ui;

fn main() -> color_eyre::Result<()> {
    ratatui::run(|terminal| app::App::new()?.run(terminal))
}
