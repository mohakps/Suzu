//! Resize-lag diagnostic variants: stock-minimal UI plus a stats overlay.
//! Each binary changes exactly one variable (renderer, backend, vsync,
//! pixels-per-point, present mode, timer dispatch) so a lag episode can be
//! attributed. Space resets the stats for measuring one resize episode.

#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui;
use std::time::Instant;

pub struct DiagApp {
    label: &'static str,
    force_ppp1: bool,
    frames: u64,
    marks: u64,
    last_frame: Instant,
    worst_interval_ms: f32,
    worst_ui_ms: f32,
}

impl DiagApp {
    fn new(label: &'static str, force_ppp1: bool) -> Self {
        Self {
            label,
            force_ppp1,
            frames: 0,
            marks: 0,
            last_frame: Instant::now(),
            worst_interval_ms: 0.0,
            worst_ui_ms: 0.0,
        }
    }

    fn reset(&mut self) {
        self.frames = 0;
        self.worst_interval_ms = 0.0;
        self.worst_ui_ms = 0.0;
        self.last_frame = Instant::now();
    }
}

impl eframe::App for DiagApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let start = Instant::now();
        if self.force_ppp1 {
            ui.ctx().set_pixels_per_point(1.0);
        }
        if ui.ctx().input(|i| i.key_pressed(egui::Key::Space)) {
            self.marks += 1;
            self.reset();
        }
        let interval_ms = start.duration_since(self.last_frame).as_secs_f32() * 1000.0;
        self.last_frame = start;
        self.frames += 1;
        if self.frames > 5 {
            self.worst_interval_ms = self.worst_interval_ms.max(interval_ms);
        }
        let size = ui.ctx().content_rect().size();
        let ppp = ui.ctx().pixels_per_point();
        let (frames, marks, worst_interval, worst_ui, label) = (
            self.frames,
            self.marks,
            self.worst_interval_ms,
            self.worst_ui_ms,
            self.label,
        );
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(label);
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

pub fn base_options(title: &str) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title.to_owned())
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 560.0]),
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        persist_window: false,
        ..Default::default()
    }
}

pub fn run(
    label: &'static str,
    options: eframe::NativeOptions,
    force_ppp1: bool,
) -> eframe::Result<()> {
    eframe::run_native(
        label,
        options,
        Box::new(move |_cc| Ok(Box::new(DiagApp::new(label, force_ppp1)))),
    )
}

pub fn wgpu_options(
    backends: eframe::wgpu::Backends,
    present_mode: eframe::wgpu::PresentMode,
) -> eframe::WgpuConfiguration {
    use eframe::egui_wgpu::{SurfaceConfig, WgpuSetup, WgpuSetupCreateNew};
    use eframe::wgpu;
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup.power_preference = wgpu::PowerPreference::LowPower;
    setup.instance_descriptor.backends = backends;
    setup.device_descriptor = std::sync::Arc::new(|_adapter| wgpu::DeviceDescriptor {
        label: Some("suzu diag device"),
        required_limits: wgpu::Limits {
            max_texture_dimension_2d: 8192,
            ..wgpu::Limits::downlevel_defaults()
        },
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..Default::default()
    });
    eframe::WgpuConfiguration {
        surface: SurfaceConfig {
            present_mode,
            desired_maximum_frame_latency: Some(1),
        },
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}
