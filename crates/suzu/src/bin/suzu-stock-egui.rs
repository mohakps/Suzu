//! Diagnostic baseline: minimal eframe glow app with the same
//! NativeOptions as Suzu. If this also lags / balloons RAM while
//! drag-resizing, the cost is in eframe/winit/surface handling, not
//! in Suzu's paint code. If this is smooth, Suzu's UI is the problem.

#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui;
use std::time::Instant;

struct StockApp {
    clicks: u32,
    frames: u64,
    last_frame: Instant,
    worst_interval_ms: f32,
}

impl Default for StockApp {
    fn default() -> Self {
        Self {
            clicks: 0,
            frames: 0,
            last_frame: Instant::now(),
            worst_interval_ms: 0.0,
        }
    }
}

impl eframe::App for StockApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let interval_ms = now.duration_since(self.last_frame).as_secs_f32() * 1000.0;
        self.last_frame = now;
        self.frames += 1;
        if self.frames > 5 {
            self.worst_interval_ms = self.worst_interval_ms.max(interval_ms);
        }
        let size = ui.ctx().content_rect().size();
        let ppp = ui.ctx().pixels_per_point();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("stock egui diag");
            if ui.button("click").clicked() {
                self.clicks += 1;
            }
            ui.label(format!("clicks: {}", self.clicks));
            ui.label(format!(
                "frames {}  interval {:.1} ms  worst {:.1} ms",
                self.frames, interval_ms, self.worst_interval_ms
            ));
            ui.label(format!(
                "size {:.0}x{:.0} pt  ppp {:.2}  physical {:.0}x{:.0}",
                size.x,
                size.y,
                ppp,
                size.x * ppp,
                size.y * ppp
            ));
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("stock egui diag")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 560.0]),
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        persist_window: false,
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: cfg!(feature = "vsync"),
            ..Default::default()
        },
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "stock egui diag",
        options,
        Box::new(|_cc| Ok(Box::new(StockApp::default()))),
    )
}
