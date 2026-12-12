use eframe::egui;
use crate::engine::{Engine, TestMode, TypingState};
use crate::words::get_random_words;
use crate::theme::{Theme, setup_visuals};

pub struct TypingApp {
    engine: Engine,
    theme: Theme,
    selected_mode_idx: usize,
    modes: Vec<TestMode>,
}

impl TypingApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = Theme::dark();
        setup_visuals(&cc.egui_ctx, &theme);

        let modes = vec![
            TestMode::Words(15),
            TestMode::Words(30),
            TestMode::Words(50),
            TestMode::Timed(1),
            TestMode::Timed(2),
            TestMode::Timed(3),
        ];
        let selected_mode_idx = 1; // Default to 30 words
        let mode = modes[selected_mode_idx];
        let target_text = Self::generate_text(mode);
        
        Self {
            engine: Engine::new(mode, target_text),
            theme,
            selected_mode_idx,
            modes,
        }
    }

    fn generate_text(mode: TestMode) -> String {
        match mode {
            TestMode::Words(n) => get_random_words(n).join(" "),
            TestMode::Timed(_) => get_random_words(100).join(" "), // Large buffer for timed
        }
    }

    fn reset(&mut self) {
        let mode = self.modes[self.selected_mode_idx];
        let target_text = Self::generate_text(mode);
        self.engine = Engine::new(mode, target_text);
    }
}

impl eframe::App for TypingApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle global shortcuts
        if ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Tab)) {
            self.reset();
        }

        // Handle typing input
        if self.engine.state != TypingState::Finished {
            ctx.input(|i| {
                for event in &i.events {
                    match event {
                        egui::Event::Text(text) => {
                            for c in text.chars() {
                                self.engine.push_char(c);
                            }
                        }
                        egui::Event::Key { key, pressed: true, modifiers, .. } => {
                            if *key == egui::Key::Backspace {
                                if modifiers.ctrl || modifiers.command {
                                    self.engine.pop_word();
                                } else {
                                    self.engine.pop_char();
                                }
                            }
                        }
                        _ => {}
                    }
                }
            });
        }

        // Periodic check for timed mode
        if self.engine.state == TypingState::Running {
            self.engine.check_completion();
            ctx.request_repaint(); // Keep timer ticking
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(50.0);

                // Mode Selector
                if self.engine.state == TypingState::Idle {
                    ui.horizontal(|ui| {
                        ui.set_max_width(800.0);
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let mut clicked_idx = None;
                            for idx in 0..self.modes.len() {
                                let mode = self.modes[idx];
                                let label = match mode {
                                    TestMode::Words(n) => format!("{} words", n),
                                    TestMode::Timed(m) => format!("{} min", m),
                                };
                                
                                let color = if idx == self.selected_mode_idx {
                                    self.theme.accent
                                } else {
                                    self.theme.untyped
                                };

                                if ui.add(egui::Button::new(egui::RichText::new(label).color(color).size(18.0)).frame(false)).clicked() {
                                    clicked_idx = Some(idx);
                                }
                            }

                            if let Some(idx) = clicked_idx {
                                self.selected_mode_idx = idx;
                                self.reset();
                            }
                        });
                    });
                } else {
                    ui.add_space(40.0); // Maintain spacing
                }

                ui.add_space(100.0);

                if self.engine.state == TypingState::Finished {
                    // Results Screen
                    ui.heading(egui::RichText::new("results").color(self.theme.accent));
                    ui.add_space(30.0);

                    ui.horizontal(|ui| {
                        ui.set_max_width(800.0);
                        let wpm = self.engine.net_wpm();
                        let raw = self.engine.raw_wpm();
                        let acc = self.engine.accuracy();
                        let time = self.engine.elapsed_time().as_secs();

                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("wpm").color(self.theme.untyped).size(20.0));
                            ui.label(egui::RichText::new(format!("{:.0}", wpm)).color(self.theme.accent).size(48.0));
                        });
                        ui.add_space(50.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("acc").color(self.theme.untyped).size(20.0));
                            ui.label(egui::RichText::new(format!("{:.0}%", acc)).color(self.theme.accent).size(48.0));
                        });
                        ui.add_space(50.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("raw").color(self.theme.untyped).size(20.0));
                            ui.label(egui::RichText::new(format!("{:.0}", raw)).color(self.theme.accent).size(48.0));
                        });
                        ui.add_space(50.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new("time").color(self.theme.untyped).size(20.0));
                            ui.label(egui::RichText::new(format!("{}s", time)).color(self.theme.accent).size(48.0));
                        });
                    });
                } else {
                    // Live Stats
                    if self.engine.state == TypingState::Running {
                        let label = match self.engine.mode {
                            TestMode::Words(_) => {
                                let typed = self.engine.user_input.split_whitespace().count();
                                let total = self.engine.target_text.split_whitespace().count();
                                format!("{}/{}", typed, total)
                            }
                            TestMode::Timed(m) => {
                                let remaining = (m * 60).saturating_sub(self.engine.elapsed_time().as_secs());
                                format!("{}:{:02}", remaining / 60, remaining % 60)
                            }
                        };
                        ui.label(egui::RichText::new(label).color(self.theme.accent).size(24.0));
                    } else {
                        ui.add_space(34.0);
                    }

                    ui.add_space(20.0);

                    // Typing Area
                    let mut job = egui::text::LayoutJob::default();
                    job.wrap.max_width = 800.0;
                    job.wrap.break_anywhere = false;
                    job.justify = false;

                    let target_chars: Vec<char> = self.engine.target_text.chars().collect();
                    let user_chars: Vec<char> = self.engine.user_input.chars().collect();

                    for i in 0..target_chars.len() {
                        let c = target_chars[i];
                        let color = if i < user_chars.len() {
                            if user_chars[i] == c {
                                self.theme.correct
                            } else {
                                self.theme.incorrect
                            }
                        } else {
                            self.theme.untyped
                        };

                        let text = if i < user_chars.len() && user_chars[i] != c && c == ' ' {
                            // Highlight missed spaces
                            "_"
                        } else {
                            // Use the character itself
                            // We need to handle how characters are displayed
                            // For simplicity, we just use the char as string
                            &self.engine.target_text[i..i+1]
                        };

                        job.append(
                            text,
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::monospace(28.0),
                                color,
                                ..Default::default()
                            },
                        );
                    }

                    ui.label(job);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(50.0);
                    ui.label(egui::RichText::new("tab to restart").color(self.theme.untyped).size(16.0));
                });
            });
        });
    }
}
