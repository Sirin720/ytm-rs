use std::time::Duration;

pub enum Cmd {
    Click,
    Toggle,
    PlayPause,
    Next,
    Prev,
    Recognize,
    Quit,
}

#[derive(Debug)]
pub struct Unsupported(pub String);
impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.0) }
}
impl std::error::Error for Unsupported {}

pub struct Tray;
impl Tray {
    pub fn new(_icon: &crate::appicon::Variant, _wake: impl Fn() + Send + Sync + 'static) -> anyhow::Result<Self> {
        Err(Unsupported("tray disabled on muOS".into()).into())
    }
    pub fn set_shown(&mut self, _: bool) {}
    pub fn set_now(&mut self, _: Option<(&str, &str)>, _: bool) {}
}

pub fn double_click_time() -> Duration { Duration::from_millis(400) }
pub fn take() -> Vec<Cmd> { Vec::new() }
pub fn interacting() -> bool { false }
pub fn finish_interaction() {}
