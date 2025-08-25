use tui::{
    backend::{Backend, CrosstermBackend},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Span, Spans, Text},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame, Terminal,
};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Stdout};
use crate::smsm::{SmsProvider, message::Message};
use log::{info, error};

pub struct App {
    messages: Vec<Message>,
    list_state: ListState,
    selected_message: Option<usize>,
    show_detail: bool,
    input_mode: InputMode,
    input: String,
    send_to: String,
    provider: Box<dyn SmsProvider>,
}

#[derive(Clone, Copy, PartialEq)]
enum InputMode {
    Normal,
    Compose,
    SetRecipient,
}

impl App {
    pub fn new(provider: Box<dyn SmsProvider>) -> Result<App, String> {
        let mut app = App {
            messages: Vec::new(),
            list_state: ListState::default(),
            selected_message: None,
            show_detail: false,
            input_mode: InputMode::Normal,
            input: String::new(),
            send_to: String::new(),
            provider,
        };
        
        app.refresh_messages()?;
        if !app.messages.is_empty() {
            app.list_state.select(Some(0));
            app.selected_message = Some(0);
        }
        
        Ok(app)
    }

    fn refresh_messages(&mut self) -> Result<(), String> {
        self.messages = self.provider.receive_sms()?;
        info!("Refreshed messages: {} total", self.messages.len());
        Ok(())
    }

    fn next_message(&mut self) {
        if self.messages.is_empty() {
            return;
        }
        
        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= self.messages.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
        self.selected_message = Some(i);
    }

    fn previous_message(&mut self) {
        if self.messages.is_empty() {
            return;
        }
        
        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    self.messages.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
        self.selected_message = Some(i);
    }

    fn send_sms(&mut self) -> Result<(), String> {
        if !self.send_to.is_empty() && !self.input.is_empty() {
            self.provider.send_sms(&self.send_to, &self.input)?;
            self.input.clear();
            self.send_to.clear();
            self.input_mode = InputMode::Normal;
            info!("SMS sent successfully");
        }
        Ok(())
    }
}

pub fn run_ui(provider: Box<dyn SmsProvider>) -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(provider)?;
    let res = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {:?}", err)
    }

    Ok(())
}

fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match app.input_mode {
                    InputMode::Normal => match key.code {
                        KeyCode::Char('q') => return Ok(()),
                        KeyCode::Char('r') => {
                            if let Err(e) = app.refresh_messages() {
                                error!("Failed to refresh messages: {}", e);
                            }
                        }
                        KeyCode::Char('c') => {
                            app.input_mode = InputMode::SetRecipient;
                        }
                        KeyCode::Down | KeyCode::Char('j') => app.next_message(),
                        KeyCode::Up | KeyCode::Char('k') => app.previous_message(),
                        KeyCode::Enter => app.show_detail = !app.show_detail,
                        _ => {}
                    },
                    InputMode::SetRecipient => match key.code {
                        KeyCode::Enter => {
                            if !app.input.is_empty() {
                                app.send_to = app.input.clone();
                                app.input.clear();
                                app.input_mode = InputMode::Compose;
                            }
                        }
                        KeyCode::Esc => {
                            app.input.clear();
                            app.input_mode = InputMode::Normal;
                        }
                        KeyCode::Backspace => {
                            app.input.pop();
                        }
                        KeyCode::Char(c) => {
                            app.input.push(c);
                        }
                        _ => {}
                    },
                    InputMode::Compose => match key.code {
                        KeyCode::Esc => {
                            app.input.clear();
                            app.send_to.clear();
                            app.input_mode = InputMode::Normal;
                        }
                        KeyCode::Enter if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => {
                            if let Err(e) = app.send_sms() {
                                error!("Failed to send SMS: {}", e);
                            }
                        }
                        KeyCode::Backspace => {
                            app.input.pop();
                        }
                        KeyCode::Char(c) => {
                            app.input.push(c);
                        }
                        _ => {}
                    },
                }
            }
        }
    }
}

fn ui<B: Backend>(f: &mut Frame<B>, app: &App) {
    let size = f.size();
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ].as_ref())
        .split(size);

    let title = Paragraph::new("EC20 SMS Manager")
        .style(Style::default().fg(Color::Cyan))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)].as_ref())
        .split(chunks[1]);

    let items: Vec<ListItem> = app
        .messages
        .iter()
        .enumerate()
        .map(|(i, msg)| {
            let content = format!("{}: {} - {}", 
                msg.get_id(),
                msg.get_sender(), 
                msg.get_content().chars().take(30).collect::<String>()
            );
            ListItem::new(content)
        })
        .collect();

    let messages = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Messages"))
        .highlight_style(
            Style::default()
                .bg(Color::LightBlue)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");
    f.render_stateful_widget(messages, main_chunks[0], &mut app.list_state.clone());

    let detail_text = if app.show_detail {
        if let Some(i) = app.selected_message {
            if i < app.messages.len() {
                let msg = &app.messages[i];
                format!("From: {}\nTime: {}\n\nContent:\n{}", 
                    msg.get_sender(),
                    msg.get_time().format("%Y-%m-%d %H:%M:%S"),
                    msg.get_content()
                )
            } else {
                "No message selected".to_string()
            }
        } else {
            "No message selected".to_string()
        }
    } else {
        "Press Enter to show details".to_string()
    };

    let detail = Paragraph::new(detail_text)
        .block(Block::default().borders(Borders::ALL).title("Detail"))
        .wrap(Wrap { trim: true });
    f.render_widget(detail, main_chunks[1]);

    let help_text = match app.input_mode {
        InputMode::Normal => "q: Quit | r: Refresh | c: Compose | Up/Down: Navigate | Enter: Toggle Detail",
        InputMode::SetRecipient => "Enter recipient number (Esc to cancel):",
        InputMode::Compose => "Type message (Ctrl+Enter to send, Esc to cancel):",
    };

    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(help, chunks[2]);

    if app.input_mode != InputMode::Normal {
        let popup_area = centered_rect(60, 20, size);
        f.render_widget(Clear, popup_area);
        
        let input_title = match app.input_mode {
            InputMode::SetRecipient => format!("Recipient: {}", app.input),
            InputMode::Compose => format!("To: {} | Message: {}", app.send_to, app.input),
            _ => String::new(),
        };

        let input_block = Paragraph::new(input_title)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title("Compose SMS"));
        f.render_widget(input_block, popup_area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ].as_ref())
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ].as_ref())
        .split(popup_layout[1])[1]
}