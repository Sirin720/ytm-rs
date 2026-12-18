use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
    OpenGl,
    Wgpu,
}

pub fn retry() -> Option<Renderer> { None }
pub fn retry_args(args: impl Iterator<Item = std::ffi::OsString>, _: Renderer) -> Vec<String> {
    args.skip(1).map(|s| s.to_string_lossy().into_owned()).collect()
}
pub fn init(_: &Path) -> Renderer { Renderer::OpenGl }
pub fn active() -> Renderer { Renderer::OpenGl }
pub fn load(_: &Path) -> Renderer { Renderer::OpenGl }
pub fn save(_: &Path, _: Renderer) -> std::io::Result<()> { Ok(()) }
pub fn api_name() -> &'static str { "GLES" }
pub fn wgpu_options() -> eframe::egui_wgpu::WgpuConfiguration { Default::default() }
pub fn available() -> bool { false }
