use crate::service::{AppState, Status};
use eframe::egui;
use std::sync::{Arc, Mutex};

pub struct LinFlowApp {
    state: Arc<Mutex<AppState>>,
}

impl LinFlowApp {
    pub fn new(cc: &eframe::CreationContext<'_>, state: Arc<Mutex<AppState>>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = egui::Color32::from_black_alpha(240);
        visuals.panel_fill = egui::Color32::from_black_alpha(240);
        cc.egui_ctx.set_visuals(visuals);

        Self { state }
    }
}

impl eframe::App for LinFlowApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (status, text) = {
            let s = self.state.lock().unwrap();
            (s.status.clone(), s.text.clone())
        };

        // If Idle, we could be invisible, but let's show a minimal pill for feedback.
        // We use a CentralPanel with transparency to fill the window,
        // but the window itself is transparent.

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                // Center horizontally, bottom vertically with margin
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);

                    match &status {
                        Status::Recording => {
                            // Animation
                            let time = ctx.input(|i| i.time);
                            let pulse = ((time * 5.0).sin().abs() * 0.5 + 0.5) as f32;
                            let size = 20.0 * pulse;

                            let (rect, _) = ui
                                .allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                rect.center(),
                                size,
                                egui::Color32::from_rgb(255, 50, 50),
                            );

                            ui.add_space(5.0);
                            ui.heading("Listening...");
                        }
                        Status::Transcribing => {
                            ui.add_space(10.0);
                            ui.spinner();
                            ui.label("Thinking...");
                        }
                        Status::Error(e) => {
                            ui.colored_label(egui::Color32::RED, format!("Error: {}", e));
                        }
                        Status::Loading => {
                            ui.spinner();
                            ui.label("Loading Model...");
                        }
                        Status::Idle => {
                            // Show last text result if any
                            if !text.is_empty() {
                                ui.label(egui::RichText::new(&text).italics());
                            } else {
                                ui.label("Hold Super to speak");
                            }
                        }
                    }
                });
            });

        // Repaint constantly during recording for animation
        if matches!(status, Status::Recording) {
            ctx.request_repaint();
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0] // Transparent
    }
}
