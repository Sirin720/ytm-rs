use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use sdl2::controller::{Axis, Button};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::video::GLProfile;

pub use glow;

const PID_FILE: &str = "/tmp/ytm-rs.pid";
static GL_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn gl_generation() -> u64 {
    GL_GEN.load(Ordering::Relaxed)
}

const HIDDEN_FILE: &str = "/tmp/ytm-rs.hidden";
const QUIT_FILE: &str = "/tmp/ytm-rs.quit";

static WAKE_UI: AtomicBool = AtomicBool::new(false);

extern "C" fn on_sigusr1(_: libc::c_int) {
    WAKE_UI.store(true, Ordering::SeqCst);
}

pub mod egui_glow {
    pub use ::egui_glow::*;
    pub struct GlowConfiguration {
        pub vsync: bool,
        pub enable_webgl2: bool,
    }
    impl Default for GlowConfiguration {
        fn default() -> Self {
            Self { vsync: true, enable_webgl2: false }
        }
    }
}

pub mod egui_wgpu {
    #[derive(Default)]
    pub struct WgpuConfiguration {
        pub surface: SurfaceConfig,
        pub wgpu_setup: WgpuSetup,
    }
    #[derive(Default)]
    pub struct SurfaceConfig;
    impl SurfaceConfig {
        pub const LOW_LATENCY: Self = Self;
    }
    pub enum WgpuSetup {
        CreateNew(WgpuSetupCreateNew),
    }
    impl Default for WgpuSetup {
        fn default() -> Self { Self::CreateNew(WgpuSetupCreateNew) }
    }
    #[derive(Default)]
    pub struct WgpuSetupCreateNew;
    impl WgpuSetupCreateNew {
        pub fn without_display_handle() -> Self { Self }
    }
    pub struct AdapterInfo {
        pub name: String,
        pub backend: &'static str,
        pub driver: String,
        pub driver_info: String,
    }
    pub struct Adapter;
    impl Adapter {
        pub fn get_info(&self) -> AdapterInfo {
            AdapterInfo { name: "none".into(), backend: "none", driver: String::new(), driver_info: String::new() }
        }
    }
    pub struct RenderState { pub adapter: Adapter }
    pub struct ScreenDescriptor;
    pub struct CallbackResources;
    pub struct Callback;
    pub trait CallbackTrait {}
}

#[derive(Debug)]
pub enum Error {
    AppCreation(Box<dyn std::error::Error + Send + Sync>),
    OpenGL(String),
    Glutin(String),
    NoGlutinConfigs(String, String),
    Wgpu(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Error {}

pub type Result<T = (), E = Error> = std::result::Result<T, E>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Renderer {
    #[default]
    Glow,
    Wgpu,
}

#[derive(Default)]
pub struct NativeOptions {
    pub viewport: egui::ViewportBuilder,
    pub renderer: Renderer,
    pub persist_window: bool,
    pub persistence_path: Option<PathBuf>,
    pub multisampling: u16,
    pub depth_buffer: u8,
    pub stencil_buffer: u8,
    pub glow_options: egui_glow::GlowConfiguration,
    pub wgpu_options: egui_wgpu::WgpuConfiguration,
    pub centered: bool,
}

pub trait Storage {
    fn get_string(&self, key: &str) -> Option<String>;
    fn set_string(&mut self, key: &str, value: String);
    fn flush(&mut self);
}

pub fn get_value<T: serde::de::DeserializeOwned>(storage: &dyn Storage, key: &str) -> Option<T> {
    let s = storage.get_string(key)?;
    serde_json::from_str(&s).ok()
}

pub fn set_value<T: serde::Serialize>(storage: &mut dyn Storage, key: &str, value: &T) {
    if let Ok(s) = serde_json::to_string(value) {
        storage.set_string(key, s);
    }
}

pub struct JsonStorage {
    path: Option<PathBuf>,
    map: HashMap<String, String>,
}

impl JsonStorage {
    pub fn load(path: Option<PathBuf>) -> Self {
        let map = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Self { path, map }
    }
}

impl Storage for JsonStorage {
    fn get_string(&self, key: &str) -> Option<String> { self.map.get(key).cloned() }
    fn set_string(&mut self, key: &str, value: String) { self.map.insert(key.to_owned(), value); }
    fn flush(&mut self) {
        if let Some(p) = &self.path {
            if let Some(parent) = p.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(s) = serde_json::to_string(&self.map) {
                let _ = std::fs::write(p, s);
            }
        }
    }
}

pub struct Frame {
    pub storage: JsonStorage,
    pub gl: Option<Arc<glow::Context>>,
}

impl Frame {
    pub fn storage(&self) -> Option<&dyn Storage> { Some(&self.storage) }
    pub fn storage_mut(&mut self) -> Option<&mut dyn Storage> { Some(&mut self.storage) }
    pub fn gl(&self) -> Option<&Arc<glow::Context>> { self.gl.as_ref() }
    pub fn is_web(&self) -> bool { false }
    pub fn set_window_size(&mut self, _: egui::Vec2) {}
}

pub struct CreationContext<'a> {
    pub egui_ctx: egui::Context,
    pub storage: Option<&'a dyn Storage>,
    pub gl: Option<Arc<glow::Context>>,
    pub wgpu_render_state: Option<egui_wgpu::RenderState>,
}

pub trait App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.05, 0.05, 0.05, 1.0]
    }
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut Frame) {}
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame);
    fn raw_input_hook(&mut self, _ctx: &egui::Context, _raw_input: &mut egui::RawInput) {}
    fn persist_egui_memory(&self) -> bool { true }
    fn auto_save_interval(&self) -> Duration { Duration::from_secs(30) }
    fn save(&mut self, _storage: &mut dyn Storage) {}
    fn on_exit(&mut self, _gl: Option<&glow::Context>) {}
}

pub type AppCreator<'app> = Box<
    dyn FnOnce(&CreationContext<'_>) -> std::result::Result<Box<dyn App + 'app>, Box<dyn std::error::Error + Send + Sync>> + 'app,
>;

fn key_event(key: egui::Key, pressed: bool) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn wheel_event(dx: f32, dy: f32) -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(dx, dy),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    }
}

fn axis_norm(v: i16) -> f32 {
    let f = v as f32 / 32767.0;
    if f.abs() < 0.22 { 0.0 } else { (f.abs() - 0.22) / 0.78 * f.signum() }
}

const OSK_ROWS: &[&[&str]] = &[
    &["1","2","3","4","5","6","7","8","9","0","SIL"],
    &["q","w","e","r","t","y","u","i","o","p"],
    &["a","s","d","f","g","h","j","k","l"],
    &["z","x","c","v","b","n","m","BOSLUK"],
    &["-",".","'","ARA","KAPAT"],
];

fn osk_rect(screen: egui::Vec2) -> egui::Rect {
    let h = (screen.y * 0.44).clamp(170.0, 230.0);
    egui::Rect::from_min_max(egui::pos2(12.0, screen.y - h - 10.0), egui::pos2(screen.x - 12.0, screen.y - 10.0))
}

fn osk_hit(screen: egui::Vec2, cursor: egui::Pos2) -> Option<&'static str> {
    let panel = osk_rect(screen).shrink(6.0);
    if !panel.contains(cursor) { return None; }
    let row_h = panel.height() / OSK_ROWS.len() as f32;
    let r = ((cursor.y - panel.top()) / row_h).floor() as usize;
    let row = OSK_ROWS.get(r)?;
    let total_w: f32 = row.iter().map(|k| match *k { "BOSLUK" => 2.6, "ARA" | "KAPAT" | "SIL" => 1.8, _ => 1.0 }).sum();
    let mut x = panel.left();
    for &k in *row {
        let w = panel.width() * (match k { "BOSLUK" => 2.6, "ARA" | "KAPAT" | "SIL" => 1.8, _ => 1.0 } / total_w);
        if cursor.x >= x && cursor.x <= x + w {
            return Some(k);
        }
        x += w;
    }
    None
}

fn draw_osk(ctx: &egui::Context, screen: egui::Vec2, cursor: egui::Pos2) {
    let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("muos_osk"));
    let painter = ctx.layer_painter(layer);
    let outer = osk_rect(screen);
    painter.rect_filled(outer, egui::CornerRadius::same(10), egui::Color32::from_rgba_unmultiplied(16, 16, 20, 240));
    painter.rect_stroke(outer, egui::CornerRadius::same(10), egui::Stroke::new(1.5, egui::Color32::from_rgb(255, 65, 85)), egui::StrokeKind::Inside);

    let panel = outer.shrink(6.0);
    let row_h = panel.height() / OSK_ROWS.len() as f32;
    for (ri, row) in OSK_ROWS.iter().enumerate() {
        let total_w: f32 = row.iter().map(|k| match *k { "BOSLUK" => 2.6, "ARA" | "KAPAT" | "SIL" => 1.8, _ => 1.0 }).sum();
        let mut x = panel.left();
        let y = panel.top() + ri as f32 * row_h;
        for &k in *row {
            let w = panel.width() * (match k { "BOSLUK" => 2.6, "ARA" | "KAPAT" | "SIL" => 1.8, _ => 1.0 } / total_w);
            let rect = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(w, row_h)).shrink(2.5);
            let hovered = rect.contains(cursor);
            let bg = if hovered {
                egui::Color32::from_rgb(255, 65, 85)
            } else if k == "ARA" {
                egui::Color32::from_rgb(50, 95, 65)
            } else if k == "KAPAT" || k == "SIL" {
                egui::Color32::from_rgb(70, 42, 46)
            } else {
                egui::Color32::from_rgb(42, 42, 50)
            };
            painter.rect_filled(rect, egui::CornerRadius::same(6), bg);
            let label = match k {
                "BOSLUK" => "SPACE",
                "SIL" => "⌫",
                "ARA" => "SEARCH ↵",
                "KAPAT" => "CLOSE",
                _ => k,
            };
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(14.0), egui::Color32::WHITE);
            x += w;
        }
    }
}


static LOGIN_PROMPT: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);
static LOGIN_CANCEL: AtomicBool = AtomicBool::new(false);

pub fn set_login_prompt(prompt: Option<(String, String)>) {
    if prompt.is_some() {
        LOGIN_CANCEL.store(false, Ordering::SeqCst);
    }
    if let Ok(mut g) = LOGIN_PROMPT.lock() {
        *g = prompt;
    }
}

pub fn take_login_cancel() -> bool {
    LOGIN_CANCEL.swap(false, Ordering::SeqCst)
}

fn has_login_prompt() -> bool {
    LOGIN_PROMPT.lock().ok().is_some_and(|g| g.is_some())
}

fn draw_login_prompt(ctx: &egui::Context, screen: egui::Vec2) {
    let prompt = match LOGIN_PROMPT.lock().ok().and_then(|g| g.clone()) {
        Some(p) => p,
        None => return,
    };
    let (title, url) = prompt;
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("muos_login_prompt"));
    let painter = ctx.layer_painter(layer);
    let full = egui::Rect::from_min_size(egui::Pos2::ZERO, screen);
    painter.rect_filled(full, egui::CornerRadius::ZERO, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 175));

    let w = (screen.x - 48.0).min(540.0);
    let h = 216.0;
    let card = egui::Rect::from_center_size(full.center(), egui::vec2(w, h));
    painter.rect_filled(card, egui::CornerRadius::same(16), egui::Color32::from_rgb(20, 20, 26));
    painter.rect_stroke(card, egui::CornerRadius::same(16), egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 65, 85)), egui::StrokeKind::Inside);

    let cx = card.center().x;
    painter.text(egui::pos2(cx, card.top() + 34.0), egui::Align2::CENTER_CENTER, title, egui::FontId::proportional(20.0), egui::Color32::WHITE);
    painter.text(egui::pos2(cx, card.top() + 68.0), egui::Align2::CENTER_CENTER, "Open this URL on your phone or PC browser:", egui::FontId::proportional(13.5), egui::Color32::from_rgb(190, 190, 205));
    let url_box = egui::Rect::from_center_size(egui::pos2(cx, card.top() + 112.0), egui::vec2(w - 44.0, 44.0));
    painter.rect_filled(url_box, egui::CornerRadius::same(10), egui::Color32::from_rgb(34, 34, 44));
    painter.text(url_box.center(), egui::Align2::CENTER_CENTER, url, egui::FontId::proportional(22.0), egui::Color32::from_rgb(255, 90, 110));
    painter.text(egui::pos2(cx, card.top() + 154.0), egui::Align2::CENTER_CENTER, "Select cookies.txt, or paste cURL / Cookie header to sign in.", egui::FontId::proportional(12.5), egui::Color32::from_rgb(180, 180, 195));
    painter.text(egui::pos2(cx, card.top() + 186.0), egui::Align2::CENTER_CENTER, "[B] Cancel", egui::FontId::proportional(14.0), egui::Color32::from_rgb(235, 235, 245));
}

fn draw_cursor(ctx: &egui::Context, pos: egui::Pos2, pressed: bool) {
    let layer = egui::LayerId::new(egui::Order::Debug, egui::Id::unique("muos_cursor"));
    let painter = ctx.layer_painter(layer);
    let r = if pressed { 6.0 } else { 8.0 };
    let fill = if pressed {
        egui::Color32::from_rgba_unmultiplied(255, 65, 85, 235)
    } else {
        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 220)
    };
    painter.circle_filled(pos, r, fill);
    painter.circle_stroke(pos, r, egui::Stroke::new(2.0, egui::Color32::from_rgb(12, 12, 16)));
    painter.circle_filled(pos, 2.0, egui::Color32::from_rgb(255, 65, 85));
}

struct Display {
    sdl: sdl2::Sdl,
    video: sdl2::VideoSubsystem,
    gc_sys: Option<sdl2::GameControllerSubsystem>,
    controller: Option<sdl2::controller::GameController>,
    _joystick: Option<sdl2::joystick::Joystick>,
    window: sdl2::video::Window,
    _gl_ctx: sdl2::video::GLContext,
    gl: Arc<glow::Context>,
    painter: ::egui_glow::Painter,
    events: sdl2::EventPump,
}

fn open_display(app_name: &str, vsync: bool) -> Result<Display> {
    sdl2::hint::set("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1");
    let sdl = sdl2::init().map_err(Error::OpenGL)?;
    let video = sdl.video().map_err(Error::OpenGL)?;
    let gc_sys = sdl.game_controller().ok();
    if let (Some(gc), Ok(mapping)) = (gc_sys.as_ref(), std::env::var("SDL_GAMECONTROLLERCONFIG")) {
        for line in mapping.lines() {
            if !line.trim().is_empty() {
                let _ = gc.add_mapping(line.trim());
            }
        }
    }
    let controller = gc_sys.as_ref().and_then(|gc| {
        let n = gc.num_joysticks().ok()?;
        (0..n).find_map(|i| {
            if gc.is_game_controller(i) {
                let c = gc.open(i).ok()?;
                eprintln!("[muos-sdl] GameController {i}: {}", c.name());
                Some(c)
            } else {
                None
            }
        })
    });
    let joy_sys = if controller.is_none() { sdl.joystick().ok() } else { None };
    let joystick = joy_sys.as_ref().and_then(|js| {
        let n = js.num_joysticks().ok()?;
        (0..n).find_map(|i| js.open(i).ok())
    });

    let gl_attr = video.gl_attr();
    gl_attr.set_context_profile(GLProfile::GLES);
    gl_attr.set_context_version(3, 0);
    gl_attr.set_double_buffer(true);

    let mode = video.current_display_mode(0).ok();
    let (win_w, win_h) = mode.map(|m| (m.w as u32, m.h as u32)).unwrap_or((640, 480));
    let window = video
        .window(app_name, win_w, win_h)
        .opengl()
        .position_centered()
        .fullscreen()
        .build()
        .map_err(|e| Error::OpenGL(e.to_string()))?;

    let gl_ctx = window.gl_create_context().map_err(Error::OpenGL)?;
    window.gl_make_current(&gl_ctx).map_err(Error::OpenGL)?;
    let _ = video.gl_set_swap_interval(if vsync { 1 } else { 0 });

    let gl = unsafe {
        Arc::new(glow::Context::from_loader_function(|s| {
            video.gl_get_proc_address(s) as *const _
        }))
    };
    let painter = ::egui_glow::Painter::new(gl.clone(), "", None, true)
        .map_err(|e| Error::OpenGL(format!("{e:?}")))?;
    let events = sdl.event_pump().map_err(Error::OpenGL)?;

    Ok(Display { sdl, video, gc_sys, controller, _joystick: joystick, window, _gl_ctx: gl_ctx, gl, painter, events })
}


struct SavedTexture {
    image: egui::ColorImage,
    options: egui::TextureOptions,
}

fn record_texture_deltas(
    saved: &mut std::collections::HashMap<egui::TextureId, SavedTexture>,
    delta: &egui::TexturesDelta,
) {
    for (tex_id, deltas) in &delta.set {
        for d in deltas {
            let egui::ImageData::Color(ref img) = d.image;
            match d.pos {
                None => {
                    saved.insert(
                        *tex_id,
                        SavedTexture {
                            image: (**img).clone(),
                            options: d.options,
                        },
                    );
                }
                Some([ox, oy]) => {
                    if let Some(entry) = saved.get_mut(tex_id) {
                        entry.options = d.options;
                        let dst_w = entry.image.size[0];
                        let dst_h = entry.image.size[1];
                        let src_w = img.size[0];
                        let src_h = img.size[1];
                        for y in 0..src_h {
                            let dy = oy + y;
                            if dy >= dst_h {
                                break;
                            }
                            let copy_w = src_w.min(dst_w.saturating_sub(ox));
                            if copy_w == 0 {
                                break;
                            }
                            let src_start = y * src_w;
                            let dst_start = dy * dst_w + ox;
                            entry.image.pixels[dst_start..dst_start + copy_w]
                                .copy_from_slice(&img.pixels[src_start..src_start + copy_w]);
                        }
                    }
                }
            }
        }
    }
    for tex_id in &delta.free {
        saved.remove(tex_id);
    }
}

fn restore_all_textures(
    painter: &mut ::egui_glow::Painter,
    saved: &std::collections::HashMap<egui::TextureId, SavedTexture>,
) {
    for (&tex_id, entry) in saved {
        let delta = egui::epaint::ImageDelta {
            image: egui::ImageData::Color(std::sync::Arc::new(entry.image.clone())),
            options: entry.options,
            pos: None,
        };
        painter.set_texture(tex_id, &delta);
    }
}

pub fn run_native(app_name: &str, options: NativeOptions, app_creator: AppCreator<'_>) -> Result<()> {
    unsafe {
        libc::signal(libc::SIGUSR1, on_sigusr1 as *const () as usize);
    }
    let _ = std::fs::write(PID_FILE, std::process::id().to_string());
    let _ = std::fs::remove_file(HIDDEN_FILE);
    let _ = std::fs::remove_file(QUIT_FILE);

    let vsync = options.glow_options.vsync;
    let mut disp = Some(open_display(app_name, vsync)?);
    let ctx = egui::Context::default();
    let storage = JsonStorage::load(options.persistence_path.clone());

    let mut app = {
        let cc = CreationContext {
            egui_ctx: ctx.clone(),
            storage: Some(&storage),
            gl: disp.as_ref().map(|d| d.gl.clone()),
            wgpu_render_state: None,
        };
        app_creator(&cc).map_err(Error::AppCreation)?
    };

    let mut frame = Frame { storage, gl: disp.as_ref().map(|d| d.gl.clone()) };
    let start = Instant::now();
    let mut last_frame = Instant::now();
    let mut last_save = Instant::now();
    let env_scale: Option<f32> = std::env::var("YTM_SCALE").ok().and_then(|s| s.parse().ok());
    let mut cursor = egui::pos2(380.0, 285.0);
    let mut saved_textures: std::collections::HashMap<egui::TextureId, SavedTexture> = std::collections::HashMap::new();

    let mut lx = 0.0f32;
    let mut ly = 0.0f32;
    let mut rx = 0.0f32;
    let mut ry = 0.0f32;
    let mut dpad_up = false;
    let mut dpad_down = false;
    let mut dpad_left = false;
    let mut dpad_right = false;
    let mut l1_held = false;
    let mut r1_held = false;
    let mut start_held = false;
    let mut select_held = false;
    let mut a_held = false;
    let mut osk_open = false;

    'main: loop {
        if Path::new(QUIT_FILE).exists() {
            eprintln!("[muos-sdl] quit requested");
            break 'main;
        }

        // Headless / arka plan modu
        if disp.is_none() {
            if WAKE_UI.swap(false, Ordering::SeqCst) {
                eprintln!("[muos-sdl] SIGUSR1 received -> reopening UI");
                let _ = std::fs::remove_file(HIDDEN_FILE);
                match open_display(app_name, vsync) {
                    Ok(mut d) => {
                        GL_GEN.fetch_add(1, Ordering::Relaxed);
                        restore_all_textures(&mut d.painter, &saved_textures);
                        frame.gl = Some(d.gl.clone());
                        disp = Some(d);
                        lx = 0.0; ly = 0.0; rx = 0.0; ry = 0.0;
                        dpad_up = false; dpad_down = false; dpad_left = false; dpad_right = false;
                        l1_held = false; r1_held = false; start_held = false; select_held = false; a_held = false;
                        last_frame = Instant::now();
                        continue;
                    }
                    Err(e) => {
                        eprintln!("[muos-sdl] reopen failed: {e}");
                    }
                }
            }
            app.logic(&ctx, &mut frame);
            if last_save.elapsed().as_secs() >= 30 {
                app.save(&mut frame.storage);
                frame.storage.flush();
                last_save = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }

        let d = disp.as_mut().unwrap();
        let now = Instant::now();
        let dt = now.duration_since(last_frame).as_secs_f32().clamp(0.001, 0.05);
        last_frame = now;

        let (dw, dh) = d.window.drawable_size();
        let ppp = env_scale.unwrap_or_else(|| (dw as f32 / 760.0).clamp(0.75, 1.0));
        let screen = egui::vec2(dw as f32 / ppp, dh as f32 / ppp);
        let mut want_hide = false;

        let mut egui_events = Vec::new();
        for ev in d.events.poll_iter() {
            match ev {
                Event::Quit { .. } => break 'main,
                Event::ControllerDeviceAdded { which, .. } => {
                    if d.controller.is_none() {
                        if let Some(gc) = d.gc_sys.as_ref() {
                            if let Ok(c) = gc.open(which) {
                                d.controller = Some(c);
                            }
                        }
                    }
                }
                Event::ControllerAxisMotion { axis, value, .. } => match axis {
                    Axis::LeftX => lx = axis_norm(value),
                    Axis::LeftY => ly = axis_norm(value),
                    Axis::RightX => rx = axis_norm(value),
                    Axis::RightY => ry = axis_norm(value),
                    _ => {}
                },
                Event::ControllerButtonDown { button, .. } => match button {
                    Button::Start => {
                        start_held = true;
                        if select_held { break 'main; }
                        egui_events.push(key_event(egui::Key::Enter, true));
                    }
                    Button::Back => {
                        select_held = true;
                        if start_held { break 'main; }
                    }
                    Button::DPadUp => dpad_up = true,
                    Button::DPadDown => dpad_down = true,
                    Button::DPadLeft => dpad_left = true,
                    Button::DPadRight => dpad_right = true,
                    Button::LeftShoulder => l1_held = true,
                    Button::RightShoulder => r1_held = true,
                    Button::A => {
                        a_held = true;
                        if osk_open {
                            if let Some(k) = osk_hit(screen, cursor) {
                                match k {
                                    "SIL" => {
                                        egui_events.push(key_event(egui::Key::Backspace, true));
                                        egui_events.push(key_event(egui::Key::Backspace, false));
                                    }
                                    "BOSLUK" => egui_events.push(egui::Event::Text(" ".to_owned())),
                                    "ARA" => {
                                        egui_events.push(key_event(egui::Key::Enter, true));
                                        egui_events.push(key_event(egui::Key::Enter, false));
                                        osk_open = false;
                                    }
                                    "KAPAT" => osk_open = false,
                                    ch => egui_events.push(egui::Event::Text(ch.to_lowercase())),
                                }
                                continue;
                            }
                        }
                        egui_events.push(egui::Event::PointerMoved(cursor));
                        egui_events.push(egui::Event::PointerButton {
                            pos: cursor,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                    Button::B => {
                        if select_held {
                            want_hide = true;
                        } else if has_login_prompt() {
                            LOGIN_CANCEL.store(true, Ordering::SeqCst);
                            set_login_prompt(None);
                        } else if osk_open {
                            osk_open = false;
                        } else {
                            egui_events.push(key_event(egui::Key::Escape, true));
                        }
                    }
                    Button::X => egui_events.push(key_event(egui::Key::Space, true)),
                    Button::Y => osk_open = !osk_open,
                    Button::RightStick => {
                        egui_events.push(egui::Event::PointerMoved(cursor));
                        egui_events.push(egui::Event::PointerButton {
                            pos: cursor,
                            button: egui::PointerButton::Secondary,
                            pressed: true,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                    _ => {}
                },
                Event::ControllerButtonUp { button, .. } => match button {
                    Button::Start => {
                        start_held = false;
                        egui_events.push(key_event(egui::Key::Enter, false));
                    }
                    Button::Back => select_held = false,
                    Button::DPadUp => dpad_up = false,
                    Button::DPadDown => dpad_down = false,
                    Button::DPadLeft => dpad_left = false,
                    Button::DPadRight => dpad_right = false,
                    Button::LeftShoulder => l1_held = false,
                    Button::RightShoulder => r1_held = false,
                    Button::A => {
                        a_held = false;
                        if !osk_open {
                            egui_events.push(egui::Event::PointerButton {
                                pos: cursor,
                                button: egui::PointerButton::Primary,
                                pressed: false,
                                modifiers: egui::Modifiers::NONE,
                            });
                        }
                    }
                    Button::B => egui_events.push(key_event(egui::Key::Escape, false)),
                    Button::X => egui_events.push(key_event(egui::Key::Space, false)),
                    Button::RightStick => {
                        egui_events.push(egui::Event::PointerButton {
                            pos: cursor,
                            button: egui::PointerButton::Secondary,
                            pressed: false,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                    _ => {}
                },
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    egui_events.push(key_event(egui::Key::Escape, true));
                }
                Event::KeyUp { keycode: Some(Keycode::Escape), .. } => {
                    egui_events.push(key_event(egui::Key::Escape, false));
                }
                _ => {}
            }
        }

        if want_hide {
            eprintln!("[muos-sdl] Select+B -> entering background mode");
            app.save(&mut frame.storage);
            frame.storage.flush();
            let mut old = disp.take().unwrap();
            old.painter.destroy();
            frame.gl = None;
            drop(old);
            let _ = std::fs::write(HIDDEN_FILE, "1");
            continue;
        }

        let mut mx = lx;
        let mut my = ly;
        if dpad_left { mx -= 0.85; }
        if dpad_right { mx += 0.85; }
        if dpad_up { my -= 0.85; }
        if dpad_down { my += 0.85; }
        let mx = mx.clamp(-1.0, 1.0);
        let my = my.clamp(-1.0, 1.0);

        if mx != 0.0 || my != 0.0 {
            let speed = 380.0;
            cursor.x = (cursor.x + mx * speed * dt).clamp(0.0, screen.x);
            cursor.y = (cursor.y + my * speed * dt).clamp(0.0, screen.y);
            if !osk_open {
                egui_events.push(egui::Event::PointerMoved(cursor));
            }
        }

        let sx = -rx * 420.0 * dt;
        let mut sy = -ry * 420.0 * dt;
        if l1_held { sy += 420.0 * dt; }
        if r1_held { sy -= 420.0 * dt; }
        if (sx.abs() > 0.1 || sy.abs() > 0.1) && !osk_open {
            egui_events.push(wheel_event(sx, sy));
        }

        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)),
            time: Some(start.elapsed().as_secs_f64()),
            events: egui_events,
            focused: true,
            ..Default::default()
        };

        ctx.set_pixels_per_point(ppp);
        app.logic(&ctx, &mut frame);

        let mut full_output = ctx.run_ui(raw_input, |ui| {
            app.ui(ui, &mut frame);
            if osk_open {
                draw_osk(ui.ctx(), screen, cursor);
            }
            draw_login_prompt(ui.ctx(), screen);
            draw_cursor(ui.ctx(), cursor, a_held);
        });

        record_texture_deltas(&mut saved_textures, &full_output.textures_delta);

        let cc = app.clear_color(&ctx.global_style().visuals);
        let primitives = ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
        unsafe {
            use glow::HasContext;
            d.gl.viewport(0, 0, dw as i32, dh as i32);
            d.gl.clear_color(cc[0], cc[1], cc[2], cc[3]);
            d.gl.clear(glow::COLOR_BUFFER_BIT);
        }
        d.painter.paint_and_update_textures(
            [dw, dh],
            full_output.pixels_per_point,
            &primitives,
            &mut full_output.textures_delta,
        );
        d.window.gl_swap_window();

        if last_save.elapsed().as_secs() >= 30 {
            app.save(&mut frame.storage);
            frame.storage.flush();
            last_save = Instant::now();
        }
    }

    app.save(&mut frame.storage);
    frame.storage.flush();
    if let Some(mut d) = disp.take() {
        app.on_exit(Some(&d.gl));
        d.painter.destroy();
    } else {
        app.on_exit(None);
    }
    let _ = std::fs::remove_file(PID_FILE);
    let _ = std::fs::remove_file(HIDDEN_FILE);
    let _ = std::fs::remove_file(QUIT_FILE);
    Ok(())
}
