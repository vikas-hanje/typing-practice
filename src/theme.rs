use eframe::egui;

pub struct Theme {
    pub bg: egui::Color32,
    pub untyped: egui::Color32,
    pub correct: egui::Color32,
    pub incorrect: egui::Color32,
    pub accent: egui::Color32,
    pub outline: egui::Color32,
    pub key_bg: egui::Color32,
    pub key_active: egui::Color32,
    pub is_dark: bool,
}

impl Theme {
    pub fn dark() -> Self {
        Self {
            bg: egui::Color32::from_rgb(0x1E, 0x1E, 0x2E),
            untyped: egui::Color32::from_rgb(0x64, 0x66, 0x69),
            correct: egui::Color32::from_rgb(0xD1, 0xD0, 0xC5),
            incorrect: egui::Color32::from_rgb(0xCA, 0x47, 0x54),
            accent: egui::Color32::from_rgb(0xE2, 0xB7, 0x14), // Amber
            outline: egui::Color32::from_rgb(0x31, 0x32, 0x44),
            key_bg: egui::Color32::from_rgb(0x28, 0x28, 0x3D),
            key_active: egui::Color32::from_rgb(0xE2, 0xB7, 0x14),
            is_dark: true,
        }
    }

    pub fn light() -> Self {
        Self {
            bg: egui::Color32::from_rgb(0xF4, 0xF1, 0xE8),
            untyped: egui::Color32::from_rgb(0x91, 0x8E, 0x84),
            correct: egui::Color32::from_rgb(0x34, 0x36, 0x31),
            incorrect: egui::Color32::from_rgb(0xE4, 0x56, 0x49),
            accent: egui::Color32::from_rgb(0x2F, 0x75, 0x68),
            outline: egui::Color32::from_rgb(0xD8, 0xD4, 0xCA),
            key_bg: egui::Color32::from_rgb(0xE9, 0xE6, 0xDE),
            key_active: egui::Color32::from_rgb(0x2F, 0x75, 0x68),
            is_dark: false,
        }
    }
}

pub fn setup_visuals(ctx: &egui::Context, theme: &Theme) {
    let mut visuals = if theme.is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = theme.bg;
    visuals.window_fill = theme.bg;
    visuals.widgets.noninteractive.bg_fill = theme.bg;
    visuals.widgets.inactive.bg_fill = theme.bg;
    visuals.widgets.hovered.bg_fill = theme.bg;
    visuals.widgets.active.bg_fill = theme.bg;

    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
    visuals.widgets.active.bg_stroke = egui::Stroke::NONE;

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(28.0, egui::FontFamily::Monospace),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(32.0, egui::FontFamily::Monospace),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(18.0, egui::FontFamily::Monospace),
    );
    ctx.set_style(style);
}
