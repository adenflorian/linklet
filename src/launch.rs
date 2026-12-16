use std::io;
use std::process::Command;

use crate::config::{Config, Target};
use crate::url_match;

/// Starts the browser with the link. Only http(s) links are passed on, so a crafted argument
/// can never turn into a browser command-line flag.
pub fn open(config: &Config, target: &Target, url: &str) -> io::Result<()> {
    if url_match::parse_url(url).is_none() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("not an http(s) link: {url}")));
    }

    let mut command = match target {
        Target::Chrome { profile_directory } => {
            let mut command = Command::new(&config.chrome_path);
            command.arg(format!("--profile-directory={profile_directory}"));
            command
        }
        Target::Firefox => Command::new(&config.firefox_path),
    };

    command.arg(url.trim()).spawn().map(|_child| ())
}
