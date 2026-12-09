use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use crate::ui::{editor::Editor, file_picker::FilePicker};

const TICK_RATE: Duration = Duration::from_millis(500);

pub struct App {
    running: bool,
    show_popup: bool,
    file_picker: FilePicker,
    editor: Editor,
    active_file: Option<PathBuf>,
}

impl App {
    pub fn new() -> color_eyre::Result<Self> {
        Ok(Self {
            running: true,
            show_popup: false,
            file_picker: FilePicker::new()?,
            editor: Editor::new(),
            active_file: None,
        })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        let mut last_tick = Instant::now();

        while self.running {
            terminal.draw(|frame| self.render(frame))?;

            let timeout = TICK_RATE.saturating_sub(last_tick.elapsed());

            if event::poll(timeout)?
                && let Event::Key(key) = event::read()?
            {
                self.handle_key(key)?;
            }

            if last_tick.elapsed() >= TICK_RATE {
                last_tick = Instant::now();
            }
        }

        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) -> color_eyre::Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        if self.show_popup {
            if key.code == KeyCode::Esc {
                self.show_popup = false;
            } else {
                if let Some(path) = self.file_picker.handle_exp_key(key)? {
                    let content = std::fs::read_to_string(&path)?;
                    self.editor.set_content(content);
                    self.show_popup = false;
                    self.active_file = Some(path);
                }
            }

            return Ok(());
        }

        if key.code == KeyCode::Char('f') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.show_popup = true;
            return Ok(());
        }
        if key.code == KeyCode::Char('q') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.running = false;
            return Ok(());
        }

        if key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.save_file()?;
            return Ok(());
        }

        self.editor.handle_editor_key(key);

        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        self.editor.render(frame, frame.area());
        if self.show_popup {
            self.file_picker.render(frame);
        }
    }

    fn save_file(&self) -> color_eyre::Result<()> {
        let updated_edits = self.editor.get_content();
        if let Some(path) = &self.active_file {
            std::fs::write(path, updated_edits)?
        }
        Ok(())
    }
}
