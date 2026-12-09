use crossterm::event::KeyCode;
use ratatui::{
    Frame,
    crossterm::event::{Event, KeyEvent},
    layout::{Constraint, Flex, Layout, Rect},
    widgets::{Block, Clear, FrameExt},
};
use ratatui_explorer::{FileExplorer, FileExplorerBuilder, Theme};

pub struct FilePicker {
    explorer: FileExplorer,
}

impl FilePicker {
    pub fn new() -> std::io::Result<Self> {
        let theme = Theme::default().with_block(Block::bordered().title(" Explorer "));

        let explorer = FileExplorerBuilder::default().theme(theme).build()?;

        Ok(Self { explorer })
    }

    fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
        let [vertical] = Layout::vertical([Constraint::Length(height)])
            .flex(Flex::Center)
            .areas(area);

        let [horizontal] = Layout::horizontal([Constraint::Length(width)])
            .flex(Flex::Center)
            .areas(vertical);

        horizontal
    }

    pub fn render(&self, frame: &mut Frame) {
        let popup_area = Self::centered_rect(60, 20, frame.area());

        frame.render_widget(Clear, popup_area);
        frame.render_widget_ref(self.explorer.widget(), popup_area);
    }

    pub fn handle_exp_key(
        &mut self,
        key: KeyEvent,
    ) -> color_eyre::Result<Option<std::path::PathBuf>> {
        let event = Event::Key(key);

        if key.code == KeyCode::Enter && self.explorer.current().is_file() {
            let path = self.explorer.current().path.clone();
            Ok(Some(path))
        } else {
            self.explorer.handle(&event)?;
            Ok(None)
        }
    }
}
