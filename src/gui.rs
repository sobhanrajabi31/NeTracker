use crate::{
    config::Config,
    engine::{Engine, Snapshot},
    storage,
};

use chrono::Local;
use eframe::egui::{
    self, Align, Align2, Color32, ComboBox, FontId, Frame, Layout, Margin, Mesh, Pos2, Rect,
    RichText, Rounding, ScrollArea, Sense, Stroke, TextEdit, Vec2,
};

use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    surface: Color32,
    hover: Color32,
    text: Color32,
    muted: Color32,
    line: Color32,
    green: Color32,
    blue: Color32,
    danger: Color32,
    graph: Color32,
}

impl Palette {
    fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(0x10, 0x13, 0x15),
            surface: Color32::from_rgb(0x18, 0x1C, 0x1F),
            hover: Color32::from_rgb(0x1B, 0x20, 0x23),
            text: Color32::from_rgb(0xED, 0xF1, 0xF0),
            muted: Color32::from_rgb(0x88, 0x93, 0x8F),
            line: Color32::from_rgb(0x27, 0x2E, 0x30),
            green: Color32::from_rgb(0x63, 0xF5, 0xBC),
            blue: Color32::from_rgb(0x82, 0xAC, 0xFF),
            danger: Color32::from_rgb(0xF4, 0x90, 0x83),
            graph: Color32::from_rgb(0x24, 0x2B, 0x2D),
        }
    }

    fn light() -> Self {
        Self {
            bg: Color32::from_rgb(0xF7, 0xF9, 0xF8),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            hover: Color32::from_rgb(0xED, 0xF1, 0xEF),
            text: Color32::from_rgb(0x17, 0x20, 0x1D),
            muted: Color32::from_rgb(0x69, 0x75, 0x6F),
            line: Color32::from_rgb(0xDF, 0xE6, 0xE2),
            green: Color32::from_rgb(0x08, 0x7D, 0x58),
            blue: Color32::from_rgb(0x2E, 0x66, 0xC8),
            danger: Color32::from_rgb(0xB3, 0x3C, 0x32),
            graph: Color32::from_rgb(0xE0, 0xE7, 0xE3),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortColumn {
    Name,
    Download,
    Upload,
    Speed,
    Total,
}

pub struct NetrackerApp {
    config: Config,
    draft_config: Config,
    engine: Engine,
    snapshot: Snapshot,
    last_refresh: Instant,
    search: String,
    sort_col: SortColumn,
    sort_desc: bool,
    settings_open: bool,
    settings_error: Option<String>,
}

impl NetrackerApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        config: Config,
        engine: Engine,
    ) -> Self {
        let snapshot = engine.snapshot();
        let app = Self {
            draft_config: config.clone(),
            config,
            engine,
            snapshot,
            last_refresh: Instant::now(),
            search: String::new(),
            sort_col: SortColumn::Total,
            sort_desc: true,
            settings_open: false,
            settings_error: None,
        };
        app.apply_theme(&cc.egui_ctx);
        app
    }

    fn is_dark(&self, ctx: &egui::Context) -> bool {
        match self.config.theme.as_str() {
            "dark" => true,
            "light" => false,
            _ => ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(true),
        }
    }

    fn palette(&self, ctx: &egui::Context) -> Palette {
        if self.is_dark(ctx) {
            Palette::dark()
        } else {
            Palette::light()
        }
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let dark = self.is_dark(ctx);
        let p = if dark { Palette::dark() } else { Palette::light() };
        let mut visuals = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        visuals.panel_fill = p.bg;
        visuals.window_fill = p.surface;
        visuals.extreme_bg_color = p.bg;
        visuals.override_text_color = Some(p.text);
        visuals.widgets.noninteractive.bg_fill = p.surface;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.inactive.bg_fill = p.surface;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
        visuals.widgets.inactive.rounding = Rounding::same(8.0);
        visuals.widgets.hovered.bg_fill = p.hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.line);
        visuals.widgets.hovered.rounding = Rounding::same(8.0);
        visuals.widgets.active.bg_fill = p.hover;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.green);
        visuals.widgets.active.rounding = Rounding::same(8.0);
        visuals.selection.bg_fill = p.green.linear_multiply(0.22);
        visuals.selection.stroke = Stroke::new(1.0_f32, p.green);

        ctx.set_visuals(visuals);
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        let next = if self.is_dark(ctx) { "light" } else { "dark" };
        self.config.theme = next.into();
        self.draft_config.theme = next.into();
        let _ = storage::save("config.json", &self.config);
        self.apply_theme(ctx);
    }

    fn draw_graph(&self, ui: &mut egui::Ui, p: Palette) {
        let desired = Vec2::new(ui.available_width(), 148.0);
        let (rect, _resp) = ui.allocate_exact_size(desired, Sense::hover());
        let painter = ui.painter_at(rect);

        // Background grid lines
        for i in 0..=3 {
            let y = rect.top() + (i as f32 / 3.0) * rect.height();
            painter.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0_f32, p.graph),
            );
        }

        let samples: Vec<(f64, f64)> = self.snapshot.history.iter().copied().collect();
        if samples.len() < 2 {
            return;
        }

        let max_val = samples
            .iter()
            .flat_map(|(d, u)| [*d, *u])
            .fold(1024.0_f64, f64::max)
            * 1.15;

        let count = samples.len();
        let step_x = rect.width() / (count - 1).max(1) as f32;

        let to_pos = |idx: usize, val: f64| -> Pos2 {
            let x = rect.left() + idx as f32 * step_x;
            let norm = (val / max_val).clamp(0.0, 1.0) as f32;
            let y = rect.bottom() - norm * (rect.height() - 6.0) - 2.0;
            Pos2::new(x, y)
        };

        let down_pts: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, (d, _))| to_pos(i, *d))
            .collect();
        let up_pts: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, (_, u))| to_pos(i, *u))
            .collect();

        Self::fill_area(&painter, rect.bottom(), &down_pts, p.green.linear_multiply(0.14));
        Self::fill_area(&painter, rect.bottom(), &up_pts, p.blue.linear_multiply(0.12));

        painter.add(egui::Shape::line(down_pts, Stroke::new(2.0_f32, p.green)));
        painter.add(egui::Shape::line(up_pts, Stroke::new(1.75_f32, p.blue)));
    }

    fn fill_area(painter: &egui::Painter, base_y: f32, pts: &[Pos2], color: Color32) {
        if pts.len() < 2 {
            return;
        }
        let mut mesh = Mesh::default();
        for i in 0..pts.len() - 1 {
            let p0 = pts[i];
            let p1 = pts[i + 1];
            let b0 = Pos2::new(p0.x, base_y);
            let b1 = Pos2::new(p1.x, base_y);
            let idx = mesh.vertices.len() as u32;
            mesh.colored_vertex(p0, color);
            mesh.colored_vertex(p1, color);
            mesh.colored_vertex(b0, Color32::TRANSPARENT);
            mesh.colored_vertex(b1, Color32::TRANSPARENT);
            mesh.add_triangle(idx, idx + 1, idx + 2);
            mesh.add_triangle(idx + 1, idx + 3, idx + 2);
        }
        painter.add(egui::Shape::mesh(mesh));
    }

    fn sort_label(&self, label: &str, col: SortColumn) -> String {
        if self.sort_col == col {
            if self.sort_desc {
                format!("{label} ↓")
            } else {
                format!("{label} ↑")
            }
        } else {
            label.to_string()
        }
    }

    fn toggle_sort(&mut self, col: SortColumn) {
        if self.sort_col == col {
            self.sort_desc = !self.sort_desc;
        } else {
            self.sort_col = col;
            self.sort_desc = col != SortColumn::Name;
        }
    }

    fn draw_settings(&mut self, ctx: &egui::Context, p: Palette) {
        if !self.settings_open {
            return;
        }

        let mut open = self.settings_open;
        let mut should_close = false;
        let mut should_quit = false;

        egui::Window::new("Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(380.0, 0.0))
            .frame(
                Frame::window(&ctx.style())
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.line))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(20.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("APPEARANCE")
                        .size(11.0)
                        .color(p.muted)
                        .strong(),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Theme");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ComboBox::from_id_salt("settings_theme")
                            .selected_text(match self.draft_config.theme.as_str() {
                                "dark" => "Dark",
                                "light" => "Light",
                                _ => "System",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.draft_config.theme,
                                    "system".into(),
                                    "System",
                                );
                                ui.selectable_value(
                                    &mut self.draft_config.theme,
                                    "dark".into(),
                                    "Dark",
                                );
                                ui.selectable_value(
                                    &mut self.draft_config.theme,
                                    "light".into(),
                                    "Light",
                                );
                            });
                    });
                });

                ui.add_space(14.0);
                ui.label(
                    RichText::new("MONITORING")
                        .size(11.0)
                        .color(p.muted)
                        .strong(),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Interface refresh");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ComboBox::from_id_salt("settings_refresh")
                            .selected_text(format!("{} ms", self.draft_config.refresh_ms))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.draft_config.refresh_ms, 500, "0.5 seconds");
                                ui.selectable_value(&mut self.draft_config.refresh_ms, 1000, "1 second");
                                ui.selectable_value(&mut self.draft_config.refresh_ms, 2000, "2 seconds");
                                ui.selectable_value(&mut self.draft_config.refresh_ms, 5000, "5 seconds");
                            });
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Speed units");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ComboBox::from_id_salt("settings_units")
                            .selected_text(if self.draft_config.speed_unit == "bits" {
                                "Bits/s"
                            } else {
                                "Bytes/s"
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.draft_config.speed_unit,
                                    "bytes".into(),
                                    "Bytes/s",
                                );
                                ui.selectable_value(
                                    &mut self.draft_config.speed_unit,
                                    "bits".into(),
                                    "Bits/s",
                                );
                            });
                    });
                });

                ui.add_space(14.0);
                ui.label(RichText::new("DATA").size(11.0).color(p.muted).strong());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Reset today's usage");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Reset").clicked() {
                            if let Err(err) = self.engine.reset() {
                                self.settings_error = Some(err);
                            } else {
                                self.settings_error = None;
                            }
                        }
                    });
                });

                if let Some(err) = &self.settings_error {
                    ui.add_space(8.0);
                    ui.colored_label(p.danger, err);
                }

                ui.add_space(16.0);
                ui.separator();
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui
                        .button(RichText::new("Quit Netracker").color(p.danger))
                        .clicked()
                    {
                        should_quit = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            RichText::new("Save changes")
                                .color(if self.is_dark(ctx) { p.bg } else { Color32::WHITE })
                                .strong(),
                        )
                        .fill(p.green)
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(8.0));

                        if ui.add(save_btn).clicked() {
                            let mut next = self.draft_config.clone();
                            next.validate();
                            match storage::save("config.json", &next) {
                                Ok(()) => {
                                    self.config = next;
                                    self.settings_error = None;
                                    self.apply_theme(ctx);
                                    should_close = true;
                                }
                                Err(err) => {
                                    self.settings_error = Some(err);
                                }
                            }
                        }
                    });
                });
            });

        self.settings_open = open && !should_close;
        if should_quit {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for NetrackerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let interval = Duration::from_millis(self.config.refresh_ms.clamp(500, 5000));
        if self.last_refresh.elapsed() >= interval {
            self.snapshot = self.engine.snapshot();
            self.last_refresh = Instant::now();
        }
        ctx.request_repaint_after(interval);

        let p = self.palette(ctx);
        let bits = self.config.speed_unit == "bits";

        // Bottom footer
        egui::TopBottomPanel::bottom("footer")
            .frame(
                Frame::none()
                    .fill(p.bg)
                    .inner_margin(Margin::symmetric(32.0, 12.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let since = if self.snapshot.since.is_empty() {
                        "Starting monitor...".to_string()
                    } else {
                        format!("Monitoring since {}", self.snapshot.since)
                    };
                    ui.label(RichText::new(since).size(12.0).color(p.muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "Local only · v{} · Pure Rust",
                                env!("CARGO_PKG_VERSION")
                            ))
                            .size(12.0)
                            .color(p.muted),
                        );
                    });
                });
            });

        // Main content
        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(p.bg)
                    .inner_margin(Margin::symmetric(32.0, 22.0)),
            )
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 5.5, p.green);
                    ui.label(
                        RichText::new("netracker")
                            .size(22.0)
                            .strong()
                            .color(p.text),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Settings").clicked() {
                            self.draft_config = self.config.clone();
                            self.settings_error = None;
                            self.settings_open = true;
                        }

                        let theme_label = if self.is_dark(ctx) { "Light" } else { "Dark" };
                        if ui.button(theme_label).clicked() {
                            self.toggle_theme(ctx);
                        }

                        let (status_text, status_color) = if self.snapshot.running {
                            ("Live", p.green)
                        } else {
                            ("Connecting", p.muted)
                        };
                        Frame::none()
                            .fill(p.surface)
                            .stroke(Stroke::new(1.0_f32, p.line))
                            .rounding(Rounding::same(999.0))
                            .inner_margin(Margin::symmetric(12.0, 5.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (r, _) =
                                        ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                    ui.painter().circle_filled(r.center(), 3.5, status_color);
                                    ui.label(
                                        RichText::new(status_text).size(12.0).color(p.text),
                                    );
                                });
                            });
                    });
                });

                ui.add_space(16.0);

                // Error banner
                if let Some(err) = self
                    .snapshot
                    .error
                    .as_ref()
                    .or(self.snapshot.storage_error.as_ref())
                {
                    Frame::none()
                        .fill(p.danger.linear_multiply(0.12))
                        .stroke(Stroke::new(1.0_f32, p.danger.linear_multiply(0.45)))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(14.0, 10.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(err).color(p.danger).size(13.0));
                        });
                    ui.add_space(12.0);
                }

                // Overview card
                let total_bytes = self.snapshot.download.saturating_add(self.snapshot.upload);
                Frame::none()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0_f32, p.line))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(Margin::same(22.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("NETWORK USAGE / TODAY")
                                    .size(11.0)
                                    .color(p.muted)
                                    .strong(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(Local::now().format("%a, %b %d").to_string())
                                        .size(11.0)
                                        .color(p.muted),
                                );
                            });
                        });

                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(format_bytes(total_bytes))
                                .size(38.0)
                                .strong()
                                .color(p.text),
                        );

                        ui.add_space(12.0);
                        ui.columns(4, |cols| {
                            metric(&mut cols[0], "Downloaded", &format_bytes(self.snapshot.download), p.green, p.muted);
                            metric(&mut cols[1], "Uploaded", &format_bytes(self.snapshot.upload), p.blue, p.muted);
                            metric(&mut cols[2], "Receiving", &format_speed(self.snapshot.down_speed, bits), p.green, p.muted);
                            metric(&mut cols[3], "Sending", &format_speed(self.snapshot.up_speed, bits), p.blue, p.muted);
                        });

                        ui.add_space(16.0);
                        self.draw_graph(ui, p);

                        ui.add_space(6.0);
                        let peak = self
                            .snapshot
                            .history
                            .iter()
                            .flat_map(|(d, u)| [*d, *u])
                            .fold(0.0_f64, f64::max);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("60s ago").size(11.0).color(p.muted));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new("Now").size(11.0).color(p.muted));
                                if peak > 0.0 {
                                    ui.add_space(12.0);
                                    ui.label(
                                        RichText::new(format!("Peak {}", format_speed(peak, bits)))
                                            .size(11.0)
                                            .color(p.muted),
                                    );
                                }
                            });
                        });
                    });

                ui.add_space(18.0);

                // Applications section
                let query = self.search.trim().to_lowercase();
                let mut rows: Vec<(String, u64, u64, f64, u64)> = self
                    .snapshot
                    .apps
                    .iter()
                    .filter(|(name, _)| query.is_empty() || name.to_lowercase().contains(&query))
                    .map(|(name, usage)| {
                        let total = usage.download.saturating_add(usage.upload);
                        let speed = usage.down_speed + usage.up_speed;
                        (name.clone(), usage.download, usage.upload, speed, total)
                    })
                    .collect();

                rows.sort_by(|a, b| {
                    let ord = match self.sort_col {
                        SortColumn::Name => a.0.to_lowercase().cmp(&b.0.to_lowercase()),
                        SortColumn::Download => a.1.cmp(&b.1),
                        SortColumn::Upload => a.2.cmp(&b.2),
                        SortColumn::Speed => a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal),
                        SortColumn::Total => a.4.cmp(&b.4),
                    };
                    if self.sort_desc { ord.reverse() } else { ord }
                });

                let max_total = rows.iter().map(|r| r.4).max().unwrap_or(1).max(1);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Applications").size(15.0).strong().color(p.text));
                    Frame::none()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0_f32, p.line))
                        .rounding(Rounding::same(999.0))
                        .inner_margin(Margin::symmetric(8.0, 2.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(rows.len().to_string())
                                    .size(11.0)
                                    .color(p.muted),
                            );
                        });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_sized(
                            [220.0, 30.0],
                            TextEdit::singleline(&mut self.search)
                                .hint_text("Search applications"),
                        );
                    });
                });

                ui.add_space(10.0);

                // Table header
                ui.horizontal(|ui| {
                    let w = ui.available_width();
                    let cols = [w * 0.40, w * 0.15, w * 0.15, w * 0.15, w * 0.15];
                    for (idx, (label, col)) in [
                        ("Application", SortColumn::Name),
                        ("Download", SortColumn::Download),
                        ("Upload", SortColumn::Upload),
                        ("Speed", SortColumn::Speed),
                        ("Total", SortColumn::Total),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let align = if idx == 0 { Align::LEFT } else { Align::RIGHT };
                        ui.allocate_ui_with_layout(
                            Vec2::new(cols[idx], 22.0),
                            Layout::left_to_right(align),
                            |ui| {
                                let text = RichText::new(self.sort_label(label, col))
                                    .size(12.0)
                                    .color(p.muted);
                                if ui.add(egui::Label::new(text).sense(Sense::click())).clicked() {
                                    self.toggle_sort(col);
                                }
                            },
                        );
                    }
                });

                ui.separator();

                if rows.is_empty() {
                    ui.add_space(32.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("Waiting for network activity")
                                .size(13.0)
                                .color(p.muted),
                        );
                    });
                } else {
                    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        let w = ui.available_width();
                        let cols = [w * 0.40, w * 0.15, w * 0.15, w * 0.15, w * 0.15];

                        for (name, dl, ul, speed, total) in rows {
                            let ratio = (total as f32 / max_total as f32).clamp(0.0, 1.0);
                            let (row_rect, _) =
                                ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::hover());

                            // Subtle proportional usage bar
                            if ratio > 0.0 {
                                let bar_rect = Rect::from_min_size(
                                    Pos2::new(row_rect.left(), row_rect.bottom() - 2.0),
                                    Vec2::new(row_rect.width() * ratio, 1.5),
                                );
                                ui.painter()
                                    .rect_filled(bar_rect, Rounding::same(1.0), p.green.linear_multiply(0.35));
                            }

                            let mut x = row_rect.left();
                            let values = [
                                (name, p.text, Align2::LEFT_CENTER),
                                (format_bytes(dl), p.green, Align2::RIGHT_CENTER),
                                (format_bytes(ul), p.blue, Align2::RIGHT_CENTER),
                                (format_speed(speed, bits), p.muted, Align2::RIGHT_CENTER),
                                (format_bytes(total), p.text, Align2::RIGHT_CENTER),
                            ];
                            for (i, (text, color, align)) in values.into_iter().enumerate() {
                                let anchor_x = if i == 0 { x + 2.0 } else { x + cols[i] - 4.0 };
                                ui.painter().text(
                                    Pos2::new(anchor_x, row_rect.center().y),
                                    align,
                                    text,
                                    FontId::proportional(13.0),
                                    color,
                                );
                                x += cols[i];
                            }

                            ui.painter().line_segment(
                                [
                                    Pos2::new(row_rect.left(), row_rect.bottom()),
                                    Pos2::new(row_rect.right(), row_rect.bottom()),
                                ],
                                Stroke::new(1.0_f32, p.line.linear_multiply(0.6)),
                            );
                        }
                    });
                }
            });

        self.draw_settings(ctx, p);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.engine.stop();
    }
}

fn metric(ui: &mut egui::Ui, label: &str, value: &str, color: Color32, muted: Color32) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(12.0).color(muted));
        ui.label(RichText::new(value).size(16.0).strong().color(color));
    });
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= 1024.0 && idx < UNITS.len() - 1 {
        val /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.1} {}", val, UNITS[idx])
    }
}

fn format_speed(bytes_per_sec: f64, bits: bool) -> String {
    let (mut val, units) = if bits {
        (bytes_per_sec * 8.0, ["b/s", "Kb/s", "Mb/s", "Gb/s", "Tb/s"])
    } else {
        (bytes_per_sec, ["B/s", "KB/s", "MB/s", "GB/s", "TB/s"])
    };
    let mut idx = 0;
    while val >= 1000.0 && idx < units.len() - 1 {
        val /= 1000.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{:.0} {}", val, units[0])
    } else {
        format!("{:.1} {}", val, units[idx])
    }
}
