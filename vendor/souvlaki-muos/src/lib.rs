use std::ffi::c_void;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeekDirection { Forward, Backward }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopStatus { None, Track, Playlist }

#[derive(Clone, Debug, PartialEq)]
pub enum MediaControlEvent {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    Seek(SeekDirection),
    SeekBy(SeekDirection, Duration),
    SetPosition(MediaPosition),
    SetVolume(f64),
    SetShuffle(bool),
    SetLoopStatus(LoopStatus),
    OpenUri(String),
    Raise,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaPosition(pub Duration);

#[derive(Clone, Debug, Default)]
pub struct MediaMetadata<'a> {
    pub title: Option<&'a str>,
    pub album: Option<&'a str>,
    pub artist: Option<&'a str>,
    pub cover_url: Option<&'a str>,
    pub duration: Option<Duration>,
}

#[derive(Clone, Debug)]
pub enum MediaPlayback {
    Stopped,
    Paused { progress: Option<MediaPosition> },
    Playing { progress: Option<MediaPosition> },
}

#[derive(Clone, Debug, Default)]
pub struct PlatformConfig<'a> {
    pub dbus_name: &'a str,
    pub display_name: &'a str,
    pub hwnd: Option<*mut c_void>,
    pub desktop_entry: Option<&'a str>,
}

#[derive(Debug)]
pub struct Error;
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "no media controls") }
}
impl std::error::Error for Error {}

// muOS-Keys evdev codes (RG35XX H, /dev/input/event1)
const EV_KEY: u16 = 1;
const CODE_X: u16 = 307;      // x:b6
const CODE_L1: u16 = 308;     // leftshoulder:b7
const CODE_R1: u16 = 309;     // rightshoulder:b8
const CODE_SELECT: u16 = 310; // back:b9
const CODE_START: u16 = 311;  // start:b10

static EVDEV_STARTED: AtomicBool = AtomicBool::new(false);

fn find_muos_keys() -> String {
    if let Ok(entries) = std::fs::read_dir("/sys/class/input") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("event") { continue; }
            if let Ok(dev_name) = std::fs::read_to_string(entry.path().join("device/name")) {
                if dev_name.trim() == "muOS-Keys" {
                    return format!("/dev/input/{name}");
                }
            }
        }
    }
    "/dev/input/event1".to_owned()
}

pub struct MediaControls;
impl MediaControls {
    pub fn new(_: PlatformConfig<'_>) -> Result<Self, Error> { Ok(Self) }

    pub fn attach<F: Fn(MediaControlEvent) + Send + 'static>(&mut self, cb: F) -> Result<(), Error> {
        if EVDEV_STARTED.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let _ = std::thread::Builder::new()
            .name("muos-evdev".into())
            .spawn(move || {
                let path = find_muos_keys();
                let mut select_held = false;
                let mut start_held = false;
                // struct input_event on 64-bit Linux: 16B timeval + 2B type + 2B code + 4B value = 24B
                let mut buf = [0u8; 24];
                loop {
                    let Ok(mut file) = std::fs::File::open(&path) else {
                        std::thread::sleep(Duration::from_secs(1));
                        continue;
                    };
                    eprintln!("[muos-evdev] listening (non-grab) on {path}");
                    loop {
                        if file.read_exact(&mut buf).is_err() {
                            std::thread::sleep(Duration::from_millis(500));
                            break;
                        }
                        let ev_type = u16::from_ne_bytes([buf[16], buf[17]]);
                        let code = u16::from_ne_bytes([buf[18], buf[19]]);
                        let value = i32::from_ne_bytes([buf[20], buf[21], buf[22], buf[23]]);
                        if ev_type != EV_KEY || value == 2 { continue; }
                        let pressed = value == 1;
                        match code {
                            CODE_SELECT => {
                                select_held = pressed;
                                if pressed && start_held && Path::new("/tmp/ytm-rs.hidden").exists() {
                                    let _ = std::fs::write("/tmp/ytm-rs.quit", "1");
                                    cb(MediaControlEvent::Quit);
                                }
                            }
                            CODE_START => {
                                start_held = pressed;
                                if pressed && select_held && Path::new("/tmp/ytm-rs.hidden").exists() {
                                    let _ = std::fs::write("/tmp/ytm-rs.quit", "1");
                                    cb(MediaControlEvent::Quit);
                                }
                            }
                            CODE_R1 if pressed && select_held && Path::new("/tmp/ytm-rs.hidden").exists() => {
                                eprintln!("[muos-evdev] Next");
                                cb(MediaControlEvent::Next);
                            }
                            CODE_L1 if pressed && select_held && Path::new("/tmp/ytm-rs.hidden").exists() => {
                                eprintln!("[muos-evdev] Previous");
                                cb(MediaControlEvent::Previous);
                            }
                            CODE_X if pressed && select_held && Path::new("/tmp/ytm-rs.hidden").exists() => {
                                eprintln!("[muos-evdev] Toggle");
                                cb(MediaControlEvent::Toggle);
                            }
                            _ => {}
                        }
                    }
                }
            });
        Ok(())
    }

    pub fn detach(&mut self) -> Result<(), Error> { Ok(()) }
    pub fn set_metadata(&mut self, _: MediaMetadata<'_>) -> Result<(), Error> { Ok(()) }
    pub fn set_playback(&mut self, _: MediaPlayback) -> Result<(), Error> { Ok(()) }
    pub fn set_volume(&mut self, _: f64) -> Result<(), Error> { Ok(()) }
    pub fn set_shuffle(&mut self, _: bool) -> Result<(), Error> { Ok(()) }
    pub fn set_loop_status(&mut self, _: LoopStatus) -> Result<(), Error> { Ok(()) }
    pub fn set_has_next(&mut self, _: bool) -> Result<(), Error> { Ok(()) }
    pub fn set_has_previous(&mut self, _: bool) -> Result<(), Error> { Ok(()) }
    pub fn seeked(&mut self, _: Duration) -> Result<(), Error> { Ok(()) }
}
