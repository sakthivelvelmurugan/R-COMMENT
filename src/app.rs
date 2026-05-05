use eframe::egui::{self};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::api::call_openai;
use crate::config;

#[derive(PartialEq, Clone)]
enum AppState {
    Idle,
    Loading,
    Done,
    Error(String),
}

pub struct CodeCommenterApp {
    api_key: String,
    api_key_configured: bool,
    source_code: String,
    commented_code: String,
    state: Arc<Mutex<AppState>>,
    result_buffer: Arc<Mutex<Option<Result<String, String>>>>,
    languages: Vec<&'static str>,
    selected_lang_idx: usize,
    // Settings dialog state
    show_api_key_dialog: bool,
    api_key_input_buffer: String,
    api_key_error: Option<String>,
}

impl CodeCommenterApp {
    pub fn new(api_key: String) -> Self {
        let api_key_configured = !api_key.is_empty();
        Self {
            api_key: api_key.clone(),
            api_key_configured,
            source_code: String::new(),
            commented_code: String::new(),
            state: Arc::new(Mutex::new(AppState::Idle)),
            result_buffer: Arc::new(Mutex::new(None)),
            languages: vec![
                "Python", "JavaScript", "TypeScript", "Rust", "Java", "C++", "C", "Go", "C#",
                "Ruby", "Kotlin", "Swift",
            ],
            selected_lang_idx: 0,
            show_api_key_dialog: !api_key_configured,
            api_key_input_buffer: String::new(),
            api_key_error: None,
        }
    }

    fn request_comments(&self) {
        if self.api_key.is_empty() {
            *self.state.lock().unwrap() = AppState::Error("API key not configured".to_string());
            return;
        }

        let api_key = self.api_key.clone();
        let language = self.languages[self.selected_lang_idx].to_string();
        let code = self.source_code.clone();
        let state = Arc::clone(&self.state);
        let result_buf = Arc::clone(&self.result_buffer);

        *state.lock().unwrap() = AppState::Loading;

        thread::spawn(move || {
            let result = call_openai(&api_key, &language, &code);
            *result_buf.lock().unwrap() = Some(result);
        });
    }

    fn poll_result(&mut self) {
        if let Some(result) = self.result_buffer.lock().unwrap().take() {
            match result {
                Ok(text) => {
                    self.commented_code = text;
                    *self.state.lock().unwrap() = AppState::Done;
                }
                Err(e) => {
                    *self.state.lock().unwrap() = AppState::Error(e);
                }
            }
        }
    }

    fn save_api_key(&mut self, api_key: &str) -> bool {
        if api_key.is_empty() {
            self.api_key_error = Some("API key cannot be empty".to_string());
            return false;
        }

        match config::save_api_key(api_key) {
            Ok(_) => {
                self.api_key = api_key.to_string();
                self.api_key_configured = true;
                self.show_api_key_dialog = false;
                self.api_key_input_buffer.clear();
                self.api_key_error = None;
                true
            }
            Err(e) => {
                self.api_key_error = Some(format!("Failed to save API key: {}", e));
                false
            }
        }
    }
}

impl Default for CodeCommenterApp {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl eframe::App for CodeCommenterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_result();

        // Force dark mode visuals (matches JavaFX dark theme)
        ctx.set_visuals(egui::Visuals::dark());

        egui::CentralPanel::default().show(ctx, |ui| {

            // ── Title & Settings bar ───────────────────────────────────────
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.heading("R-COMMENT");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Settings button
                    if ui.button("⚙️ Settings").clicked() {
                        self.show_api_key_dialog = true;
                    }
                    
                    // Status indicator
                    if self.api_key_configured {
                        ui.label(
                            egui::RichText::new("✓ API Key Configured")
                                .color(egui::Color32::from_rgb(80, 200, 120))
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("⚠ API Key Not Set")
                                .color(egui::Color32::from_rgb(220, 180, 80))
                        );
                    }
                });
            });
            ui.separator();
            ui.add_space(4.0);

            // ── Language selector ──────────────────────────────────────────
            ui.horizontal(|ui| {
                ui.label("Language:");
                egui::ComboBox::from_id_source("lang")
                    .selected_text(self.languages[self.selected_lang_idx])
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for (i, lang) in self.languages.iter().enumerate() {
                            ui.selectable_value(&mut self.selected_lang_idx, i, *lang);
                        }
                    });
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            // ── Two-pane editor (mirrors JavaFX HBox split) ────────────────
            let available_height = ui.available_height() - 48.0; // reserve bottom bar

            ui.columns(2, |cols| {
                // Left pane — source code input
                cols[0].label("Source Code");
                cols[0].add_space(4.0);
                egui::ScrollArea::vertical()
                    .id_source("input_scroll")
                    .max_height(available_height)
                    .show(&mut cols[0], |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.source_code)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("Paste your code here...")
                                .desired_rows(24)
                                .desired_width(f32::INFINITY)
                                .code_editor(),
                        );
                    });

                // Right pane — AI commented output
                cols[1].label("AI Comments");
                cols[1].add_space(4.0);
                egui::ScrollArea::vertical()
                    .id_source("output_scroll")
                    .max_height(available_height)
                    .show(&mut cols[1], |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.commented_code)
                                .font(egui::TextStyle::Monospace)
                                .hint_text("AI comments will appear here...")
                                .desired_rows(24)
                                .desired_width(f32::INFINITY)
                                .code_editor()
                                .interactive(true),
                        );
                    });
            });

            ui.separator();
            ui.add_space(4.0);

            // ── Bottom bar: button + status ────────────────────────────────
            ui.horizontal(|ui| {
                let state = self.state.lock().unwrap().clone();
                let is_loading = state == AppState::Loading;

                // Generate / Retry button
                let btn_label = match &state {
                    AppState::Done => "Generate Again",
                    AppState::Error(_) => "Retry",
                    _ => "Generate Comments",
                };

                if ui
                    .add_enabled(!is_loading, egui::Button::new(btn_label))
                    .clicked()
                {
                    self.request_comments();
                }

                ui.add_space(12.0);

                // Status message
                match &state {
                    AppState::Idle => {}
                    AppState::Loading => {
                        ui.spinner();
                        ui.label("Generating comments...");
                        ctx.request_repaint(); // keep spinner animating
                    }
                    AppState::Done => {
                        ui.label(
                            egui::RichText::new("✓ Comments generated!")
                                .color(egui::Color32::from_rgb(80, 200, 120)),
                        );
                    }
                    AppState::Error(e) => {
                        ui.label(
                            egui::RichText::new(format!("❌ {e}"))
                                .color(egui::Color32::from_rgb(220, 80, 80)),
                        );
                    }
                }
            });
        });

        // ── API Key Dialog ─────────────────────────────────────────────────
        if self.show_api_key_dialog {
            let mut open = self.show_api_key_dialog;
            egui::Window::new("Configure API Key")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(400.0)
                .show(ctx, |ui| {
                    ui.vertical(|ui| {
                        if self.api_key_configured {
                            ui.label(
                                egui::RichText::new("✓ API key is currently configured")
                                    .color(egui::Color32::from_rgb(80, 200, 120))
                            );
                            ui.label("Enter a new API key to update it:");
                        } else {
                            ui.label("Your API key is not configured.");
                            ui.label("Please enter your OpenAI API key:");
                        }

                        ui.add_space(8.0);

                        ui.label("API Key:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.api_key_input_buffer)
                                .password(true)
                                .hint_text("sk-...")
                                .desired_width(f32::INFINITY),
                        );

                        if let Some(error) = &self.api_key_error {
                            ui.label(
                                egui::RichText::new(error)
                                    .color(egui::Color32::from_rgb(220, 80, 80))
                            );
                        }

                        ui.add_space(12.0);

                        ui.horizontal(|ui| {
                            if ui.button("Save").clicked() {
                                let api_key = self.api_key_input_buffer.clone();
                                self.save_api_key(&api_key);
                            }
                            if ui.button("Cancel").clicked() {
                                self.show_api_key_dialog = false;
                                self.api_key_input_buffer.clear();
                                self.api_key_error = None;
                            }
                        });
                    });
                });
            self.show_api_key_dialog = open;
        }
    }
}