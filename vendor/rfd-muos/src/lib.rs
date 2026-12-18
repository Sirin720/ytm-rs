use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug)]
pub enum MessageLevel { Info, Warning, Error }

#[derive(Clone, Copy, Debug)]
pub enum MessageButtons { Ok, OkCancel, YesNo }

#[derive(Default)]
pub struct MessageDialog {
    title: String,
    desc: String,
}

impl MessageDialog {
    pub fn new() -> Self { Self::default() }
    pub fn set_level(self, _: MessageLevel) -> Self { self }
    pub fn set_title(mut self, t: impl Into<String>) -> Self { self.title = t.into(); self }
    pub fn set_description(mut self, d: impl Into<String>) -> Self { self.desc = d.into(); self }
    pub fn set_buttons(self, _: MessageButtons) -> Self { self }
    pub fn show(self) {
        eprintln!("[ytm-rs] {}: {}", self.title, self.desc);
    }
}

#[derive(Default)]
pub struct FileDialog;

impl FileDialog {
    pub fn new() -> Self { Self }
    pub fn set_title(self, _: impl Into<String>) -> Self { self }
    pub fn set_directory(self, _: impl AsRef<Path>) -> Self { self }
    pub fn set_file_name(self, _: impl Into<String>) -> Self { self }
    pub fn add_filter(self, _: impl Into<String>, _: &[impl ToString]) -> Self { self }
    pub fn pick_file(self) -> Option<PathBuf> { None }
    pub fn pick_files(self) -> Option<Vec<PathBuf>> { None }
    pub fn pick_folder(self) -> Option<PathBuf> { None }
    pub fn save_file(self) -> Option<PathBuf> { None }
}
