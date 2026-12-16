use eframe::egui::{self, Color32, FontFamily, FontId, TextStyle};
use std::sync::mpsc::{self, Receiver};
use std::thread;

mod features;
use features::*;

enum DownloadStatus {
    Idle,
    Downloading,
    Finished(Result<(), String>),
}

struct MiApp {
    url: features::URL,
    status: DownloadStatus,
    rx: Option<Receiver<Result<(), String>>>,
    mode: String,
}

impl Default for MiApp {
    fn default() -> Self {
        Self {
            url: URL::default(),
            status: DownloadStatus::Idle,
            rx: None,
            mode: "mp3".to_string()
        }
    }
}

impl MiApp {
    fn start_download(&mut self) {
        let dir = self.url.direction.trim().to_string();
        if dir.is_empty() || matches!(self.status, DownloadStatus::Downloading) {
            return;
        }

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.status = DownloadStatus::Downloading;

        if self.mode == "mp4".to_string() {
            thread::spawn(move || {
                let result = run_yt_dlp(&dir);
                let _ = tx.send(result);
            });
        } else if self.mode == "mp3".to_string() {
            thread::spawn(move || {
                let result = run_yt_dlp_mode_mp3(&dir);
                let _ = tx.send(result);
            });
        } else {
            println!("ALERTA: modo no valido.")
        }
    }

    fn poll_download(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.rx {
            if let Ok(result) = rx.try_recv() {
                self.status = DownloadStatus::Finished(result);
                self.rx = None;
                ctx.request_repaint();
            }
        }
    }
}

impl eframe::App for MiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_download(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Compact Downloader");
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label("URL:");
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.url.direction)
                        .hint_text(format!("Link del {}...", self.mode))
                        .desired_width(f32::INFINITY),
                );
            });


            // Si esta variable es true, inabilitará los botones
            let is_downloading = matches!(self.status, DownloadStatus::Downloading);

            ui.add_space(10.0);
            // Cambios de modo de descarga

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(!is_downloading, egui::Button::new("MP3"))
                    .clicked() {
                    self.mode = "mp3".to_string();
                }
                if ui
                    .add_enabled(!is_downloading, egui::Button::new("MP4"))
                    .clicked() {
                    self.mode = "mp4".to_string();
                }
            });

            ui.add_space(8.0);

            if ui
                .add_enabled(!is_downloading, egui::Button::new("Download"))
                .clicked()
            {
                self.start_download();
            }

            ui.add_space(8.0);
            let status_text = match &self.status {
                DownloadStatus::Idle => "Estado: Listo".to_string(),
                DownloadStatus::Downloading => "Estado: Descargando en segundo plano...".to_string(),
                DownloadStatus::Finished(Ok(())) => "Estado: Descarga completada".to_string(),
                DownloadStatus::Finished(Err(err)) => format!("Estado: Error - {err}"),
            };
            ui.label(status_text);
        });
    }
}

fn aplicar_fuentes(ctx: &egui::Context) {
    ctx.style_mut(|style| {
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(24.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(16.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(15.5, FontFamily::Monospace),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(14.5, FontFamily::Monospace),
        );
    });
}
fn aplicar_colores(ctx: &egui::Context) {
    ctx.style_mut(|style| {
        // Fondo principal de paneles y ventanas
        style.visuals.panel_fill = Color32::from_rgb(20, 24, 33);
        style.visuals.window_fill = Color32::from_rgb(24, 29, 40);

        // Fondo de campos de texto (TextEdit)
        style.visuals.extreme_bg_color = Color32::from_rgb(14, 17, 24);

        // Botones y controles en reposo
        style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(36, 44, 60);
        style.visuals.widgets.inactive.fg_stroke.color = Color32::from_rgb(225, 230, 240);

        // Botones y controles al pasar el ratón por encima
        style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(52, 66, 92);

        // Botones y controles al hacer clic / mantener presionado
        style.visuals.widgets.active.bg_fill = Color32::from_rgb(70, 110, 180);
    });
}

fn main() -> eframe::Result<()> {
    let options: eframe::NativeOptions = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 220.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Compact Downloader", 
        options,
        Box::new(|cr| {
            aplicar_fuentes(&cr.egui_ctx);
            aplicar_colores(&cr.egui_ctx);
            Ok(Box::new(MiApp::default()))
        })
    )
}
