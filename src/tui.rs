use crate::sleep;
use chrono::TimeDelta;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Tabs};
use ratatui::{Frame, Terminal};
use std::io;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    SleepNow,
    WakeAt,
}

impl Mode {
    fn next(self) -> Self {
        match self {
            Self::SleepNow => Self::WakeAt,
            Self::WakeAt => Self::SleepNow,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::SleepNow => 0,
            Self::WakeAt => 1,
        }
    }
}

struct App {
    mode: Mode,
    wake_input: String,
    sleep_delay: u64,
}

impl App {
    fn new(sleep_delay: u64) -> Self {
        Self {
            mode: Mode::SleepNow,
            wake_input: "07:30".to_string(),
            sleep_delay,
        }
    }

    fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
        loop {
            terminal.draw(|frame| self.render(frame))?;

            if event::poll(Duration::from_millis(250))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => break,
                        KeyCode::Tab | KeyCode::BackTab => self.mode = self.mode.next(),
                        KeyCode::Char('+') => self.sleep_delay += 5,
                        KeyCode::Char('-') => self.sleep_delay = self.sleep_delay.saturating_sub(5),
                        KeyCode::Backspace if self.mode == Mode::WakeAt => {
                            self.wake_input.pop();
                        }
                        KeyCode::Char(c) if self.mode == Mode::WakeAt => {
                            if c.is_ascii_digit() || c == ':' {
                                self.wake_input.push(c);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(8),
                Constraint::Length(3),
            ])
            .split(area);

        let title = Paragraph::new("Hypnos")
            .style(Style::default().add_modifier(Modifier::BOLD))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Sleep Cycle Calculator"),
            );
        frame.render_widget(title, chunks[0]);

        let tabs = Tabs::new(vec!["Sleep Now", "Wake At"])
            .select(self.mode.index())
            .block(Block::default().borders(Borders::ALL).title("Mode"))
            .style(Style::default().fg(Color::Gray))
            .highlight_style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            );
        frame.render_widget(tabs, chunks[1]);

        match self.mode {
            Mode::SleepNow => self.render_sleep_now(frame, chunks[2]),
            Mode::WakeAt => self.render_wake_at(frame, chunks[2]),
        }

        let help = Paragraph::new(
            "+/-: delay (+/-5min)  Tab: switch mode  q/Esc: quit  Wake At: type HHMM or HH:MM",
        )
        .block(Block::default().borders(Borders::ALL).title("Keys"));
        frame.render_widget(help, chunks[3]);
    }

    fn render_sleep_now(&self, frame: &mut Frame, area: Rect) {
        let now = chrono::Local::now();
        let fall_asleep_at = now + TimeDelta::minutes(self.sleep_delay as i64);
        let times = sleep::calculate_wake_times(fall_asleep_at);

        let mut items = vec![
            ListItem::new(format!("Now: {}", now.format("%H:%M"))),
            ListItem::new(format!(
                "Falling asleep at: {} (+{} min)",
                fall_asleep_at.format("%H:%M"),
                self.sleep_delay
            )),
            ListItem::new(""),
            ListItem::new("Wake-up times:"),
        ];

        for st in times {
            let marker = if st.recommended { " ⭐" } else { "" };
            items.push(ListItem::new(format!(
                "- {}  ({} sleep){}",
                st.time.format("%H:%M"),
                sleep::format_duration(st.duration),
                marker
            )));
        }

        let list =
            List::new(items).block(Block::default().borders(Borders::ALL).title("Sleep Now"));
        frame.render_widget(list, area);
    }

    fn render_wake_at(&self, frame: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(5)])
            .split(area);

        let input = Paragraph::new(Line::from(vec![
            Span::raw("Wake at: "),
            Span::styled(
                if self.wake_input.is_empty() {
                    ""
                } else {
                    &self.wake_input
                },
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]))
        .block(Block::default().borders(Borders::ALL).title("Input"));
        frame.render_widget(input, chunks[0]);

        let mut items = Vec::new();
        let normalized = normalize_time_input(&self.wake_input);
        if let Some(at) = normalized {
            let wake = sleep::parse_wake_time(&at);
            let sleep_start = wake - TimeDelta::minutes(self.sleep_delay as i64);
            let times = sleep::calculate_bedtimes(sleep_start, wake);

            items.push(ListItem::new(format!("Wake target: {}", at)));
            items.push(ListItem::new(""));
            items.push(ListItem::new("Bedtimes:"));

            for st in times {
                let marker = if st.recommended { " ⭐" } else { "" };
                items.push(ListItem::new(format!(
                    "- {}  ({} sleep){}",
                    st.time.format("%H:%M"),
                    sleep::format_duration(st.duration),
                    marker
                )));
            }
        } else {
            items.push(ListItem::new("Type a valid time in HHMM or HH:MM format."));
            items.push(ListItem::new("Example: 0730 or 07:30"));
        }

        let results =
            List::new(items).block(Block::default().borders(Borders::ALL).title("Wake At"));
        frame.render_widget(results, chunks[1]);
    }
}

fn normalize_time_input(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    if chrono::NaiveTime::parse_from_str(trimmed, "%H:%M").is_ok() {
        return Some(trimmed.to_string());
    }

    if trimmed.len() == 4 && trimmed.chars().all(|c| c.is_ascii_digit()) {
        let normalized = format!("{}:{}", &trimmed[..2], &trimmed[2..]);
        if chrono::NaiveTime::parse_from_str(&normalized, "%H:%M").is_ok() {
            return Some(normalized);
        }
    }

    None
}

pub fn run(sleep_delay: u64) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(sleep_delay);
    let result = app.run(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}
