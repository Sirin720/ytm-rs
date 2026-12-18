use std::str::FromStr;

pub mod hotkey {
    use super::*;
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct Modifiers(u32);
    impl Modifiers {
        pub const ALT: Self = Self(1);
        pub const CONTROL: Self = Self(2);
        pub const SHIFT: Self = Self(4);
        pub const SUPER: Self = Self(8);
        pub const META: Self = Self(8);
        pub const fn empty() -> Self { Self(0) }
        pub const fn is_empty(self) -> bool { self.0 == 0 }
        pub const fn contains(self, other: Self) -> bool { (self.0 & other.0) == other.0 }
        pub const fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
        pub const fn intersection(self, other: Self) -> Self { Self(self.0 & other.0) }
        pub const fn intersects(self, other: Self) -> bool { (self.0 & other.0) != 0 }
        pub const fn bits(self) -> u32 { self.0 }
        pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
        pub fn set(&mut self, other: Self, value: bool) { if value { self.0 |= other.0; } else { self.0 &= !other.0; } }
    }
    impl std::ops::BitOr for Modifiers {
        type Output = Self;
        fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
    }
    impl std::ops::BitOrAssign for Modifiers {
        fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
    }
    impl std::ops::BitAnd for Modifiers {
        type Output = Self;
        fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum Code {
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM,
        KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
        F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24,
        Space, Enter, Escape, Tab, Backspace, Delete, Insert, Home, End, PageUp, PageDown,
        ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
        Minus, Equal, BracketLeft, BracketRight, Backslash, Semicolon, Quote, Comma, Period, Slash, Backquote,
        AudioVolumeUp, AudioVolumeDown, AudioVolumeMute, MediaPlayPause, MediaStop, MediaTrackNext, MediaTrackPrevious,
        Other(u32),
    }
    impl FromStr for Code {
        type Err = &'static str;
        fn from_str(_: &str) -> Result<Self, Self::Err> { Err("unsupported") }
    }
    impl std::fmt::Display for Code {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct HotKey {
        pub mods: Modifiers,
        pub key: Code,
        id: u32,
    }
    impl HotKey {
        pub fn new(mods: Option<Modifiers>, key: Code) -> Self {
            Self { mods: mods.unwrap_or(Modifiers::empty()), key, id: 0 }
        }
        pub fn id(&self) -> u32 { self.id }
        pub fn into_string(self) -> String { String::new() }
        pub fn matches(&self, mods: Modifiers, key: Code) -> bool { self.mods == mods && self.key == key }
    }
    impl FromStr for HotKey {
        type Err = &'static str;
        fn from_str(_: &str) -> Result<Self, Self::Err> { Err("unsupported") }
    }
    impl std::fmt::Display for HotKey {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { Ok(()) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotKeyState { Pressed, Released }

#[derive(Clone, Copy, Debug)]
pub struct GlobalHotKeyEvent {
    pub id: u32,
    pub state: HotKeyState,
}
impl GlobalHotKeyEvent {
    pub fn id(&self) -> u32 { self.id }
    pub fn state(&self) -> HotKeyState { self.state }
    pub fn set_event_handler<F: Fn(GlobalHotKeyEvent) + Send + Sync + 'static>(_f: Option<F>) {}
}

#[derive(Debug)]
pub struct Error;
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "no global hotkeys") }
}
impl std::error::Error for Error {}

pub struct GlobalHotKeyManager;
impl GlobalHotKeyManager {
    pub fn new() -> Result<Self, Error> { Err(Error) }
    pub fn register(&self, _: hotkey::HotKey) -> Result<(), Error> { Ok(()) }
    pub fn unregister(&self, _: hotkey::HotKey) -> Result<(), Error> { Ok(()) }
}
