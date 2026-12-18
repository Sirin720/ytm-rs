use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site { Google, Spotify }

pub enum Outcome {
    Cookie(String),
    Cancelled,
    Failed(String),
}

pub const FLAG: &str = "--login";
pub const SPOTIFY_FLAG: &str = "--login-spotify";

pub fn spawn(_site: Site, _profile_dir: PathBuf, done: impl FnOnce(Outcome) + Send + 'static) {
    done(Outcome::Failed("WebView login disabled on muOS; copy cookies to data dir".into()));
}

pub fn log_stderr(_window: &'static str, _stderr: impl std::io::Read + Send + 'static) {}
pub fn webkit_env(_cmd: &mut std::process::Command) {}
pub fn child_main(_site: Site, _profile_dir: PathBuf) {}
pub fn forget(_profile_dir: &Path) {}
