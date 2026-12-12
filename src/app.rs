use crate::engine::{Engine, TestMode, TypingState};
use crate::theme::{setup_visuals, Theme};
use crate::words::get_random_words;
use eframe::egui;
use std::collections::HashSet;
use std::time::{Duration, Instant};

pub struct TypingApp {
    engine: Engine,
    theme: Theme,
    is_dark: bool,
    // Active mode settings
    word_presets: Vec<usize>,
    time_presets: Vec<u64>,
    active_mode: TestMode,
    // Custom inputs
    editing_custom_words: bool,
    custom_words_text: String,
    editing_custom_time: bool,
    custom_time_text: String,
    // Keyboard tracking
    pressed_keys: HashSet<String>,
    last_key_press_time: Option<(String, Instant)>,
}

impl TypingApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let is_dark = true;
        let theme = Theme::dark();
        setup_visuals(&cc.egui_ctx, &theme);

        let word_presets = vec![15, 30, 50];
        let time_presets = vec![1, 2, 3];
        let active_mode = TestMode::Words(30);
        let target_text = Self::generate_text(active_mode);

        Self {
            engine: Engine::new(active_mode, target_text),
            theme,
            is_dark,
            word_presets,
            time_presets,
            active_mode,
            editing_custom_words: false,
            custom_words_text: "60".to_string(),
            editing_custom_time: false,
            custom_time_text: "5".to_string(),
            pressed_keys: HashSet::new(),
            last_key_press_time: None,
        }
    }

    fn generate_text(mode: TestMode) -> String {
        match mode {
            TestMode::Words(n) => get_random_words(n).join(" "),
            TestMode::Timed(_) => get_random_words(50).join(" "),
        }
    }

    fn reset_with_mode(&mut self, mode: TestMode) {
        self.active_mode = mode;
        let target_text = Self::generate_text(mode);
        self.engine = Engine::new(mode, target_text);
        self.editing_custom_words = false;
        self.editing_custom_time = false;
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.is_dark = !self.is_dark;
        self.theme = if self.is_dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        setup_visuals(ctx, &self.theme);
    }
}

impl eframe::App for TypingApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Clean up key highlights after 150ms
        if let Some((_, time)) = self.last_key_press_time {
            if time.elapsed() > Duration::from_millis(150) {
                self.last_key_press_time = None;
                self.pressed_keys.clear();
            } else {
                ctx.request_repaint();
            }
        }

        // Global restart shortcut - ONLY TAB
        if ctx.input(|i| i.key_pressed(egui::Key::Tab)) {
            self.reset_with_mode(self.active_mode);
        }

        // Handle keyboard input
        if self.engine.state != TypingState::Finished && !ctx.wants_keyboard_input() {
            ctx.input(|i| {
                for event in &i.events {
                    match event {
                        egui::Event::Text(text) => {
                            for c in text.chars() {
                                self.engine.push_char(c);
                                let key_str = c.to_uppercase().to_string();
                                self.pressed_keys.insert(key_str.clone());
                                self.last_key_press_time = Some((key_str, Instant::now()));
                            }
                        }
                        egui::Event::Key {
                            key,
                            pressed: true,
                            modifiers,
                            ..
                        } => {
                            let key_name = format!("{:?}", key).to_uppercase();
                            self.pressed_keys.insert(key_name.clone());
                            self.last_key_press_time = Some((key_name, Instant::now()));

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

        // Continuous word generation for Timed Mode
        if let TestMode::Timed(_) = self.engine.mode {
            if self.engine.state == TypingState::Running {
                let remaining_chars = self
                    .engine
                    .target_text
                    .len()
                    .saturating_sub(self.engine.user_input.len());
                if remaining_chars < 100 {
                    let more_words = get_random_words(30).join(" ");
                    self.engine.append_target_text(&more_words);
                }
            }
        }

        // Running timer check
        if self.engine.state == TypingState::Running {
            self.engine.check_completion();
            ctx.request_repaint();
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            let panel_size = ui.available_size();
            ui.allocate_ui_with_layout(
                panel_size,
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), 58.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            let mut selected_mode = None;
                            ui.allocate_ui_with_layout(
                                egui::vec2(360.0, 58.0),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.vertical(|ui| {
                                        // Word Count Line
                                        ui.horizontal(|ui| {
                                            let is_words_mode =
                                                matches!(self.active_mode, TestMode::Words(_));
                                            ui.label(
                                                egui::RichText::new("words:")
                                                    .color(if is_words_mode {
                                                        self.theme.accent
                                                    } else {
                                                        self.theme.untyped
                                                    })
                                                    .size(16.0),
                                            );
                                            for &count in &self.word_presets {
                                                let is_active =
                                                    self.active_mode == TestMode::Words(count);
                                                let color = if is_active {
                                                    self.theme.accent
                                                } else {
                                                    self.theme.untyped
                                                };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            egui::RichText::new(count.to_string())
                                                                .color(color)
                                                                .size(16.0),
                                                        )
                                                        .stroke(egui::Stroke::new(
                                                            1.0_f32,
                                                            self.theme.outline,
                                                        ))
                                                        .corner_radius(4.0),
                                                    )
                                                    .clicked()
                                                {
                                                    selected_mode = Some(TestMode::Words(count));
                                                }
                                            }
                                            if self.editing_custom_words {
                                                let response = ui.add(
                                                    egui::TextEdit::singleline(
                                                        &mut self.custom_words_text,
                                                    )
                                                    .desired_width(40.0)
                                                    .font(egui::FontId::monospace(14.0)),
                                                );
                                                if response.lost_focus()
                                                    || ui.input(|i| i.key_pressed(egui::Key::Enter))
                                                {
                                                    if let Ok(val) = self
                                                        .custom_words_text
                                                        .trim()
                                                        .parse::<usize>()
                                                    {
                                                        if val > 0 {
                                                            selected_mode =
                                                                Some(TestMode::Words(val));
                                                        }
                                                    }
                                                    self.editing_custom_words = false;
                                                }
                                            } else {
                                                let is_custom = match self.active_mode {
                                                    TestMode::Words(n) => {
                                                        !self.word_presets.contains(&n)
                                                    }
                                                    _ => false,
                                                };
                                                let label = match self.active_mode {
                                                    TestMode::Words(n) if is_custom => {
                                                        format!("custom ({})", n)
                                                    }
                                                    _ => "custom".to_string(),
                                                };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            egui::RichText::new(label)
                                                                .color(if is_custom {
                                                                    self.theme.accent
                                                                } else {
                                                                    self.theme.untyped
                                                                })
                                                                .size(16.0),
                                                        )
                                                        .stroke(egui::Stroke::new(
                                                            1.0_f32,
                                                            self.theme.outline,
                                                        ))
                                                        .corner_radius(4.0),
                                                    )
                                                    .clicked()
                                                {
                                                    self.editing_custom_words = true;
                                                    self.editing_custom_time = false;
                                                }
                                            }
                                        });
                                        // Timed Mode Line
                                        ui.horizontal(|ui| {
                                            let is_timed_mode =
                                                matches!(self.active_mode, TestMode::Timed(_));
                                            ui.label(
                                                egui::RichText::new("time: ")
                                                    .color(if is_timed_mode {
                                                        self.theme.accent
                                                    } else {
                                                        self.theme.untyped
                                                    })
                                                    .size(16.0),
                                            );
                                            for &mins in &self.time_presets {
                                                let is_active =
                                                    self.active_mode == TestMode::Timed(mins);
                                                let color = if is_active {
                                                    self.theme.accent
                                                } else {
                                                    self.theme.untyped
                                                };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            egui::RichText::new(format!(
                                                                "{} min",
                                                                mins
                                                            ))
                                                            .color(color)
                                                            .size(16.0),
                                                        )
                                                        .stroke(egui::Stroke::new(
                                                            1.0_f32,
                                                            self.theme.outline,
                                                        ))
                                                        .corner_radius(4.0),
                                                    )
                                                    .clicked()
                                                {
                                                    selected_mode = Some(TestMode::Timed(mins));
                                                }
                                            }
                                            if self.editing_custom_time {
                                                let response = ui.add(
                                                    egui::TextEdit::singleline(
                                                        &mut self.custom_time_text,
                                                    )
                                                    .desired_width(40.0)
                                                    .font(egui::FontId::monospace(14.0)),
                                                );
                                                if response.lost_focus()
                                                    || ui.input(|i| i.key_pressed(egui::Key::Enter))
                                                {
                                                    if let Ok(val) =
                                                        self.custom_time_text.trim().parse::<u64>()
                                                    {
                                                        if val > 0 {
                                                            selected_mode =
                                                                Some(TestMode::Timed(val));
                                                        }
                                                    }
                                                    self.editing_custom_time = false;
                                                }
                                            } else {
                                                let is_custom = match self.active_mode {
                                                    TestMode::Timed(m) => {
                                                        !self.time_presets.contains(&m)
                                                    }
                                                    _ => false,
                                                };
                                                let label = match self.active_mode {
                                                    TestMode::Timed(m) if is_custom => {
                                                        format!("custom ({} min)", m)
                                                    }
                                                    _ => "custom".to_string(),
                                                };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            egui::RichText::new(label)
                                                                .color(if is_custom {
                                                                    self.theme.accent
                                                                } else {
                                                                    self.theme.untyped
                                                                })
                                                                .size(16.0),
                                                        )
                                                        .stroke(egui::Stroke::new(
                                                            1.0_f32,
                                                            self.theme.outline,
                                                        ))
                                                        .corner_radius(4.0),
                                                    )
                                                    .clicked()
                                                {
                                                    self.editing_custom_time = true;
                                                    self.editing_custom_words = false;
                                                }
                                            }
                                        });
                                    });
                                },
                            );

                            if let Some(mode) = selected_mode {
                                self.reset_with_mode(mode);
                            }

                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), 58.0),
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let theme_text = if self.is_dark {
                                        "☀ light"
                                    } else {
                                        "🌙 dark"
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(theme_text)
                                                    .color(self.theme.accent)
                                                    .size(16.0),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        self.toggle_theme(ctx);
                                    }
                                },
                            );
                        },
                    );

                    ui.add_space(40.0);

                    if self.engine.state == TypingState::Finished {
                        ui.add_space(20.0);
                        ui.heading(
                            egui::RichText::new("results")
                                .color(self.theme.accent)
                                .size(36.0),
                        );
                        ui.add_space(20.0);

                        let frame = egui::Frame::NONE
                            .stroke(egui::Stroke::new(1.5_f32, self.theme.outline))
                            .corner_radius(12.0_f32)
                            .inner_margin(egui::Margin::symmetric(40, 30));

                        let stats_region = ui.available_rect_before_wrap();
                        let stats_width = stats_region.width().min(700.0);
                        let stats_rect = egui::Rect::from_min_size(
                            egui::pos2(
                                ui.max_rect().center().x - stats_width / 2.0,
                                stats_region.min.y,
                            ),
                            egui::vec2(stats_width, 130.0),
                        );
                        ui.allocate_new_ui(
                            egui::UiBuilder::new()
                                .max_rect(stats_rect)
                                .layout(egui::Layout::top_down(egui::Align::Min)),
                            |ui| {
                                frame.show(ui, |ui| {
                                    ui.set_min_width((stats_width - 80.0).max(0.0));
                                    let metrics = [
                                        ("wpm", format!("{:.0}", self.engine.net_wpm())),
                                        ("acc", format!("{:.0}%", self.engine.accuracy())),
                                        ("raw", format!("{:.0}", self.engine.raw_wpm())),
                                        (
                                            "time",
                                            format!("{}s", self.engine.elapsed_time().as_secs()),
                                        ),
                                    ];

                                    ui.columns(4, |columns| {
                                        for (column, (label, value)) in
                                            columns.iter_mut().zip(metrics.iter())
                                        {
                                            column.with_layout(
                                                egui::Layout::top_down(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        egui::RichText::new(*label)
                                                            .color(self.theme.untyped)
                                                            .size(18.0),
                                                    );
                                                    ui.label(
                                                        egui::RichText::new(value)
                                                            .color(self.theme.accent)
                                                            .size(48.0),
                                                    );
                                                },
                                            );
                                        }
                                    });
                                });
                            },
                        );
                    } else {
                        // LIVE STATUS
                        if self.engine.state == TypingState::Running {
                            let label = match self.engine.mode {
                                TestMode::Words(_) => {
                                    let typed = self.engine.user_input.split_whitespace().count();
                                    let total = self.engine.target_text.split_whitespace().count();
                                    format!("{}/{}", typed, total)
                                }
                                TestMode::Timed(m) => {
                                    let remaining = (m * 60)
                                        .saturating_sub(self.engine.elapsed_time().as_secs());
                                    format!("{}:{:02}", remaining / 60, remaining % 60)
                                }
                            };
                            ui.label(
                                egui::RichText::new(label)
                                    .color(self.theme.accent)
                                    .size(22.0),
                            );
                        } else {
                            ui.add_space(26.0);
                        }

                        ui.add_space(10.0);

                        // SCROLLABLE TYPING CONTAINER (Fixed height)
                        let frame = egui::Frame::NONE
                            .stroke(egui::Stroke::new(1.5_f32, self.theme.outline))
                            .corner_radius(10.0_f32)
                            .inner_margin(egui::Margin::symmetric(24, 20));

                        frame.show(ui, |ui| {
                            ui.set_width(850.0);
                            ui.set_height(220.0); // Fixed height to prevent expansion

                            let mut job = egui::text::LayoutJob::default();
                            job.wrap.max_width = 800.0;
                            job.wrap.break_anywhere = false;
                            job.halign = egui::Align::Center;
                            job.justify = false;

                            let target_chars: Vec<char> = self.engine.target_text.chars().collect();
                            let user_chars: Vec<char> = self.engine.user_input.chars().collect();
                            let cursor_idx = user_chars.len();

                            for i in 0..target_chars.len() {
                                let c = target_chars[i];
                                let is_cursor = i == cursor_idx;

                                let color = if i < user_chars.len() {
                                    if user_chars[i] == c {
                                        self.theme.correct
                                    } else {
                                        self.theme.incorrect
                                    }
                                } else {
                                    self.theme.untyped
                                };

                                let display_char =
                                    if i < user_chars.len() && user_chars[i] != c && c == ' ' {
                                        "_"
                                    } else {
                                        &self.engine.target_text[i..i + 1]
                                    };

                                let underline = if is_cursor {
                                    egui::Stroke::new(2.5_f32, self.theme.accent)
                                } else {
                                    egui::Stroke::NONE
                                };

                                job.append(
                                    display_char,
                                    0.0,
                                    egui::TextFormat {
                                        font_id: egui::FontId::monospace(26.0),
                                        color,
                                        underline,
                                        background: egui::Color32::TRANSPARENT,
                                        ..Default::default()
                                    },
                                );
                            }

                            let galley = ui.painter().layout_job(job);
                            let cursor_y = galley
                                .pos_from_ccursor(egui::text::CCursor::new(cursor_idx))
                                .center()
                                .y;
                            let vertical_padding = ui.available_height() * 0.5;

                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .scroll_bar_visibility(
                                    egui::containers::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                )
                                .vertical_scroll_offset(cursor_y)
                                .show(ui, |ui| {
                                    ui.add_space(vertical_padding);
                                    let (text_rect, _) =
                                        ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                                    ui.painter().galley(
                                        text_rect.center_top(),
                                        galley.clone(),
                                        self.theme.untyped,
                                    );
                                    ui.add_space(vertical_padding);
                                });
                        });

                        ui.add_space(35.0);
                        // KEYBOARD AT BOTTOM HALF WITH OUTLINE
                        let kb_frame = egui::Frame::NONE
                            .stroke(egui::Stroke::new(1.0_f32, self.theme.outline))
                            .corner_radius(12.0_f32)
                            .inner_margin(egui::Margin::symmetric(20, 15));
                        let keyboard_width = ui.available_width().min(850.0);

                        let keyboard_region = ui.available_rect_before_wrap();
                        let keyboard_rect = egui::Rect::from_min_size(
                            egui::pos2(
                                ui.max_rect().center().x - keyboard_width / 2.0,
                                keyboard_region.min.y,
                            ),
                            egui::vec2(keyboard_width, 190.0),
                        );
                        ui.allocate_new_ui(
                            egui::UiBuilder::new()
                                .max_rect(keyboard_rect)
                                .layout(egui::Layout::top_down(egui::Align::Min)),
                            |ui| {
                                kb_frame.show(ui, |ui| {
                                    ui.set_min_width((keyboard_width - 40.0).max(0.0));
                                    self.render_keyboard(ui);
                                });
                            },
                        );
                    }

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                        ui.add_space(20.0);
                        ui.label(
                            egui::RichText::new("tab to restart")
                                .color(self.theme.untyped)
                                .size(15.0),
                        );
                    });
                },
            );
        });
    }
}

impl TypingApp {
    fn render_keyboard(&self, ui: &mut egui::Ui) {
        let rows = [
            vec!["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            vec!["A", "S", "D", "F", "G", "H", "J", "K", "L"],
            vec!["Z", "X", "C", "V", "B", "N", "M"],
            vec!["SPACE"],
        ];

        ui.vertical(|ui| {
            for row in &rows {
                ui.horizontal(|ui| {
                    let key_spacing = 6.0;
                    let total_row_width = row
                        .iter()
                        .map(|&k| if k == "SPACE" { 280.0 } else { 42.0 })
                        .sum::<f32>()
                        + (row.len().saturating_sub(1) as f32 * key_spacing);

                    let offset = (ui.available_width() - total_row_width).max(0.0) / 2.0;
                    ui.add_space(offset);

                    for &key_label in row {
                        let is_active = self.is_key_active(key_label);
                        let (bg_color, text_color) = if is_active {
                            (self.theme.key_active, self.theme.bg)
                        } else {
                            (self.theme.key_bg, self.theme.untyped)
                        };
                        let key_width = if key_label == "SPACE" { 280.0 } else { 42.0 };

                        egui::Frame::NONE
                            .fill(bg_color)
                            .stroke(egui::Stroke::new(1.0_f32, self.theme.outline))
                            .corner_radius(6.0_f32)
                            .show(ui, |ui| {
                                ui.set_width(key_width);
                                ui.set_height(36.0);
                                ui.centered_and_justified(|ui| {
                                    ui.label(
                                        egui::RichText::new(key_label)
                                            .color(text_color)
                                            .size(14.0)
                                            .strong(),
                                    );
                                });
                            });
                        ui.add_space(key_spacing);
                    }
                });
                ui.add_space(6.0);
            }
        });
    }

    fn is_key_active(&self, key_label: &str) -> bool {
        if self.pressed_keys.contains(key_label) {
            return true;
        }
        if let Some((ref last_key, _)) = self.last_key_press_time {
            if last_key == key_label {
                return true;
            }
        }
        false
    }
}
