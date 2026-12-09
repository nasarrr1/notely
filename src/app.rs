use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
};

use std::time::{Duration, Instant};

use crate::ui::{editor::Editor, file_picker::FilePicker};

const TICK_RATE: Duration = Duration::from_millis(500);

pub struct App {
    running: bool,
    show_popup: bool,
    file_picker: FilePicker,
    editor: Editor,
}

impl App {
    pub fn new() -> std::io::Result<Self> {
        Ok(Self {
            running: true,
            show_popup: false,
            file_picker: FilePicker::new()?,
            editor: Editor::new(),
        })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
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

    fn handle_key(&mut self, key: KeyEvent) -> std::io::Result<()> {
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }

        if self.show_popup {
            if key.code == KeyCode::Esc {
                self.show_popup = false;
            } else {
                self.file_picker.handle_exp_key(key)?;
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

        self.editor.handle_editor_key(key);

        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        self.editor.render(frame, frame.area());
        if self.show_popup {
            self.file_picker.render(frame);
        }
    }
}
