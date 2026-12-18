use std::path::PathBuf;

pub const FLAG: &str = "--turnstile";

pub fn obtain(_profile_dir: PathBuf) -> anyhow::Result<String> {
    anyhow::bail!("turnstile disabled on muOS")
}

pub fn child_main(_profile_dir: PathBuf) {}
