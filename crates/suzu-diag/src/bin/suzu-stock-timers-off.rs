//! Stock glow vsync off, dispatch_timers_before_paint off. That option is
//! new in eframe 0.38 (default on); ytm-rs on 0.37 does not have it.
use suzu_diag::{base_options, run};
fn main() -> eframe::Result<()> {
    let mut options = base_options("stock glow timers-off");
    options.renderer = eframe::Renderer::Glow;
    options.dispatch_timers_before_paint = false;
    options.glow_options = eframe::egui_glow::GlowConfiguration { vsync: false, ..Default::default() };
    run("stock glow timers-off", options, false)
}
