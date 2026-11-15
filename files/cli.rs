//! Minimal command-line interface for the Plugin Alliance Maag Eq 4M helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Plugin Alliance Maag Eq 4M v4.9.20 - Windows helper\n\
     \n\
     USAGE:\n\
         plugin-alliance-maag-eq-4m-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Plugin Alliance Maag Eq 4M\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Plugin Alliance Maag Eq 4M and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
