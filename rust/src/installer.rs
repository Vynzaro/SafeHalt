//! Ratatui installation wizard. The verified package script owns path planning and copying.
use crate::tui::{self, clean, Palette};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, MouseButton, MouseEventKind};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode { Personal, System, Portable }
const MODES: [Mode; 3] = [Mode::Personal, Mode::System, Mode::Portable];

impl Mode {
    fn argument(self) -> &'static str {
        match self { Self::Personal => "personal", Self::System => "system", Self::Portable => "portable" }
    }
    fn label(self) -> &'static str {
        match self { Self::Personal => "Personal", Self::System => "System-wide", Self::Portable => "Portable" }
    }
    fn description(self) -> &'static str {
        match self {
            Self::Personal => "Recommended for regular users. Installs the executable in ~/.local/bin and follows XDG configuration, data, state and cache locations. No administrator access needed.",
            Self::System => "Installs the executable and resources under /usr/local with system configuration and state in standard FHS locations. Requires an explicitly authorized administrator invocation.",
            Self::Portable => "Run the verified executable directly from this package. No executable, configuration, state or resources are copied to permanent installation paths.",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Options { mode: Mode, destination: Option<String> }

impl Options {
    fn parse(args: &[&str]) -> Result<Self, String> {
        let mut options = Self { mode: Mode::Personal, destination: None };
        let mut args = args.iter().copied();
        while let Some(argument) = args.next() {
            match argument {
                "--mode" => {
                    let value = args.next().ok_or("Missing mode")?;
                    options.mode = MODES.into_iter().find(|mode| mode.argument() == value).ok_or("Invalid mode")?;
                }
                "--dest" => options.destination = Some(args.next().ok_or("Missing destination")?.to_string()),
                "--replace" => {}, // The graphical wizard still requires a separate update confirmation.
                _ => return Err("Unknown installer argument".into()),
            }
        }
        if options.mode != Mode::Personal && options.destination.is_some() {
            return Err("A custom destination requires personal mode".into());
        }
        Ok(options)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage { Mode, Terms, Plan, Installing, Complete }

struct Wizard {
    selected: usize,
    stage: Stage,
    script: PathBuf,
    destination: Option<String>,
    license: String,
    scroll: u16,
    plan: String,
    can_install: bool,
    update: bool,
    result: String,
    success: bool,
}

impl Wizard {
    fn new(options: Options) -> Result<Self, String> {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        let package = executable.parent().ok_or("Cannot locate the package")?;
        let script = package.join("install.sh");
        if !script.is_file() { return Err("The wizard must be launched from an extracted SafeHalt package".into()); }
        let license = fs::read_to_string(package.join("LICENSE")).map_err(|error| format!("Cannot read the package license: {error}"))?;
        let selected = MODES.iter().position(|mode| *mode == options.mode).unwrap_or(0);
        Ok(Self { selected, stage: Stage::Mode, script, destination: options.destination, license, scroll: 0, plan: String::new(), can_install: false, update: false, result: String::new(), success: false })
    }
    fn mode(&self) -> Mode { MODES[self.selected] }
    fn backend(&self, plan: bool) -> Result<String, String> {
        let mut command = Command::new("sh");
        command.arg(&self.script).args(["--mode", self.mode().argument()]);
        if self.mode() == Mode::Personal {
            if let Some(destination) = &self.destination { command.arg("--dest").arg(destination); }
        }
        if plan { command.arg("--plan"); }
        else {
            command.args(["--non-interactive", "--accept-terms"]);
            if self.update { command.arg("--replace"); }
        }
        let output = command.output().map_err(|error| error.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if output.status.success() { Ok(stdout) }
        else { Err(format!("{}\n{}", stdout, String::from_utf8_lossy(&output.stderr))) }
    }
    fn prepare(&mut self) {
        self.scroll = 0;
        self.stage = Stage::Plan;
        match self.backend(true) {
            Ok(plan) => {
                self.update = plan.lines().any(|line| line == "Action: update");
                self.can_install = !plan.lines().any(|line| line == "Authorization: Administrator required");
                self.plan = plan;
                if !self.can_install { self.plan.push_str("\nAdministrator access is required. Exit and run:\n sudo sh install.sh --mode system\n"); }
            }
            Err(error) => { self.update = false; self.can_install = false; self.plan = error; }
        }
    }
    fn install(&mut self) {
        match self.backend(false) {
            Ok(result) => { self.result = result; self.success = true; }
            Err(error) => { self.result = error; self.success = false; }
        }
        self.stage = Stage::Complete;
        self.scroll = 0;
    }
}

fn sanitized_lines(text: &str) -> String { text.lines().map(clean).collect::<Vec<_>>().join("\n") }

fn render(frame: &mut Frame, wizard: &Wizard, palette: Palette) -> Rect {
    let footer = match wizard.stage {
        Stage::Mode => "↑ ↓ / Tab Choose mode    Enter Continue    Q Cancel",
        Stage::Terms => "↑ ↓ / PgUp/PgDn Read license    A Accept    D Decline    Esc Back",
        Stage::Plan if !wizard.can_install => "Esc Back    Q Cancel",
        Stage::Plan if wizard.update => "U Confirm replacement    Esc Back    Q Cancel    PgUp/PgDn Scroll",
        Stage::Plan => "I Confirm installation    Esc Back    Q Cancel    PgUp/PgDn Scroll",
        Stage::Installing => "Applying the confirmed installation plan…",
        Stage::Complete if wizard.success && wizard.mode() != Mode::System => "L Launch SafeHalt    Q Finish    PgUp/PgDn Scroll",
        Stage::Complete => "Q Finish    PgUp/PgDn Scroll",
    };
    let body = tui::shell(frame, palette, "SETUP WIZARD", footer);
    let regions = Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).split(body);
    let current = match wizard.stage { Stage::Mode => 0, Stage::Terms => 1, Stage::Plan => 2, Stage::Installing | Stage::Complete => 3 };
    let mut steps = Vec::new();
    for (index, label) in ["01 Mode", "02 License", "03 Review", "04 Complete"].into_iter().enumerate() {
        if index > 0 { steps.push(Span::raw("  ›  ")); }
        steps.push(Span::styled(label, if index == current { palette.selected() } else { Style::default().fg(palette.muted) }));
    }
    frame.render_widget(Paragraph::new(Line::from(steps)).block(palette.panel("Installation progress")), regions[0]);
    let panel = regions[1];
    match wizard.stage {
        Stage::Mode => {
            let split = if panel.width >= 66 { Layout::horizontal([Constraint::Length(25), Constraint::Min(1)]).split(panel) }
                else { Layout::vertical([Constraint::Length(5), Constraint::Min(1)]).split(panel) };
            let mut selection = ListState::default();
            selection.select(Some(wizard.selected));
            frame.render_stateful_widget(List::new(MODES.map(|mode| ListItem::new(mode.label()))).block(palette.panel("Choose installation mode")).highlight_symbol("› ").highlight_style(palette.selected()), split[0], &mut selection);
            let body = format!("{}\n\n{}\n\nThe UI libraries are compiled into the prebuilt executable. No Rust, Cargo or Python installation is required.", wizard.mode().label(), wizard.mode().description());
            frame.render_widget(Paragraph::new(body).block(palette.panel("Details")).wrap(Wrap { trim: false }), split[1]);
            split[0]
        }
        Stage::Terms => {
            let split = Layout::vertical([Constraint::Length(5), Constraint::Min(1)]).split(panel);
            frame.render_widget(Paragraph::new("SafeHalt is GPL-3.0-or-later free software. This preview provides observation and simulation only. Continuing confirms that you have read the scope; it does not restrict GPL rights. No installation changes have been made.").block(palette.panel("Terms and scope")).wrap(Wrap { trim: false }), split[0]);
            frame.render_widget(Paragraph::new(sanitized_lines(&wizard.license)).block(palette.panel("Full license · scroll to read")).wrap(Wrap { trim: false }).scroll((wizard.scroll, 0)), split[1]);
            Rect::default()
        }
        Stage::Plan => {
            let split = Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).split(panel);
            let summary = if !wizard.can_install { "REVIEW REQUIRED · installation is unavailable" } else if wizard.update { "An existing executable will be replaced only after explicit confirmation." } else { "Confirm the verified package and destination before any files are copied." };
            frame.render_widget(Paragraph::new(summary).style(Style::default().fg(palette.amber)).block(palette.panel("Confirmation")).wrap(Wrap { trim: false }), split[0]);
            frame.render_widget(Paragraph::new(sanitized_lines(&wizard.plan)).block(palette.panel("Exact installation plan")).wrap(Wrap { trim: false }).scroll((wizard.scroll, 0)), split[1]);
            Rect::default()
        }
        Stage::Installing => {
            frame.render_widget(Paragraph::new("Installing the verified prebuilt package and preserving existing configuration…").block(palette.panel("Applying changes")).wrap(Wrap { trim: false }), panel);
            Rect::default()
        }
        Stage::Complete => {
            let title = if wizard.success { "Installation complete" } else { "Installation failed" };
            let color = if wizard.success { palette.green } else { palette.amber };
            let mut result = sanitized_lines(&wizard.result);
            if wizard.success && wizard.mode() == Mode::System { result.push_str("\nRun safehalt-next from your regular user account."); }
            frame.render_widget(Paragraph::new(result).block(palette.panel(title)).style(Style::default().fg(color).add_modifier(Modifier::BOLD)).wrap(Wrap { trim: false }).scroll((wizard.scroll, 0)), panel);
            Rect::default()
        }
    }
}

enum Outcome { Cancel, Finish, Launch, Failed }

pub fn launch(args: &[&str]) -> Result<ExitCode, String> {
    if !crate::ui::interactive_terminal() { return Err("The installation wizard requires an interactive terminal".into()); }
    let mut wizard = Wizard::new(Options::parse(args)?)?;
    let outcome = tui::fullscreen(|terminal| {
        let palette = Palette::new();
        loop {
            let mut mode_area = Rect::default();
            terminal.draw(|frame| mode_area = render(frame, &wizard, palette))?;
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    if key.code == KeyCode::Char('q') || (tui::quit_key(key) && key.code != KeyCode::Esc) {
                        break Ok(if wizard.stage == Stage::Complete { if wizard.success { Outcome::Finish } else { Outcome::Failed } } else { Outcome::Cancel });
                    }
                    match wizard.stage {
                        Stage::Mode => match key.code {
                            KeyCode::Up | KeyCode::BackTab => wizard.selected = (wizard.selected + MODES.len() - 1) % MODES.len(),
                            KeyCode::Down | KeyCode::Tab => wizard.selected = (wizard.selected + 1) % MODES.len(),
                            KeyCode::Enter => { wizard.stage = Stage::Terms; wizard.scroll = 0; }
                            KeyCode::Esc => break Ok(Outcome::Cancel),
                            _ => {}
                        },
                        Stage::Terms => match key.code {
                            KeyCode::Char('a') | KeyCode::Char('A') => wizard.prepare(),
                            KeyCode::Char('d') | KeyCode::Char('D') => break Ok(Outcome::Cancel),
                            KeyCode::Esc => { wizard.stage = Stage::Mode; wizard.scroll = 0; }
                            KeyCode::Down | KeyCode::PageDown => wizard.scroll = wizard.scroll.saturating_add(if key.code == KeyCode::PageDown { 8 } else { 1 }).min(wizard.license.lines().count() as u16),
                            KeyCode::Up | KeyCode::PageUp => wizard.scroll = wizard.scroll.saturating_sub(if key.code == KeyCode::PageUp { 8 } else { 1 }),
                            _ => {}
                        },
                        Stage::Plan => match key.code {
                            KeyCode::Esc => { wizard.stage = Stage::Terms; wizard.scroll = 0; }
                            KeyCode::PageDown | KeyCode::Down => wizard.scroll = wizard.scroll.saturating_add(3).min(wizard.plan.lines().count() as u16),
                            KeyCode::PageUp | KeyCode::Up => wizard.scroll = wizard.scroll.saturating_sub(3),
                            KeyCode::Char('i' | 'I' | 'u' | 'U') if wizard.can_install => {
                                let correct = if wizard.update { matches!(key.code, KeyCode::Char('u' | 'U')) } else { matches!(key.code, KeyCode::Char('i' | 'I')) };
                                if correct {
                                    wizard.stage = Stage::Installing;
                                    terminal.draw(|frame| { render(frame, &wizard, palette); })?;
                                    wizard.install();
                                }
                            }
                            _ => {}
                        },
                        Stage::Complete => match key.code {
                            KeyCode::Char('l' | 'L') if wizard.success && wizard.mode() != Mode::System => break Ok(Outcome::Launch),
                            KeyCode::Esc | KeyCode::Enter => break Ok(if wizard.success { Outcome::Finish } else { Outcome::Failed }),
                            KeyCode::PageDown | KeyCode::Down => wizard.scroll = wizard.scroll.saturating_add(3).min(wizard.result.lines().count() as u16),
                            KeyCode::PageUp | KeyCode::Up => wizard.scroll = wizard.scroll.saturating_sub(3),
                            _ => {}
                        },
                        Stage::Installing => {}
                    }
                }
                Event::Mouse(mouse) if wizard.stage == Stage::Mode && mouse.kind == MouseEventKind::Down(MouseButton::Left)
                    && mouse.column > mode_area.x && mouse.column < mode_area.right() && mouse.row > mode_area.y && mouse.row < mode_area.bottom() => {
                    let index = usize::from(mouse.row - mode_area.y - 1);
                    if index < MODES.len() { wizard.selected = index; }
                }
                _ => {}
            }
        }
    }).map_err(|error| error.to_string())?;
    match outcome {
        Outcome::Cancel => { println!("Installation cancelled. No installation changes were made."); Ok(ExitCode::from(3)) }
        Outcome::Finish => { println!("SafeHalt setup complete."); Ok(ExitCode::SUCCESS) }
        Outcome::Failed => Ok(ExitCode::from(1)),
        Outcome::Launch => { crate::tui::launch().map_err(|error| error.to_string())?; Ok(ExitCode::SUCCESS) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installation_modes_do_not_allow_custom_privileged_paths() {
        assert_eq!(Options::parse(&["--mode", "portable"]).unwrap().mode, Mode::Portable);
        assert!(Options::parse(&["--mode", "system", "--dest", "/tmp/example"]).is_err());
        assert!(Options::parse(&["--mode", "unknown"]).is_err());
    }
}
