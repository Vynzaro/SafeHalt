use safehalt_next::{config, detection, doctor, installer, performance, ui};
use std::env;
use std::process::ExitCode;

const HELP: &str = "SafeHalt Next (experimental)\n\
Usage:\n  safehalt-next ui\n  safehalt-next doctor\n  safehalt-next performance status\n\
  safehalt-next config validate <file>\n  safehalt-next test\n\
  safehalt-next --version\nAn interactive terminal opens the dashboard by default.\n\
All commands are read-only or simulated. No elevated privileges required.";

fn run(args: &[String]) -> Result<ExitCode, String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] if ui::interactive_terminal() => ui::launch().map_err(|e| e.to_string())?,
        [] | ["help"] | ["--help"] | ["-h"] => println!("{HELP}"),
        ["ui"] => ui::launch().map_err(|e| e.to_string())?,
        ["install-ui", rest @ ..] => return installer::launch(rest),
        ["--version"] => println!("SafeHalt Next {}", env!("CARGO_PKG_VERSION")),
        ["doctor"] => ui::present("SYSTEM DIAGNOSTICS", &doctor::report_lines()).map_err(|e| e.to_string())?,
        ["performance", "status"] => ui::present("PERFORMANCE OVERVIEW", &performance::report_lines()).map_err(|e| e.to_string())?,
        ["config", "validate", path] => {
            let settings = config::Settings::load(path)?;
            ui::present("CONFIGURATION RESULT", &settings.report_lines()).map_err(|e| e.to_string())?;
        }
        ["test"] => ui::present("SIMULATED ASSESSMENT", &detection::simulation_lines()).map_err(|e| e.to_string())?,
        _ => return Err(format!("Unknown arguments.\n{HELP}")),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("safehalt-next: {error}");
            ExitCode::from(2)
        }
    }
}
