//! Stock glow with vsync on (ytm-rs default pacing), minimal UI.
use suzu_diag::{base_options, run};
fn main() -> eframe::Result<()> {
    let mut options = base_options("stock glow vsync-on");
    options.renderer = eframe::Renderer::Glow;
    options.glow_options = eframe::egui_glow::GlowConfiguration { vsync: true, ..Default::default() };
    run("stock glow vsync-on", options, false)
}
