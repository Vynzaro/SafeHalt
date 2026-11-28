//! Lightweight terminal presentation. No background process or terminal dependency.
use crate::{config, detection, doctor, performance};
use std::env;
use std::io::{self, BufRead, IsTerminal, Write};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy)]
pub struct Theme {
    enhanced: bool,
    width: usize,
}

impl Theme {
    pub fn plain(width: usize) -> Self {
        Self {
            enhanced: false,
            width: width.clamp(30, 96),
        }
    }

    fn terminal() -> Self {
        let width = env::var("COLUMNS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(68);
        let enhanced = io::stdout().is_terminal()
            && env::var_os("NO_COLOR").is_none()
            && env::var("TERM").is_ok_and(|term| term != "dumb");
        Self {
            enhanced,
            ..Self::plain(width)
        }
    }

    fn paint(self, style: &str, text: &str) -> String {
        if self.enhanced {
            format!("\x1b[{style}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    fn accent(self, text: &str) -> String {
        self.paint("1;38;5;45", text)
    }

    fn muted(self, text: &str) -> String {
        self.paint("38;5;245", text)
    }

    fn warning(self, text: &str) -> String {
        self.paint("1;38;5;214", text)
    }

    fn header(self, out: &mut impl Write, section: &str, clear: bool) -> io::Result<()> {
        if clear && self.enhanced {
            write!(out, "\x1b[2J\x1b[H")?;
        }
        let (top_left, top_right, bottom_left, bottom_right, edge, bar) = if self.enhanced {
            ("╭", "╮", "╰", "╯", "│", "─")
        } else {
            ("+", "+", "+", "+", "|", "-")
        };
        let inner_width = self.width - 2;
        let rule = bar.repeat(inner_width);
        writeln!(out, "{}", self.accent(&format!("{top_left}{rule}{top_right}")))?;
        for text in ["SAFEHALT  /  NEXT".to_string(), format!("v{VERSION}")] {
            let width = inner_width - 2;
            let text: String = text.chars().take(width).collect();
            let line = format!("{edge} {text:<width$} {edge}");
            writeln!(out, "{}", self.accent(&line))?;
        }
        writeln!(out, "{}", self.accent(&format!("{bottom_left}{rule}{bottom_right}")))?;
        writeln!(out, "  {}", self.accent(section))?;
        writeln!(out, "  {}\n", self.muted("LINUX ENDPOINT SECURITY  /  EXPERIMENTAL"))
    }

    fn rule(self, out: &mut impl Write) -> io::Result<()> {
        let bar = if self.enhanced { "─" } else { "-" };
        writeln!(out, "{}", self.muted(&bar.repeat(self.width)))
    }

    fn report(self, out: &mut impl Write, title: &str, lines: &[String], clear: bool) -> io::Result<()> {
        self.header(out, title, clear)?;
        let bullet = if self.enhanced { "•" } else { "-" };
        for line in lines {
            writeln!(out, "  {} {}", self.muted(bullet), safe_text(line))?;
        }
        writeln!(out)?;
        self.rule(out)
    }

    fn menu(self, out: &mut impl Write, notice: Option<&str>) -> io::Result<()> {
        self.header(out, "DASHBOARD", true)?;
        writeln!(out, "  {}", self.warning("[ OBSERVATION ONLY ]"))?;
        writeln!(out, "  No real protection actions or elevated privileges.\n")?;
        writeln!(out, "  {}", self.accent("SYSTEM"))?;
        for (key, label, description) in [
            ("01", "System diagnostics", "Detected Linux capabilities"),
            ("02", "Performance overview", "Passive CPU and memory metrics"),
            ("03", "Engine status", "Available and planned engines"),
        ] {
            self.menu_item(out, key, label, description)?;
        }
        writeln!(out, "\n  {}", self.accent("TOOLS"))?;
        for (key, label, description) in [
            ("04", "Validate configuration", "Read and check a settings file"),
            ("05", "Simulated assessment", "Review synthetic security findings"),
            ("06", "About SafeHalt", "Version, license and project"),
        ] {
            self.menu_item(out, key, label, description)?;
        }
        writeln!(out, "\n  {}  Quit", self.accent("[Q]"))?;
        if let Some(notice) = notice {
            writeln!(out, "\n  {}", self.warning(notice))?;
        }
        self.rule(out)
    }

    fn menu_item(self, out: &mut impl Write, key: &str, label: &str, description: &str) -> io::Result<()> {
        writeln!(out, "  {}  {label}", self.accent(&format!("[{key}]")))?;
        writeln!(out, "        {}", self.muted(description))
    }
}

/// Treat system-provided strings as data, not terminal control sequences.
fn safe_text(value: &str) -> String {
    value
        .chars()
        .map(|character| if character.is_control() { ' ' } else { character })
        .collect()
}

fn read_choice(input: &mut impl BufRead, out: &mut impl Write, prompt: &str) -> io::Result<Option<String>> {
    write!(out, "  {prompt}")?;
    out.flush()?;
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim().to_string()))
}

fn is_quit(choice: &str) -> bool {
    choice.eq_ignore_ascii_case("q") || choice.eq_ignore_ascii_case("quit")
}

fn engine_status() -> Vec<String> {
    [
        "SHC | Core        | AVAILABLE: CLI, TUI and configuration validation",
        "SDE | Detection   | SIMULATION ONLY: advisory assessment",
        "SRE | Reputation  | DATA MODEL ONLY: no external queries",
        "SPT | Protection  | PLANNED: no real protection operations",
        "SRV | Recovery    | PLANNED: no real recovery operations",
        "SPE | Performance | PASSIVE: hardware and resource observations",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

fn about() -> Vec<String> {
    vec![
        format!("SafeHalt Next {VERSION}"),
        "Experimental Linux endpoint security foundation".into(),
        "License: GPL-3.0-or-later".into(),
        "Project: https://github.com/Vynzaro/SafeHalt".into(),
        "Build: self-contained Rust executable; observation and simulation only".into(),
    ]
}

/// A line-driven TUI that also supports plain text and exits cleanly on EOF.
pub fn run_dashboard(input: &mut impl BufRead, out: &mut impl Write, theme: Theme) -> io::Result<()> {
    let mut notice = None;
    loop {
        theme.menu(out, notice.take())?;
        let Some(choice) = read_choice(input, out, "Select [1-6, Q] > ")? else { break };
        if is_quit(&choice) {
            break;
        }
        let (title, lines) = match choice.as_str() {
            "1" | "01" => ("SYSTEM DIAGNOSTICS", doctor::report_lines()),
            "2" | "02" => ("PERFORMANCE OVERVIEW", performance::report_lines()),
            "3" | "03" => ("ENGINE STATUS", engine_status()),
            "4" | "04" => {
                theme.header(out, "CONFIGURATION VALIDATION", true)?;
                writeln!(out, "  Validate a settings file without applying or writing it.")?;
                let Some(path) = read_choice(input, out, "Configuration path (Enter to return) > ")? else { break };
                if path.is_empty() {
                    continue;
                }
                let lines = match config::Settings::load(&path) {
                    Ok(settings) => settings.report_lines(),
                    Err(error) => vec![format!("Validation failed: {error}")],
                };
                ("CONFIGURATION RESULT", lines)
            }
            "5" | "05" => ("SIMULATED ASSESSMENT", detection::simulation_lines()),
            "6" | "06" => ("ABOUT SAFEHALT", about()),
            _ => {
                notice = Some("Choose one of the displayed menu options.");
                continue;
            }
        };
        theme.report(out, title, &lines, true)?;
        match read_choice(input, out, "Enter to return, Q to quit > ")? {
            Some(choice) if !is_quit(&choice) => {}
            _ => break,
        }
    }
    writeln!(out, "\n  SafeHalt session closed.")
}

pub fn interactive_terminal() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

pub fn launch() -> io::Result<()> {
    if interactive_terminal() && env::var("TERM").is_ok_and(|term| term != "dumb") {
        return crate::tui::launch();
    }
    let theme = Theme::terminal();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    run_dashboard(&mut input, &mut output, theme)
}

/// Direct commands remain suitable for scripts when output is redirected.
pub fn present(title: &str, lines: &[String]) -> io::Result<()> {
    let terminal = io::stdout().is_terminal();
    let theme = Theme::terminal();
    let mut out = io::stdout().lock();
    if terminal {
        theme.report(&mut out, title, lines, false)
    } else {
        for line in lines {
            writeln!(out, "{}", safe_text(line))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn dashboard(input: &[u8]) -> String {
        let mut output = Vec::new();
        run_dashboard(&mut Cursor::new(input), &mut output, Theme::plain(50)).unwrap();
        String::from_utf8(output).unwrap()
    }

    #[test]
    fn navigates_reports_and_returns_to_dashboard() {
        let output = dashboard(b"3\n\n5\n\nq\n");
        assert!(output.contains("ENGINE STATUS"));
        assert!(output.contains("PLANNED: no real protection operations"));
        assert!(output.contains("InsufficientEvidence"));
        assert!(output.matches("DASHBOARD").count() >= 3);
        assert!(output.contains("SafeHalt session closed"));
        assert!(!output.contains('\x1b'));
    }

    #[test]
    fn handles_invalid_choice_and_eof_without_looping() {
        let output = dashboard(b"invalid\n4\n");
        assert!(output.contains("Choose one of the displayed menu options"));
        assert!(output.contains("Configuration path"));
        assert!(output.contains("SafeHalt session closed"));
    }

    #[test]
    fn terminal_text_cannot_insert_escape_characters() {
        assert_eq!(safe_text("example\x1b[2J\nvalue"), "example [2J value");
    }
}
