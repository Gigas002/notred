use clap::Parser;

use crate::cli::Cli;
use crate::config::FileConfig;
use crate::settings::resolve;

#[test]
fn resolve_from_defaults() {
    let cli = Cli::try_parse_from(["notred"]).unwrap();
    let settings = resolve(&cli, FileConfig::default());
    assert!(settings.socket_path.ends_with("notred.sock"));
}
