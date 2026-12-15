use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "RustDesk",
        options,
        Box::new(|_cc| {
            Ok(Box::new(MyApp::default()))
        }),
    )
}

#[derive(Default)]
struct MyApp {
    counter: i32,
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Witaj w RustDesk!");
            ui.separator();
            ui.label("Moja pierwsza aplikacja w egui");
            if ui.button("Kliknij mnie").clicked() {
                self.counter += 1;
            }
            ui.label(format!("Liczba kliknięć: {}", self.counter));
        });
    }
}
