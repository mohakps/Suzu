//! Stock-minimal glow app on egui/eframe 0.37.0, the version ytm-rs
//! (Aeri) ships, with vsync on like ytm-rs. If this resizes smooth while
//! the 0.38.1 stock build lags intermittently, 0.38 regressed resize.

#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui;
use std::time::Instant;

struct DiagApp {
    frames: u64,
    marks: u64,
    last_frame: Instant,
    worst_interval_ms: f32,
    worst_ui_ms: f32,
}

impl Default for DiagApp {
    fn default() -> Self {
        Self {
            frames: 0,
            marks: 0,
            last_frame: Instant::now(),
            worst_interval_ms: 0.0,
            worst_ui_ms: 0.0,
        }
    }
}

impl eframe::App for DiagApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let start = Instant::now();
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.marks += 1;
            self.frames = 0;
            self.worst_interval_ms = 0.0;
            self.worst_ui_ms = 0.0;
            self.last_frame = Instant::now();
        }
        let interval_ms = start.duration_since(self.last_frame).as_secs_f32() * 1000.0;
        self.last_frame = start;
        self.frames += 1;
        if self.frames > 5 {
            self.worst_interval_ms = self.worst_interval_ms.max(interval_ms);
        }
        let size = ctx.content_rect().size();
        let ppp = ctx.pixels_per_point();
        let (frames, marks, worst_interval, worst_ui) = (
            self.frames,
            self.marks,
            self.worst_interval_ms,
            self.worst_ui_ms,
        );
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("stock egui 0.37 glow vsync-on");
            ui.label("Drag-resize by a corner. Space resets stats.");
            ui.monospace(format!(
                "frames {frames}  marks {marks}\ninterval {interval_ms:.1} ms  worst {worst_interval:.1} ms\nworst ui {worst_ui:.2} ms\nsize {:.0}x{:.0} pt  ppp {ppp:.2}  physical {:.0}x{:.0}",
                size.x,
                size.y,
                size.x * ppp,
                size.y * ppp
            ));
        });
        let ui_ms = start.elapsed().as_secs_f32() * 1000.0;
        if self.frames > 5 {
            self.worst_ui_ms = self.worst_ui_ms.max(ui_ms);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("stock egui 0.37 glow vsync-on")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 560.0]),
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        persist_window: false,
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: true,
            ..Default::default()
        },
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "stock egui 0.37 glow vsync-on",
        options,
        Box::new(|_cc| Ok(Box::new(DiagApp::default()))),
    )
}
