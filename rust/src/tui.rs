//! Full-screen, event-driven SafeHalt dashboard and shared terminal theme.
use crate::{config, detection, doctor, performance};
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use crossterm::execute;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Cell, Gauge, List, ListItem, ListState, Paragraph, Row, Table, Wrap};
use ratatui::Frame;
use std::env;
use std::io;
use std::time::Duration;

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub amber: Color,
    pub green: Color,
}

impl Palette {
    pub fn new() -> Self {
        if env::var_os("NO_COLOR").is_some() {
            return Self {
                bg: Color::Reset, surface: Color::Reset, text: Color::Reset,
                muted: Color::Reset, accent: Color::Reset, amber: Color::Reset, green: Color::Reset,
            };
        }
        Self {
            bg: Color::Rgb(9, 17, 27), surface: Color::Rgb(18, 31, 43),
            text: Color::Rgb(224, 234, 240), muted: Color::Rgb(133, 155, 170),
            accent: Color::Rgb(63, 218, 199), amber: Color::Rgb(243, 181, 92),
            green: Color::Rgb(113, 215, 155),
        }
    }

    pub fn text(self) -> Style { Style::default().fg(self.text).bg(self.surface) }
    pub fn emphasis(self) -> Style { Style::default().fg(self.accent).add_modifier(Modifier::BOLD) }
    pub fn selected(self) -> Style { Style::default().fg(self.accent).add_modifier(Modifier::BOLD | Modifier::REVERSED) }
    pub fn panel<'a>(self, title: &'a str) -> Block<'a> {
        Block::bordered().title(Span::styled(format!(" {title} "), self.emphasis()))
            .border_type(BorderType::Rounded).border_style(Style::default().fg(self.muted))
            .style(self.text())
    }
}

pub(crate) fn clean(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

pub(crate) fn shell(frame: &mut Frame, palette: Palette, section: &str, footer: &str) -> Rect {
    let area = frame.area();
    frame.render_widget(Block::default().style(Style::default().bg(palette.bg).fg(palette.text)), area);
    let regions = Layout::vertical([Constraint::Length(3), Constraint::Min(1), Constraint::Length(2)]).split(area);
    let title = Line::from(vec![
        Span::styled(" SAFEHALT / NEXT  ", palette.emphasis()),
        Span::styled(env!("CARGO_PKG_VERSION"), Style::default().fg(palette.muted)),
        Span::raw("    "), Span::styled(section, Style::default().fg(palette.amber).add_modifier(Modifier::BOLD)),
    ]);
    frame.render_widget(Paragraph::new(title).block(palette.panel("ENDPOINT SECURITY")), regions[0]);
    frame.render_widget(Paragraph::new(footer).style(Style::default().fg(palette.muted)).wrap(Wrap { trim: true }), regions[2]);
    regions[1]
}

struct MouseGuard;
impl MouseGuard {
    fn new() -> io::Result<Self> {
        execute!(io::stdout(), EnableMouseCapture)?;
        Ok(Self)
    }
}
impl Drop for MouseGuard {
    fn drop(&mut self) { let _ = execute!(io::stdout(), DisableMouseCapture); }
}

pub(crate) fn fullscreen<T>(run: impl FnOnce(&mut ratatui::DefaultTerminal) -> io::Result<T>) -> io::Result<T> {
    ratatui::run(|terminal| {
        let _mouse = MouseGuard::new()?;
        run(terminal)
    })
}

pub(crate) fn quit_key(key: KeyEvent) -> bool {
    key.code == KeyCode::Esc || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page { Overview, Core, Detection, Reputation, Protection, Recovery, Performance, Settings, About }

const PAGES: [Page; 9] = [Page::Overview, Page::Core, Page::Detection, Page::Reputation, Page::Protection, Page::Recovery, Page::Performance, Page::Settings, Page::About];

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview", Self::Core => "Core", Self::Detection => "Detection",
            Self::Reputation => "Reputation", Self::Protection => "Protection", Self::Recovery => "Recovery",
            Self::Performance => "Performance", Self::Settings => "Configuration", Self::About => "About",
        }
    }
}

struct Dashboard {
    selected: usize,
    scroll: u16,
    report: Vec<String>,
    memory: Option<performance::Memory>,
    editing: bool,
    path: String,
    validation: Vec<String>,
}

impl Dashboard {
    fn new() -> Self {
        Self { selected: 0, scroll: 0, report: Vec::new(), memory: None, editing: false, path: String::new(), validation: Vec::new() }
    }
    fn page(&self) -> Page { PAGES[self.selected] }
    fn select(&mut self, index: usize) {
        self.selected = index % PAGES.len();
        self.scroll = 0;
        self.editing = false;
        self.refresh();
    }
    fn refresh(&mut self) {
        self.report = match self.page() {
            Page::Core => doctor::report_lines(),
            Page::Detection => detection::simulation_lines(),
            Page::Reputation => vec!["External reputation | DATA MODEL ONLY".into(), "Provider requests and local cache storage are not implemented.".into(), "Unknown reputation and unavailable providers are not malware findings.".into()],
            Page::Protection => vec!["Protection engine | PLANNED".into(), "No protection actions are available in this preview.".into()],
            Page::Recovery => vec!["Recovery engine | PLANNED".into(), "No recovery operations are available in this preview.".into()],
            Page::Performance => { self.memory = performance::memory_snapshot(); performance::report_lines() },
            Page::About => vec![format!("SafeHalt Next {}", env!("CARGO_PKG_VERSION")), "Open-source Linux endpoint security foundation".into(), "License: GPL-3.0-or-later".into(), "Project: https://github.com/Vynzaro/SafeHalt".into(), "Precompiled Rust executable; no background service or privileged operations.".into()],
            _ => Vec::new(),
        };
    }
    fn handle(&mut self, key: KeyEvent) -> bool {
        if key.kind == KeyEventKind::Release { return false; }
        if self.editing {
            if key.code == KeyCode::Esc { self.editing = false; return false; }
            if quit_key(key) { return true; }
            match key.code {
                KeyCode::Enter => {
                    self.editing = false;
                    self.validation = match config::Settings::load(self.path.trim()) {
                        Ok(settings) => settings.report_lines(),
                        Err(error) => vec![format!("Validation failed: {error}")],
                    };
                }
                KeyCode::Backspace => { self.path.pop(); }
                KeyCode::Char(character) if !key.modifiers.contains(KeyModifiers::CONTROL) && self.path.len() < 4096 => self.path.push(character),
                _ => {}
            }
            return false;
        }
        if quit_key(key) || key.code == KeyCode::Char('q') { return true; }
        match key.code {
            KeyCode::Down | KeyCode::Tab | KeyCode::Right => self.select(self.selected + 1),
            KeyCode::Up | KeyCode::BackTab | KeyCode::Left => self.select(self.selected + PAGES.len() - 1),
            KeyCode::Home => self.select(0),
            KeyCode::End => self.select(PAGES.len() - 1),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_add(3).min(self.report.len() as u16),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(3),
            KeyCode::Char('r') => self.refresh(),
            KeyCode::Enter if self.page() == Page::Settings => self.editing = true,
            _ => {}
        }
        false
    }
}

fn layout(body: Rect) -> (Rect, Rect) {
    let direction = if body.width >= 68 { Direction::Horizontal } else { Direction::Vertical };
    let constraints = if direction == Direction::Horizontal { [Constraint::Length(23), Constraint::Min(1)] } else { [Constraint::Length(3), Constraint::Min(1)] };
    let regions = Layout::default().direction(direction).constraints(constraints).split(body);
    (regions[0], regions[1])
}

fn overview(frame: &mut Frame, area: Rect, palette: Palette) {
    let rows = Layout::vertical([Constraint::Length(4), Constraint::Min(1)]).split(area);
    let cards = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(rows[0]);
    frame.render_widget(Paragraph::new("OBSERVATION ONLY\nNo real protection actions").style(Style::default().fg(palette.amber)).block(palette.panel("Security mode")), cards[0]);
    frame.render_widget(Paragraph::new("6 logical engines\nExperimental foundation").style(palette.text()).block(palette.panel("Architecture")), cards[1]);
    let statuses = [
        ("SHC", "Core", "Available", palette.green),
        ("SDE", "Detection", "Simulation", palette.amber),
        ("SRE", "Reputation", "Data model", palette.amber),
        ("SPT", "Protection", "Planned", palette.muted),
        ("SRV", "Recovery", "Planned", palette.muted),
        ("SPE", "Performance", "Passive", palette.green),
    ];
    let table_rows = statuses.into_iter().map(|(id, name, status, color)| Row::new(vec![Cell::from(id), Cell::from(name), Cell::from(status).style(Style::default().fg(color))]));
    let table = Table::new(table_rows, [Constraint::Length(5), Constraint::Percentage(43), Constraint::Min(8)])
        .header(Row::new(["ID", "ENGINE", "STATUS"]).style(palette.emphasis()))
        .block(palette.panel("Engine availability")).style(palette.text());
    frame.render_widget(table, rows[1]);
}

fn render(frame: &mut Frame, dashboard: &Dashboard, palette: Palette) -> Rect {
    let footer = if dashboard.editing { "Type path  |  Enter Validate  |  Esc Cancel" } else { "↑ ↓ / Tab Navigate   PgUp/PgDn Scroll   R Refresh   Enter Configure   Q Quit" };
    let body = shell(frame, palette, "OBSERVATION ONLY", footer);
    let (navigation, panel) = layout(body);
    if body.width >= 68 {
        let items = PAGES.iter().enumerate().map(|(index, page)| ListItem::new(format!("{:02}  {}", index + 1, page.title())));
        let mut state = ListState::default();
        state.select(Some(dashboard.selected));
        frame.render_stateful_widget(List::new(items).block(palette.panel("Navigation")).highlight_style(palette.selected()).highlight_symbol("› "), navigation, &mut state);
    } else {
        frame.render_widget(Paragraph::new(format!("{} / {}  ·  {}", dashboard.selected + 1, PAGES.len(), dashboard.page().title())).block(palette.panel("Navigation")).style(palette.emphasis()), navigation);
    }
    match dashboard.page() {
        Page::Overview => overview(frame, panel, palette),
        Page::Performance => {
            let rows = Layout::vertical([Constraint::Length(4), Constraint::Min(1)]).split(panel);
            if let Some(memory) = &dashboard.memory {
                if let Some(available) = memory.available_kib {
                    let ratio = available as f64 / memory.total_kib as f64;
                    frame.render_widget(Gauge::default().block(palette.panel("Memory available")).gauge_style(Style::default().fg(palette.accent)).ratio(ratio).label(format!("{} / {} MiB", available / 1024, memory.total_kib / 1024)), rows[0]);
                } else { frame.render_widget(Paragraph::new("Memory availability unavailable").block(palette.panel("Memory")), rows[0]); }
            } else { frame.render_widget(Paragraph::new("Memory statistics unavailable").block(palette.panel("Memory")), rows[0]); }
            frame.render_widget(Paragraph::new(dashboard.report.iter().map(|line| clean(line)).collect::<Vec<_>>().join("\n\n")).block(palette.panel("Live passive sample · 2s")).wrap(Wrap { trim: false }).scroll((dashboard.scroll, 0)), rows[1]);
        }
        Page::Settings => {
            let rows = Layout::vertical([Constraint::Length(4), Constraint::Min(1)]).split(panel);
            let title = if dashboard.editing { "Editing path" } else { "Press Enter to edit configuration path" };
            let input = if dashboard.path.is_empty() { "Path to safehalt.conf".into() } else { clean(&dashboard.path) };
            frame.render_widget(Paragraph::new(input).block(palette.panel(title)).style(if dashboard.editing { palette.emphasis() } else { palette.text() }).wrap(Wrap { trim: false }), rows[0]);
            let result = if dashboard.validation.is_empty() { "Configuration validation is read-only. No settings are applied or saved.".into() } else { dashboard.validation.iter().map(|line| clean(line)).collect::<Vec<_>>().join("\n\n") };
            frame.render_widget(Paragraph::new(result).block(palette.panel("Validation result")).wrap(Wrap { trim: false }), rows[1]);
        }
        page => {
            frame.render_widget(Paragraph::new(dashboard.report.iter().map(|line| clean(line)).collect::<Vec<_>>().join("\n\n")).block(palette.panel(page.title())).wrap(Wrap { trim: false }).scroll((dashboard.scroll, 0)).alignment(Alignment::Left), panel);
        }
    }
    navigation
}

pub fn launch() -> io::Result<()> {
    fullscreen(|terminal| {
        let palette = Palette::new();
        let mut dashboard = Dashboard::new();
        loop {
            let mut navigation = Rect::default();
            terminal.draw(|frame| navigation = render(frame, &dashboard, palette))?;
            // Wait for input on static pages; only the performance view needs periodic samples.
            if dashboard.page() == Page::Performance && !event::poll(Duration::from_secs(2))? {
                dashboard.refresh();
                continue;
            }
            match event::read()? {
                Event::Key(key) if dashboard.handle(key) => break Ok(()),
                Event::Mouse(mouse) => {
                    match mouse.kind {
                        MouseEventKind::Down(MouseButton::Left) if navigation.height > 3 && mouse.column > navigation.x && mouse.column < navigation.right() && mouse.row > navigation.y && mouse.row < navigation.bottom() => {
                            let index = usize::from(mouse.row - navigation.y - 1);
                            if index < PAGES.len() { dashboard.select(index); }
                        }
                        MouseEventKind::ScrollDown => dashboard.scroll = dashboard.scroll.saturating_add(1).min(dashboard.report.len() as u16),
                        MouseEventKind::ScrollUp => dashboard.scroll = dashboard.scroll.saturating_sub(1),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    #[test]
    fn dashboard_navigation_wraps_and_keeps_real_protection_unavailable() {
        let mut dashboard = Dashboard::new();
        dashboard.handle(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        assert_eq!(dashboard.page(), Page::About);
        dashboard.select(4);
        assert_eq!(dashboard.page(), Page::Protection);
        assert!(dashboard.report.iter().any(|line| line.contains("No protection actions")));
    }

    #[test]
    fn renders_a_dashboard_on_wide_and_narrow_terminals() {
        for (width, height) in [(100, 30), (45, 20)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            let dashboard = Dashboard::new();
            terminal.draw(|frame| { render(frame, &dashboard, Palette::new()); }).unwrap();
            let text: String = terminal.backend().buffer().content().iter().map(|cell| cell.symbol()).collect();
            assert!(text.contains("SAFEHALT"));
            assert!(text.contains("OBSERVATION"));
        }
    }
}
