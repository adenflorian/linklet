// No console window when Windows launches us for a clicked link.
#![windows_subsystem = "windows"]

mod config;
mod debug_window;
mod default_browser;
mod last_link;
mod launch;
mod paths;
mod routing_report;
mod rule_editor;
mod tray;
mod tray_icon_art;
mod url_match;
mod win32;

use config::Config;

const USAGE: &str = "Usage:\n  linklet <url>          open a link with the matching browser\n  linklet --tray         run the tray icon\n  linklet --debug        show each clicked link, where it went and why\n  linklet --test <url>   print which browser a link would open in";

fn main() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();

    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] | ["--tray"] => tray::run(),
        ["--debug"] => debug_window::run(),
        ["--test", url] => print_decision(url),
        [url] if !url.starts_with('-') => route(url),
        _ => win32::show_error(USAGE),
    }
}

/// Opens one clicked link in the browser its rules pick.
fn route(url: &str) {
    let (config, rules_problem) = load_config_or_warn();
    let decision = config.decide(url);

    last_link::save(url);
    let launch_result = launch::open(&config, &decision.target, url);

    let mut details = routing_report::explain(url, &decision);
    if let Some(problem) = rules_problem {
        details.push(format!("the rules file has a problem, so it used the built-in defaults: {problem}"));
    }
    if let Err(error) = &launch_result {
        details.push(format!("couldn't start the browser: {error}"));
    }
    debug_window::report(url, &details);

    if let Err(error) = launch_result {
        win32::show_error(&format!("Couldn't open the link in {}:\n{error}", decision.label));
    }
}

/// `--test` mode: shows the routing decision without opening anything.
fn print_decision(url: &str) {
    win32::attach_parent_console();

    let (config, _) = load_config_or_warn();
    let decision = config.decide(url);
    println!("{url}");
    for line in routing_report::explain(url, &decision) {
        println!("  {line}");
    }
}

/// A broken rules file must not stop links from opening, so fall back to defaults.
fn load_config_or_warn() -> (Config, Option<String>) {
    let rules_path = paths::rules_file();
    match config::load(&rules_path) {
        Ok(config) => (config, None),
        Err(error) => {
            win32::show_error(&format!(
                "Problem with {}:\n{error}\n\nOpening links in the fallback browser for now.",
                rules_path.display()
            ));
            (Config::defaults(), Some(error))
        }
    }
}
