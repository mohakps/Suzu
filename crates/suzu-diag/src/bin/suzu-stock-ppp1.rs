//! Glow, vsync off, pixels_per_point forced to 1.0: renders at logical
//! resolution, DWM upscales. Tests physical-resolution cost.
use suzu_diag::{base_options, run};
fn main() -> eframe::Result<()> {
    let mut options = base_options("stock ppp1 glow vsync-off");
    options.renderer = eframe::Renderer::Glow;
    options.glow_options = eframe::egui_glow::GlowConfiguration { vsync: false, ..Default::default() };
    run("stock ppp1 glow vsync-off", options, true)
}
