use edtui::{
    EditorEventHandler, EditorState, EditorStatusLine, EditorTheme, EditorView, LineNumbers, Lines,
    SyntaxHighlighter,
};
use ratatui::style::Color;
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Block, Widget},
};

pub struct Editor {
    state: EditorState,
    event_handler: EditorEventHandler,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            state: EditorState::default(),
            event_handler: EditorEventHandler::default(),
        }
    }

    pub fn set_content(&mut self, content: String) {
        self.state.lines = Lines::from(content);
    }

    pub fn handle_editor_key(&mut self, key: ratatui::crossterm::event::KeyEvent) {
        self.event_handler.on_key_event(key, &mut self.state);
    }

    pub fn get_content(&self) -> String {
        self.state.lines.to_string()
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let status_theme = EditorStatusLine::default()
            // Overall status line: inherit terminal background.
            .style_line(
                Style::default()
                    .fg(Color::Rgb(170, 165, 150))
                    .bg(Color::Reset),
            )
            // Current mode: warm orange accent.
            .style_mode(
                Style::default()
                    .fg(Color::Rgb(40, 40, 40))
                    .bg(Color::Rgb(231, 138, 78))
                    .bold(),
            )
            // Search text.
            .style_search(
                Style::default()
                    .fg(Color::Rgb(212, 190, 152))
                    .bg(Color::Reset),
            );

        let syntax_highlighter =
            SyntaxHighlighter::new("ayu-dark", "rs").expect("Failed to create syntax highlighter");

        let theme = EditorTheme::default()
            .line_numbers_style(Style::default().fg(Color::DarkGray))
            .selection_style(Style::default().bg(Color::LightCyan))
            .block(Block::bordered().title(" Notely "))
            .status_line(status_theme)
            .base(Style::default().fg(Color::Reset).bg(Color::Reset));

        EditorView::new(&mut self.state)
            .theme(theme)
            .line_numbers(LineNumbers::Relative)
            .wrap(true)
            .syntax_highlighter(Some(syntax_highlighter))
            .render(area, frame.buffer_mut());
    }
}
