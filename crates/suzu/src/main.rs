//! Suzu prototype gate 1: locked home screen with sample data.
//!
//! Real: layout, selection, search filtering, Windows accent colour,
//! procedural instance artwork, start/stop state toggle.
//! Mock: instances, players, memory, backups. Import and Add are placeholders.

#![cfg_attr(windows, windows_subsystem = "windows")]

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Painter, Pos2, Rect, RichText,
    Sense, Stroke, Vec2,
};
use suzu_core::{InstanceManifest, Loader, PluginRef, PluginSource};

const CANVAS: Color32 = Color32::from_rgb(0x20, 0x20, 0x20);
const SIDEBAR: Color32 = Color32::from_rgb(0x19, 0x19, 0x19);
const PANEL: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
const SELECTED: Color32 = Color32::from_rgb(0x2c, 0x2c, 0x2c);
const TEXT: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf2);
const MUTED: Color32 = Color32::from_rgb(0xa6, 0xa6, 0xa6);
const FAINT: Color32 = Color32::from_rgb(0x6e, 0x6e, 0x6e);
const RUNNING: Color32 = Color32::from_rgb(0x4c, 0xc3, 0x6a);
const FALLBACK_ACCENT: Color32 = Color32::from_rgb(0x4c, 0xc2, 0xff);

#[cfg(windows)]
fn system_accent() -> Color32 {
    use windows::UI::ViewManagement::{UIColorType, UISettings};
    UISettings::new()
        .and_then(|s| s.GetColorValue(UIColorType::Accent))
        .map(|c| Color32::from_rgb(c.R, c.G, c.B))
        .unwrap_or(FALLBACK_ACCENT)
}

#[cfg(not(windows))]
fn system_accent() -> Color32 {
    FALLBACK_ACCENT
}

fn on_accent(accent: Color32) -> Color32 {
    let [r, g, b, _] = accent.to_array();
    let luminance = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
    if luminance > 150.0 {
        Color32::from_rgb(0x14, 0x14, 0x14)
    } else {
        Color32::WHITE
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Instances,
    Profiles,
    Settings,
}

struct SampleInstance {
    manifest: InstanceManifest,
    running: bool,
    players: u32,
    max_players: u32,
    memory_used_gb: f32,
    updates: u32,
    last_backup: &'static str,
    palette: usize,
}

fn plugin(name: &str, source: PluginSource, version: &str) -> PluginRef {
    PluginRef {
        name: name.into(),
        source,
        version: version.into(),
        pinned: false,
    }
}

fn sample_instances() -> Vec<SampleInstance> {
    vec![
        SampleInstance {
            manifest: InstanceManifest {
                name: "Terralith".into(),
                loader: Loader::Paper,
                mc_version: "26.3".into(),
                profile: Some("Terralith".into()),
                ram_gb: 4,
                plugins: vec![
                    plugin("TAB", PluginSource::Modrinth, "6.3.0"),
                    plugin("SkinsRestorer", PluginSource::Modrinth, "15.12.7"),
                    plugin("ViaVersion", PluginSource::Hangar, "5.13.2"),
                    plugin("Chunky", PluginSource::Modrinth, "1.5.123"),
                    plugin("PacketEvents", PluginSource::Modrinth, "2.15.1"),
                    plugin("LOD Server Support", PluginSource::Local, "0.25.0"),
                ],
            },
            running: true,
            players: 3,
            max_players: 20,
            memory_used_gb: 2.1,
            updates: 1,
            last_backup: "2h ago",
            palette: 0,
        },
        SampleInstance {
            manifest: InstanceManifest {
                name: "Knight SMP".into(),
                loader: Loader::Paper,
                mc_version: "26.2".into(),
                profile: Some("SMP".into()),
                ram_gb: 4,
                plugins: vec![
                    plugin("AuthMe", PluginSource::Hangar, "6.1.0"),
                    plugin("TAB", PluginSource::Modrinth, "6.2.1"),
                    plugin("SkinsRestorer", PluginSource::Modrinth, "15.6.2"),
                ],
            },
            running: false,
            players: 0,
            max_players: 20,
            memory_used_gb: 0.0,
            updates: 3,
            last_backup: "Yesterday",
            palette: 1,
        },
        SampleInstance {
            manifest: InstanceManifest {
                name: "Bingo".into(),
                loader: Loader::Fabric,
                mc_version: "26.2".into(),
                profile: Some("Bingo".into()),
                ram_gb: 2,
                plugins: vec![plugin("Fabric API", PluginSource::Modrinth, "0.140.0")],
            },
            running: false,
            players: 0,
            max_players: 10,
            memory_used_gb: 0.0,
            updates: 0,
            last_backup: "3d ago",
            palette: 2,
        },
        SampleInstance {
            manifest: InstanceManifest {
                name: "Speedrun".into(),
                loader: Loader::Paper,
                mc_version: "26.2".into(),
                profile: None,
                ram_gb: 4,
                plugins: vec![plugin("WorldReset", PluginSource::Local, "2.0fix4")],
            },
            running: false,
            players: 0,
            max_players: 20,
            memory_used_gb: 0.0,
            updates: 0,
            last_backup: "Never",
            palette: 3,
        },
        SampleInstance {
            manifest: InstanceManifest {
                name: "DeathSwap".into(),
                loader: Loader::Paper,
                mc_version: "26.4.1".into(),
                profile: None,
                ram_gb: 4,
                plugins: vec![
                    plugin("DeathSwap", PluginSource::Local, "1.0"),
                    plugin("AuthMe", PluginSource::Hangar, "6.1.0"),
                ],
            },
            running: false,
            players: 0,
            max_players: 20,
            memory_used_gb: 0.0,
            updates: 2,
            last_backup: "5d ago",
            palette: 4,
        },
    ]
}

struct SuzuApp {
    accent: Color32,
    page: Page,
    instances: Vec<SampleInstance>,
    selected: usize,
    search: String,
    notice: Option<&'static str>,
}

impl SuzuApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let accent = system_accent();
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        let mut style = (*cc.egui_ctx.style_of(egui::Theme::Dark)).clone();
        style.visuals.dark_mode = true;
        style.visuals.panel_fill = CANVAS;
        style.visuals.window_fill = CANVAS;
        style.visuals.extreme_bg_color = PANEL;
        style.visuals.faint_bg_color = PANEL;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.selection.bg_fill = SELECTED;
        style.visuals.selection.stroke = Stroke::new(1.0, accent);
        style.visuals.widgets.noninteractive.bg_fill = PANEL;
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);
        style.visuals.widgets.inactive.bg_fill = PANEL;
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        style.visuals.widgets.hovered.bg_fill = SELECTED;
        style.visuals.widgets.active.bg_fill = SELECTED;
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        cc.egui_ctx.set_style_of(egui::Theme::Dark, style);
        Self {
            accent,
            page: Page::Instances,
            instances: sample_instances(),
            selected: 0,
            search: String::new(),
            notice: None,
        }
    }
}

#[derive(Clone, Copy)]
enum Icon {
    Bell,
    Grid,
    Layers,
    Settings,
    Search,
    Import,
    Plus,
    Play,
    Stop,
    Terminal,
    Folder,
    Pencil,
    Users,
    Memory,
    Puzzle,
    Archive,
}

/// Lucide-style stroke icons drawn on a 24 unit grid, 2 unit stroke.
fn draw_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width() / 24.0;
    let p = |x: f32, y: f32| Pos2::new(rect.min.x + x * s, rect.min.y + y * s);
    let stroke = Stroke::new(2.0 * s, color);
    let line =
        |a: (f32, f32), b: (f32, f32)| painter.line_segment([p(a.0, a.1), p(b.0, b.1)], stroke);
    let poly = |pts: &[(f32, f32)], closed: bool| {
        let points: Vec<Pos2> = pts.iter().map(|&(x, y)| p(x, y)).collect();
        if closed {
            painter.add(egui::epaint::PathShape::closed_line(points, stroke));
        } else {
            painter.add(egui::epaint::PathShape::line(points, stroke));
        }
    };
    let circle = |x: f32, y: f32, r: f32| painter.circle_stroke(p(x, y), r * s, stroke);
    let rect_stroke = |x: f32, y: f32, w: f32, h: f32| {
        painter.rect_stroke(
            Rect::from_min_size(p(x, y), Vec2::new(w * s, h * s)),
            CornerRadius::same((2.0 * s) as u8),
            stroke,
            egui::StrokeKind::Inside,
        );
    };

    match icon {
        Icon::Bell => {
            poly(
                &[
                    (6.0, 16.0),
                    (6.0, 11.0),
                    (8.0, 6.5),
                    (12.0, 4.5),
                    (16.0, 6.5),
                    (18.0, 11.0),
                    (18.0, 16.0),
                ],
                false,
            );
            line((4.0, 16.0), (20.0, 16.0));
            poly(&[(10.0, 19.0), (12.0, 20.5), (14.0, 19.0)], false);
        }
        Icon::Grid => {
            rect_stroke(3.0, 3.0, 7.0, 7.0);
            rect_stroke(14.0, 3.0, 7.0, 7.0);
            rect_stroke(3.0, 14.0, 7.0, 7.0);
            rect_stroke(14.0, 14.0, 7.0, 7.0);
        }
        Icon::Layers => {
            poly(&[(12.0, 3.0), (21.0, 8.0), (12.0, 13.0), (3.0, 8.0)], true);
            poly(&[(3.0, 13.0), (12.0, 18.0), (21.0, 13.0)], false);
            poly(&[(3.0, 17.5), (12.0, 22.0), (21.0, 17.5)], false);
        }
        Icon::Settings => {
            circle(12.0, 12.0, 3.2);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (dx, dy) = (a.cos(), a.sin());
                line(
                    (12.0 + dx * 6.0, 12.0 + dy * 6.0),
                    (12.0 + dx * 9.0, 12.0 + dy * 9.0),
                );
            }
        }
        Icon::Search => {
            circle(11.0, 11.0, 7.0);
            line((16.5, 16.5), (21.0, 21.0));
        }
        Icon::Import => {
            line((12.0, 3.0), (12.0, 15.0));
            poly(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)], false);
            poly(
                &[(4.0, 17.0), (4.0, 21.0), (20.0, 21.0), (20.0, 17.0)],
                false,
            );
        }
        Icon::Plus => {
            line((12.0, 5.0), (12.0, 19.0));
            line((5.0, 12.0), (19.0, 12.0));
        }
        Icon::Play => {
            painter.add(egui::epaint::PathShape::convex_polygon(
                vec![p(7.0, 4.0), p(20.0, 12.0), p(7.0, 20.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Stop => {
            painter.rect_filled(
                Rect::from_min_size(p(6.0, 6.0), Vec2::new(12.0 * s, 12.0 * s)),
                CornerRadius::same(2),
                color,
            );
        }
        Icon::Terminal => {
            rect_stroke(3.0, 4.0, 18.0, 16.0);
            poly(&[(7.0, 9.0), (10.0, 12.0), (7.0, 15.0)], false);
            line((12.0, 15.0), (17.0, 15.0));
        }
        Icon::Folder => {
            poly(
                &[
                    (3.0, 7.0),
                    (3.0, 19.0),
                    (21.0, 19.0),
                    (21.0, 9.0),
                    (12.0, 9.0),
                    (9.5, 5.5),
                    (3.0, 5.5),
                ],
                true,
            );
        }
        Icon::Pencil => {
            poly(
                &[
                    (4.0, 20.0),
                    (5.0, 16.0),
                    (16.5, 4.5),
                    (19.5, 7.5),
                    (8.0, 19.0),
                ],
                true,
            );
            line((14.5, 6.5), (17.5, 9.5));
        }
        Icon::Users => {
            circle(9.0, 8.0, 3.5);
            poly(
                &[
                    (3.0, 20.0),
                    (4.5, 15.5),
                    (9.0, 14.0),
                    (13.5, 15.5),
                    (15.0, 20.0),
                ],
                false,
            );
            poly(&[(16.0, 5.0), (19.0, 6.5), (19.5, 10.0)], false);
            poly(&[(17.5, 14.5), (20.5, 16.0), (21.0, 20.0)], false);
        }
        Icon::Memory => {
            rect_stroke(4.0, 7.0, 16.0, 10.0);
            rect_stroke(8.0, 10.0, 8.0, 4.0);
            for x in [7.0, 12.0, 17.0] {
                line((x, 7.0), (x, 4.0));
                line((x, 17.0), (x, 20.0));
            }
        }
        Icon::Puzzle => {
            rect_stroke(4.0, 8.0, 16.0, 12.0);
            circle(12.0, 8.0, 2.6);
        }
        Icon::Archive => {
            rect_stroke(3.0, 4.0, 18.0, 5.0);
            poly(&[(5.0, 9.0), (5.0, 20.0), (19.0, 20.0), (19.0, 9.0)], false);
            line((10.0, 13.0), (14.0, 13.0));
        }
    }
}

/// Procedural blocky landscape. Artwork carries the colour, UI stays grey.
fn draw_artwork(painter: &Painter, rect: Rect, palette: usize) {
    // sky, far ridge, near ridge, ground, sun
    let palettes: [(Color32, Color32, Color32, Color32, Color32); 5] = [
        (
            rgb(0x87, 0xb5, 0xd6),
            rgb(0x5d, 0x8a, 0x66),
            rgb(0x3e, 0x6b, 0x46),
            rgb(0x2e, 0x52, 0x34),
            rgb(0xf5, 0xd7, 0x6e),
        ),
        (
            rgb(0xd9, 0x9a, 0x6c),
            rgb(0x8a, 0x5a, 0x44),
            rgb(0x63, 0x3f, 0x30),
            rgb(0x47, 0x2c, 0x22),
            rgb(0xff, 0xe3, 0xa3),
        ),
        (
            rgb(0x7f, 0xc8, 0xbc),
            rgb(0x4e, 0x8f, 0x7a),
            rgb(0x35, 0x6b, 0x57),
            rgb(0x26, 0x4f, 0x40),
            rgb(0xf2, 0xf0, 0xc9),
        ),
        (
            rgb(0x9a, 0xb8, 0xe0),
            rgb(0x6a, 0x7f, 0xa8),
            rgb(0x4a, 0x5d, 0x82),
            rgb(0x36, 0x46, 0x63),
            rgb(0xff, 0xf3, 0xb0),
        ),
        (
            rgb(0x3a, 0x3f, 0x5e),
            rgb(0x2c, 0x30, 0x4a),
            rgb(0x20, 0x24, 0x38),
            rgb(0x16, 0x19, 0x2a),
            rgb(0xe8, 0xe6, 0xd5),
        ),
    ];
    let (sky, far, near, ground, sun) = palettes[palette % palettes.len()];
    let painter = painter.with_clip_rect(rect);
    painter.rect_filled(rect, CornerRadius::ZERO, sky);
    let w = rect.width();
    let h = rect.height();
    let at = |fx: f32, fy: f32| Pos2::new(rect.min.x + fx * w, rect.min.y + fy * h);
    painter.circle_filled(at(0.78, 0.30), h * 0.13, sun);
    let ridge = |pts: &[(f32, f32)], color: Color32| {
        let mut points: Vec<Pos2> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        points.push(at(1.0, 1.0));
        points.push(at(0.0, 1.0));
        painter.add(egui::epaint::PathShape::convex_polygon(
            points,
            color,
            Stroke::NONE,
        ));
    };
    ridge(
        &[
            (0.0, 0.62),
            (0.22, 0.38),
            (0.45, 0.58),
            (0.66, 0.34),
            (0.85, 0.55),
            (1.0, 0.45),
        ],
        far,
    );
    ridge(
        &[
            (0.0, 0.82),
            (0.28, 0.60),
            (0.52, 0.80),
            (0.74, 0.58),
            (1.0, 0.78),
        ],
        near,
    );
    painter.rect_filled(
        Rect::from_min_max(at(0.0, 0.86), at(1.0, 1.0)),
        CornerRadius::ZERO,
        ground,
    );
    // blocky trees
    for (fx, fy, size) in [
        (0.14, 0.80, 0.10),
        (0.30, 0.86, 0.08),
        (0.62, 0.82, 0.11),
        (0.88, 0.84, 0.09),
    ] {
        let trunk = Rect::from_min_size(at(fx, fy), Vec2::new(w * 0.018, h * size * 0.5));
        painter.rect_filled(trunk, CornerRadius::ZERO, ground);
        let canopy = Rect::from_center_size(
            at(fx + 0.009, fy - size * 0.35),
            Vec2::new(w * size * 0.55, h * size * 0.8),
        );
        painter.rect_filled(canopy, CornerRadius::ZERO, near);
    }
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn icon_button(
    ui: &mut egui::Ui,
    size: Vec2,
    icon: Icon,
    label: &str,
    fill: Color32,
    fg: Color32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let fill = if response.hovered() && fill == PANEL {
        SELECTED
    } else {
        fill
    };
    painter.rect_filled(rect, CornerRadius::same(8), fill);
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + 22.0, rect.center().y),
        Vec2::splat(17.0),
    );
    draw_icon(painter, icon_rect, icon, fg);
    painter.text(
        Pos2::new(rect.min.x + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        fg,
    );
    response.clicked()
}

impl eframe::App for SuzuApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Left rail
        egui::Panel::left("rail")
            .exact_size(208.0)
            .resizable(false)
            .frame(Frame::NONE.fill(SIDEBAR).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::hover());
                    draw_icon(ui.painter(), rect, Icon::Bell, self.accent);
                    ui.label(RichText::new("Suzu").size(19.0).strong().color(TEXT));
                });
                ui.add_space(26.0);
                for (page, icon, label) in [
                    (Page::Instances, Icon::Grid, "Instances"),
                    (Page::Profiles, Icon::Layers, "Profiles"),
                    (Page::Settings, Icon::Settings, "Settings"),
                ] {
                    let active = self.page == page;
                    let (rect, response) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
                    let painter = ui.painter();
                    if active {
                        painter.rect_filled(rect, CornerRadius::same(8), SELECTED);
                    } else if response.hovered() {
                        painter.rect_filled(rect, CornerRadius::same(8), PANEL);
                    }
                    let color = if active { TEXT } else { MUTED };
                    draw_icon(
                        painter,
                        Rect::from_center_size(
                            Pos2::new(rect.min.x + 20.0, rect.center().y),
                            Vec2::splat(18.0),
                        ),
                        icon,
                        color,
                    );
                    painter.text(
                        Pos2::new(rect.min.x + 38.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(14.5),
                        color,
                    );
                    if response.clicked() {
                        self.page = page;
                    }
                    ui.add_space(2.0);
                }
            });

        // Right detail panel
        if self.page == Page::Instances {
            egui::Panel::right("detail")
                .exact_size(300.0)
                .resizable(false)
                .frame(Frame::NONE.fill(PANEL).inner_margin(Margin::same(20)))
                .show(ui, |ui| self.detail_panel(ui));
        }

        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(CANVAS).inner_margin(Margin::same(24)))
            .show(ui, |ui| match self.page {
                Page::Instances => self.home(ui),
                Page::Profiles => placeholder(
                    ui,
                    Icon::Layers,
                    "Profiles",
                    "User created templates land in a later gate.",
                ),
                Page::Settings => placeholder(
                    ui,
                    Icon::Settings,
                    "Settings",
                    "Root folder, Java and accent settings land in a later gate.",
                ),
            });
    }
}

fn placeholder(ui: &mut egui::Ui, icon: Icon, title: &str, body: &str) {
    ui.add_space(40.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
    draw_icon(ui.painter(), rect, icon, MUTED);
    ui.add_space(10.0);
    ui.label(RichText::new(title).size(22.0).strong().color(TEXT));
    ui.add_space(4.0);
    ui.label(RichText::new(body).size(14.0).color(MUTED));
}

impl SuzuApp {
    fn home(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Instances").size(24.0).strong().color(TEXT));
                let running = self.instances.iter().filter(|i| i.running).count();
                ui.label(
                    RichText::new(format!(
                        "{} servers, {} running",
                        self.instances.len(),
                        running
                    ))
                    .size(13.0)
                    .color(MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(
                    ui,
                    Vec2::new(146.0, 38.0),
                    Icon::Plus,
                    "Add instance",
                    self.accent,
                    on_accent(self.accent),
                ) {
                    self.notice = Some("Prototype gate 1: creation is not wired yet.");
                }
                if icon_button(
                    ui,
                    Vec2::new(104.0, 38.0),
                    Icon::Import,
                    "Import",
                    PANEL,
                    TEXT,
                ) {
                    self.notice = Some("Prototype gate 1: import is not wired yet.");
                }
            });
        });
        ui.add_space(16.0);

        // Search
        let search_width = ui.available_width().min(420.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(search_width, 38.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(8), PANEL);
        draw_icon(
            ui.painter(),
            Rect::from_center_size(
                Pos2::new(rect.min.x + 20.0, rect.center().y),
                Vec2::splat(16.0),
            ),
            Icon::Search,
            MUTED,
        );
        let edit_rect = Rect::from_min_max(
            Pos2::new(rect.min.x + 36.0, rect.min.y + 4.0),
            Pos2::new(rect.max.x - 8.0, rect.max.y - 4.0),
        );
        ui.put(
            edit_rect,
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search instances")
                .font(FontId::proportional(14.0)),
        );
        if let Some(notice) = self.notice {
            ui.add_space(8.0);
            ui.label(RichText::new(notice).size(12.5).color(FAINT));
        }
        ui.add_space(14.0);

        // Responsive grid
        let query = self.search.to_lowercase();
        let visible: Vec<usize> = self
            .instances
            .iter()
            .enumerate()
            .filter(|(_, i)| query.is_empty() || i.manifest.name.to_lowercase().contains(&query))
            .map(|(idx, _)| idx)
            .collect();

        egui::ScrollArea::vertical().show(ui, |ui| {
            let gap = 16.0;
            let min_item = 216.0;
            let columns =
                (((ui.available_width() + gap) / (min_item + gap)).floor() as usize).max(1);
            let item_w = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
            for row in visible.chunks(columns) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &idx in row {
                        if self.instance_item(ui, idx, item_w) {
                            self.selected = idx;
                        }
                    }
                });
                ui.add_space(gap);
            }
            if visible.is_empty() {
                ui.label(RichText::new("No instances match.").size(14.0).color(MUTED));
            }
        });
    }

    fn instance_item(&self, ui: &mut egui::Ui, idx: usize, width: f32) -> bool {
        let instance = &self.instances[idx];
        let height = width * 0.52 + 58.0;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
        let painter = ui.painter();
        if idx == self.selected {
            painter.rect_filled(rect, CornerRadius::same(10), SELECTED);
        } else if response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(10), PANEL);
        }
        let art = Rect::from_min_size(
            rect.min + Vec2::new(8.0, 8.0),
            Vec2::new(width - 16.0, width * 0.52 - 8.0),
        );
        draw_artwork(painter, art, instance.palette);
        if instance.running {
            let badge = Rect::from_center_size(
                Pos2::new(art.min.x + 20.0, art.min.y + 20.0),
                Vec2::splat(26.0),
            );
            painter.circle_filled(badge.center(), 13.0, Color32::from_black_alpha(140));
            draw_icon(
                painter,
                Rect::from_center_size(badge.center(), Vec2::splat(15.0)),
                Icon::Play,
                RUNNING,
            );
        }
        painter.text(
            Pos2::new(rect.min.x + 12.0, art.max.y + 10.0),
            Align2::LEFT_TOP,
            &instance.manifest.name,
            FontId::proportional(15.5),
            TEXT,
        );
        let subtitle = if instance.running {
            format!(
                "{} {} · {} online",
                instance.manifest.loader.label(),
                instance.manifest.mc_version,
                instance.players
            )
        } else {
            format!(
                "{} {}",
                instance.manifest.loader.label(),
                instance.manifest.mc_version
            )
        };
        painter.text(
            Pos2::new(rect.min.x + 12.0, art.max.y + 32.0),
            Align2::LEFT_TOP,
            subtitle,
            FontId::proportional(12.5),
            MUTED,
        );
        response.clicked()
    }

    fn detail_panel(&mut self, ui: &mut egui::Ui) {
        let idx = self.selected.min(self.instances.len() - 1);
        let instance = &self.instances[idx];
        let art = Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 118.0));
        draw_artwork(ui.painter(), art, instance.palette);
        if instance.running {
            let badge = Rect::from_center_size(
                Pos2::new(art.min.x + 20.0, art.min.y + 20.0),
                Vec2::splat(26.0),
            );
            ui.painter()
                .circle_filled(badge.center(), 13.0, Color32::from_black_alpha(140));
            draw_icon(
                ui.painter(),
                Rect::from_center_size(badge.center(), Vec2::splat(15.0)),
                Icon::Play,
                RUNNING,
            );
        }
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 118.0), Sense::hover());
        ui.add_space(14.0);
        ui.label(
            RichText::new(&instance.manifest.name)
                .size(21.0)
                .strong()
                .color(TEXT),
        );
        let mut meta = format!(
            "{} {}",
            instance.manifest.loader.label(),
            instance.manifest.mc_version
        );
        if let Some(profile) = &instance.manifest.profile {
            meta.push_str(&format!(" · profile {profile}"));
        }
        ui.label(RichText::new(meta).size(13.0).color(MUTED));
        ui.add_space(16.0);

        let rows: [(Icon, &str, String); 4] = [
            (
                Icon::Users,
                "Players",
                format!("{} / {}", instance.players, instance.max_players),
            ),
            (
                Icon::Memory,
                "Memory",
                format!(
                    "{:.1} / {} GB",
                    instance.memory_used_gb, instance.manifest.ram_gb
                ),
            ),
            (
                Icon::Puzzle,
                "Plugins",
                if instance.updates > 0 {
                    format!(
                        "{} · {} update{}",
                        instance.manifest.plugins.len(),
                        instance.updates,
                        if instance.updates == 1 { "" } else { "s" }
                    )
                } else {
                    format!("{}", instance.manifest.plugins.len())
                },
            ),
            (
                Icon::Archive,
                "Last backup",
                instance.last_backup.to_string(),
            ),
        ];
        for (icon, label, value) in rows {
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::hover());
            let painter = ui.painter();
            draw_icon(
                painter,
                Rect::from_center_size(
                    Pos2::new(rect.min.x + 10.0, rect.center().y),
                    Vec2::splat(17.0),
                ),
                icon,
                MUTED,
            );
            painter.text(
                Pos2::new(rect.min.x + 30.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(13.5),
                MUTED,
            );
            painter.text(
                Pos2::new(rect.max.x, rect.center().y),
                Align2::RIGHT_CENTER,
                value,
                FontId::proportional(13.5),
                TEXT,
            );
        }
        ui.add_space(16.0);

        let running = instance.running;
        let (icon, label) = if running {
            (Icon::Stop, "Stop server")
        } else {
            (Icon::Play, "Start server")
        };
        if icon_button(
            ui,
            Vec2::new(ui.available_width(), 42.0),
            icon,
            label,
            self.accent,
            on_accent(self.accent),
        ) {
            let instance = &mut self.instances[idx];
            instance.running = !instance.running;
            if !instance.running {
                instance.players = 0;
                instance.memory_used_gb = 0.0;
            } else {
                instance.memory_used_gb = 1.4;
            }
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 16.0) / 3.0;
            for (icon, label) in [
                (Icon::Terminal, "Console"),
                (Icon::Folder, "Folder"),
                (Icon::Pencil, "Edit"),
            ] {
                if icon_button(ui, Vec2::new(w, 38.0), icon, label, CANVAS, TEXT) {
                    self.notice = Some("Prototype gate 1: this action is not wired yet.");
                }
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Suzu")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 560.0]),
        #[cfg(feature = "wgpu")]
        renderer: eframe::Renderer::Wgpu,
        #[cfg(not(feature = "wgpu"))]
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Suzu",
        options,
        Box::new(|cc| Ok(Box::new(SuzuApp::new(cc)))),
    )
}
