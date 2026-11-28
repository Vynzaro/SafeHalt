use safehalt_next::{config, detection, doctor, performance, reputation};
use std::env;
use std::process::ExitCode;

const HELP: &str = "SafeHalt Next (experimental)\n\
Usage:\n  safehalt-next doctor\n  safehalt-next performance status\n\
  safehalt-next config validate <file>\n  safehalt-next test\n\
  safehalt-next --version\nAll commands are read-only or simulated. No elevated privileges required.";

fn run(args: &[String]) -> Result<(), String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["help"] | ["--help"] | ["-h"] => println!("{HELP}"),
        ["--version"] => println!("SafeHalt Next {}", env!("CARGO_PKG_VERSION")),
        ["doctor"] => doctor::report(),
        ["performance", "status"] => performance::report(),
        ["config", "validate", path] => {
            let settings = config::Settings::load(path)?;
            settings.report();
        }
        ["test"] => {
            println!("Synthetic assessment only; no system changes.");
            for (label, observation, reputation) in [
                (
                    "resource usage alone",
                    detection::Observation::ResourceAnomaly,
                    reputation::Verdict::Unknown,
                ),
                (
                    "pattern match with unavailable reputation",
                    detection::Observation::SuspiciousPattern,
                    reputation::Verdict::Unavailable,
                ),
                (
                    "known malicious reputation",
                    detection::Observation::SuspiciousPattern,
                    reputation::Verdict::KnownMalicious,
                ),
            ] {
                let assessment = detection::assess(observation, reputation);
                println!("{label}: {assessment:?}");
            }
        }
        _ => return Err(format!("Unknown arguments.\n{HELP}")),
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("safehalt-next: {error}");
            ExitCode::from(2)
        }
    }
}
