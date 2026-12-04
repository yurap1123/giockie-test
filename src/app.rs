use eframe::egui;

pub struct GiockieTestApp {
    pub master_opacity: f32,
    pub status_text: String,
}

impl Default for GiockieTestApp {
    fn default() -> Self {
        Self {
            master_opacity: 1.0,
            status_text: "Ready (wgpu backend)".to_owned(),
        }
    }
}

impl eframe::App for GiockieTestApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("giockie-test Prototype");
            ui.label(&self.status_text);
            ui.add(egui::Slider::new(&mut self.master_opacity, 0.0..=1.0).text("Master Opacity"));
        });
    }
}