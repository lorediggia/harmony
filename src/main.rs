mod audio;
mod guitar;
mod panels;
mod piano;
mod theme;
mod theory;
mod voicings;

use audio::Tone;
use eframe::egui::{self, CentralPanel, Frame, TopBottomPanel};
use rodio::{OutputStream, OutputStreamHandle};
use theory::{Palette, Theory, DEFAULT_PALETTE, MAJOR};
use voicings::Voicing;

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
struct App {
    palette: Palette,
    guitar: bool,
    piano: piano::View,
    #[serde(skip)]
    show_palette: bool,
    #[serde(skip)]
    theory: Theory,
    #[serde(skip)]
    voicings: Vec<Voicing>,
    #[serde(skip)]
    voicing: Option<usize>,
    #[serde(skip)]
    audio: Option<(OutputStream, OutputStreamHandle)>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            palette: DEFAULT_PALETTE,
            guitar: false,
            piano: piano::View { zoom: 0.5, center: 0.5 },
            show_palette: false,
            theory: Theory::new(0, MAJOR),
            voicings: vec![],
            voicing: None,
            audio: OutputStream::try_default().ok(),
        }
    }
}

impl eframe::App for App {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        theme::fit_to_window(ctx);
        let before = self.theory;
        let bar = Frame::none().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(24.0, 12.0));

        TopBottomPanel::top("header").frame(bar).show_separator_line(false).show(ctx, |ui| {
            panels::header(ui, &mut self.guitar, &mut self.piano.zoom, &mut self.theory, &mut self.show_palette);
        });
        if self.show_palette {
            TopBottomPanel::top("palette").frame(bar).show_separator_line(false).show(ctx, |ui| {
                panels::palette(ui, &mut self.palette);
            });
        }
        TopBottomPanel::bottom("theory")
            .frame(Frame::none().fill(theme::PANEL).inner_margin(24.0))
            .show_separator_line(false)
            .exact_height(348.0)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    panels::circle_of_fifths(ui, &mut self.theory, &self.palette);
                    ui.add_space(24.0);
                    ui.vertical(|ui| {
                        panels::degrees(ui, &mut self.theory, &self.palette);
                        if self.guitar && self.theory.degree.is_some() && self.theory == before {
                            guitar::voicing_list(ui, &self.voicings, &mut self.voicing, &self.palette);
                        }
                    });
                });
            });

        if self.theory != before {
            self.voicing = None;
            self.voicings = self.theory.degree.map_or(vec![], |_| voicings::generate(&self.theory.notes()));
            ctx.request_repaint();
        }

        CentralPanel::default().frame(Frame::none().fill(theme::BG).inner_margin(24.0)).show(ctx, |ui| {
            let tone = if self.guitar {
                let voicing = self.voicing.map(|i| &self.voicings[i]);
                guitar::fretboard(ui, &self.theory, voicing, &self.palette).map(Tone::guitar)
            } else {
                piano::keyboard(ui, &mut self.piano, &self.theory, &self.palette).map(Tone::piano)
            };
            if let (Some(tone), Some((_, output))) = (tone, &self.audio) {
                let _ = output.play_raw(tone);
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1400.0, 850.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Harmony Lab",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            Box::new(cc.storage.and_then(|s| eframe::get_value::<App>(s, eframe::APP_KEY)).unwrap_or_default())
        }),
    )
}
