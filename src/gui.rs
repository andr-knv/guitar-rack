//! egui editor. Runs on the GUI thread; talks to the audio thread only through nih-plug
//! parameters (atomic) and, later, lock-free queues.
//!
//! TEMPORARY (stage 2): a plain list of sliders per component so the standalone build is
//! playable. The real rack-style editor is stage 6.

use std::sync::Arc;

use nih_plug::prelude::{Editor, Param, ParamSetter};
use nih_plug_egui::{create_egui_editor, egui, widgets::ParamSlider, EguiState};

use crate::plugin::GuitarRackParams;

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(420, 560)
}

pub fn create(params: Arc<GuitarRackParams>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        params.editor_state.clone(),
        (),
        |_, _| {},
        move |ctx, setter, _state| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Guitar Rack");
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let r = &params.rack;

                    section(ui, "Gain", |ui| {
                        slider(ui, setter, &r.gain.bypass);
                        slider(ui, setter, &r.gain.gain);
                    });
                    section(ui, "Overdrive", |ui| {
                        slider(ui, setter, &r.overdrive.bypass);
                        slider(ui, setter, &r.overdrive.drive);
                        slider(ui, setter, &r.overdrive.tone);
                        slider(ui, setter, &r.overdrive.bias);
                        slider(ui, setter, &r.overdrive.level);
                    });
                    section(ui, "Cabinet IR", |ui| {
                        ui.label("Stage 3");
                    });
                    section(ui, "Delay", |ui| {
                        slider(ui, setter, &r.delay.bypass);
                        slider(ui, setter, &r.delay.time_ms);
                        slider(ui, setter, &r.delay.feedback);
                        slider(ui, setter, &r.delay.level);
                    });
                });
            });
        },
    )
}

fn section(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title).default_open(true).show(ui, body);
}

fn slider<P: Param>(ui: &mut egui::Ui, setter: &ParamSetter, param: &P) {
    ui.horizontal(|ui| {
        ui.add_sized([80.0, 18.0], egui::Label::new(param.name()));
        ui.add(ParamSlider::for_param(param, setter).with_width(220.0));
    });
}
