//! egui editor (stage 6). Runs on the GUI thread; talks to the audio thread only through
//! nih-plug parameters (atomic) and lock-free queues.

use std::sync::Arc;

use nih_plug::prelude::Editor;
use nih_plug_egui::{create_egui_editor, egui, EguiState};

use crate::plugin::GuitarRackParams;

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(720, 420)
}

pub fn create(params: Arc<GuitarRackParams>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        params.editor_state.clone(),
        (),
        |_, _| {},
        move |ctx, _setter, _state| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Guitar Rack");
                ui.label("Skeleton build — controls arrive in stage 6.");
            });
        },
    )
}
