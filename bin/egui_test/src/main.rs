use eframe::egui;

const CARD_BACKGROUND: egui::Color32 = egui::Color32::from_rgb(37, 52, 74);
const CARD_BACKGROUND_GREEN: egui::Color32 = egui::Color32::from_rgb(35, 55, 50);
const ACCENT_COLOR: egui::Color32 = egui::Color32::from_rgb(80, 150, 240);
const TEXT_COLOR: egui::Color32 = egui::Color32::from_rgb(230, 235, 245);

fn main() -> eframe::Result {
    let mut options = eframe::NativeOptions::default();

    options.viewport = egui::ViewportBuilder::default()
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([700.0, 500.0]);

    eframe::run_native(
        "RustDesk",
        options,
        Box::new(|_cc| {
            Ok(Box::new(MyApp::default()))
        }),
    )
}

// Dostępne strony aplikacji
#[derive(Default, PartialEq, Clone)]
enum Page {
    #[default]
    Dashboard,
    Settings,
    About,
}

// Główny stan aplikacji
#[derive(Default)]
struct MyApp {
    selected_page: Page,
    previous_page: Page,
    counter: i32,
    show_notifications: bool,
    page_animation_id: u64,
    page_transition_started: bool,
}

impl eframe::App for MyApp {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        // Górny pasek
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("RustDesk");

                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(egui::RichText::new("Wersja 0.1.0").color(TEXT_COLOR));
                    },
                );
            });
        });

        // Boczne menu
        egui::Panel::left("sidebar")
            .default_size(190.0)
            .show(ui, |ui| {
                ui.add_space(15.0);

                ui.heading("MENU");

                ui.add_space(15.0);

                if ui.selectable_label(
                    self.selected_page == Page::Dashboard,
                    egui::RichText::new("Dashboard").size(20.0).color(ACCENT_COLOR),
                ).clicked() {
                    self.selected_page = Page::Dashboard;
                }

                if ui.selectable_label(
                    self.selected_page == Page::Settings,
                    egui::RichText::new("Ustawienia").size(20.0).color(ACCENT_COLOR),
                ).clicked() {
                    self.selected_page = Page::Settings;
                }

                if ui.selectable_label(
                    self.selected_page == Page::About,
                    egui::RichText::new("O programie").size(20.0).color(ACCENT_COLOR),
                ).clicked() {
                    self.selected_page = Page::About;
                }

                ui.with_layout(
                    egui::Layout::bottom_up(egui::Align::LEFT),
                    |ui| {
                        ui.separator();
                        ui.label("RustDesk • 2026");
                    },
                );
            });

        if self.previous_page != self.selected_page {
            self.page_animation_id += 1;
            self.page_transition_started = false; // Zresetuj, aby wymusić nową animację
            self.previous_page = self.selected_page.clone();
        }

        // Główna zawartość
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add_space(15.0);

            let opacity = if self.page_animation_id == 0 {
                    1.0
                } else {
                    let op = ui.ctx().animate_bool_with_time(
                        egui::Id::unique(("page_transition", self.page_animation_id)),
                        self.page_transition_started,
                        0.25,
                        );

                    self.page_transition_started = true;
                    op
                };

            ui.set_opacity(opacity);

            match self.selected_page {
                Page::Dashboard => {
                    self.show_dashboard(ui);
                }
                Page::Settings => {
                    self.show_settings(ui);
                }
                Page::About => {
                    self.show_about(ui);
                }
            }
        });
    }
}

impl MyApp {
    // Dashboard
    fn show_dashboard(&mut self, ui: &mut egui::Ui) {
        ui.heading("Dashboard");

        ui.label("Witaj w swoim panelu!");

        ui.add_space(20.0);

        ui.horizontal(|ui| {
            Self::stat_card(ui, "Projekt", "RustDesk", "Twoja aplikacja");
            Self::stat_card(ui, "Wersja", "0.1.0", "Aktualna wersja");
            Self::stat_card(
                ui,
                "Kliknięcia",
                &self.counter.to_string(),
                "Licznik aktywności",
            );
        });

        ui.add_space(10.0);

        ui.horizontal(|ui| {
            // Pierwsza karta
            egui::Frame::new()
                .fill(CARD_BACKGROUND)
                .corner_radius(12)
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.set_min_width(200.0);
                    ui.set_min_height(120.0);
                    ui.heading("Kliknięcia");

                    let animated_counter = ui.ctx().animate_value_with_time(
                        egui::Id::unique("counter_animation"),
                        self.counter as f32,
                        0.3,
                    );

                    ui.label(
                        egui::RichText::new(format!("{:.1}", animated_counter))
                            .color(ACCENT_COLOR)
                            .size(30.0)
                            .strong()
                    );

                    if ui.button("Zwiększ").clicked() {
                        self.counter += 1;
                    }
                });

            // Druga karta
            egui::Frame::new()
                .fill(CARD_BACKGROUND_GREEN)
                .corner_radius(12)
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.heading("Status");
                    ui.heading("Aktywny");
                    ui.label("Wszystko działa poprawnie.");
                });
        });

        ui.add_space(25.0);

        ui.heading("Interakcje");

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());

            ui.label("Przetestuj licznik:");

            ui.horizontal(|ui| {
                if ui.button("➖ Odejmij").clicked() {
                    self.counter -= 1;
                }

                if ui.button("➕ Dodaj").clicked() {
                    self.counter += 1;
                }

                if ui.button("Resetuj").clicked() {
                    self.counter = 0;
                }
            });

            ui.add_space(10.0);

            ui.heading(format!("Wynik: {}", self.counter));
        });

        ui.add_space(20.0);

        ui.heading("Ostatnia aktywność");

        ui.group(|ui| {
            ui.label("✓  Uruchomiono aplikację");
            ui.separator();
            ui.label("✓  Załadowano Dashboard");
            ui.separator();
            ui.label("✓  Interfejs gotowy do pracy");
        });
    }

    // Pojedyncza karta statystyczna
    fn stat_card(
        ui: &mut egui::Ui,
        title: &str,
        value: &str,
        description: &str,
    ) {
        ui.group(|ui| {
            ui.set_min_width(145.0);

            ui.label(title);

            ui.add_space(5.0);

            ui.heading(value);

            ui.label(description);
        });
    }

    // Ustawienia
    fn show_settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Ustawienia");

        ui.add_space(15.0);

        ui.label("Tutaj będziemy dodawać konfigurację aplikacji.");

        ui.checkbox(
            &mut self.show_notifications,
            "Włącz powiadomienia",
        );
    }

    // Informacje o programie
    fn show_about(&mut self, ui: &mut egui::Ui) {
        ui.heading("O programie");

        ui.add_space(15.0);

        ui.label("RustDesk");
        ui.label("Aplikacja edukacyjna napisana w Rust i egui.");
        ui.label("Wersja: 0.1.0");
    }
}
