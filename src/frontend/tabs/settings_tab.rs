use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GlobalTheme {
    Dark,
    Light,
}

impl GlobalTheme {
    pub fn apply(self, ctx: &egui::Context) {
        match self {
            Self::Dark => ctx.set_visuals(egui::Visuals::dark()),
            Self::Light => ctx.set_visuals(egui::Visuals::light()),
        }
    }
}

pub fn render(ui: &mut egui::Ui, theme: &mut GlobalTheme) {
    ui.heading("Settings");
    ui.label("Choose a global color theme for the full front end.");
    ui.add_space(10.0);

    let mut theme_changed = false;
    theme_changed |= ui.radio_value(theme, GlobalTheme::Dark, "Dark").changed();
    theme_changed |= ui.radio_value(theme, GlobalTheme::Light, "Light").changed();

    if theme_changed {
        theme.apply(ui.ctx());
    }
}