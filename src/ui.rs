use std::time::Duration;

use eframe::egui;
use global_hotkey::hotkey::HotKey;

use crate::{
    app::{CliqApp, State},
    hotkey::{active_modifiers, egui_key_to_code, format_hotkey},
};

impl eframe::App for CliqApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if let Some(state) = self.0.take() {
            self.0 = Some(render(state, ui));
        }
    }
}

fn render(state: State, ui: &mut egui::Ui) -> State {
    let ctx = ui.ctx().clone();
    let state = state.polled_hotkey();

    let (is_sticky, is_right_click) = draw_status_panel(&state, ui, &ctx);
    let (is_setting_hotkey, delay_ms) = draw_central_panel(&state, ui);
    let next_hotkey = draw_hotkey_modal(&state, &ctx);

    let state = State {
        is_sticky,
        is_right_click,
        is_setting_hotkey: state.is_setting_hotkey || is_setting_hotkey,
        delay_ms,
        ..state
    };

    let state = match next_hotkey {
        Some(hotkey) => state.rebind_hotkey(hotkey),
        None => state,
    };

    let state = state.ticked_click();

    if state.is_enabled || state.is_setting_hotkey {
        ctx.request_repaint();
    } else {
        ctx.request_repaint_after(Duration::from_millis(50));
    }

    state
}

fn draw_status_panel(state: &State, ui: &mut egui::Ui, ctx: &egui::Context) -> (bool, bool) {
    egui::Panel::top("status_panel")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong("Status:");

                let (status, color) = if state.is_enabled {
                    ("ON", egui::Color32::GREEN)
                } else {
                    ("OFF", egui::Color32::GRAY)
                };

                ui.add(egui::Label::new(egui::RichText::new(status).color(color)))
                    .on_hover_text("Press hotkey to toggle");

                ui.separator();

                let mut is_sticky = state.is_sticky;
                if ui.checkbox(&mut is_sticky, "Sticky").changed() {
                    let level = if is_sticky {
                        egui::WindowLevel::AlwaysOnTop
                    } else {
                        egui::WindowLevel::Normal
                    };
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                }

                ui.separator();

                let mut is_right_click = state.is_right_click;
                ui.checkbox(&mut is_right_click, "Right");

                (is_sticky, is_right_click)
            })
            .inner
        })
        .inner
}

fn draw_central_panel(state: &State, ui: &mut egui::Ui) -> (bool, u64) {
    egui::CentralPanel::default()
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.style_mut().spacing.window_margin = egui::Margin::ZERO;

            let start_setting = ui
                .horizontal(|ui| {
                    ui.strong("Hotkey:");
                    ui.button(format_hotkey(&state.hotkey))
                        .on_hover_text("Click to change hotkey")
                        .clicked()
                })
                .inner;

            ui.add(egui::Separator::default().spacing(2.0));

            let delay_ms = ui
                .horizontal(|ui| {
                    ui.set_min_width(60.0);
                    ui.strong("Delay:");

                    let mut delay_ms = state.delay_ms;
                    ui.add(
                        egui::DragValue::new(&mut delay_ms)
                            .speed(1)
                            .range(1..=1000)
                            .suffix(" ms"),
                    );
                    delay_ms
                })
                .inner;

            (start_setting, delay_ms)
        })
        .inner
}

fn draw_hotkey_modal(state: &State, ctx: &egui::Context) -> Option<HotKey> {
    if !state.is_setting_hotkey {
        return None;
    }

    let (egui_mods, pressed_key) = ctx.input(|i| {
        let key = i
            .events
            .iter()
            .find_map(|event| match event {
                egui::Event::Key {
                    key, pressed: true, ..
                } if egui_key_to_code(*key).is_some() => Some(*key),
                _ => None,
            })
            .or_else(|| {
                i.keys_down
                    .iter()
                    .copied()
                    .find(|key| egui_key_to_code(*key).is_some())
            });

        (i.modifiers, key)
    });
    let (mods, mod_names) = active_modifiers(egui_mods);

    egui::Window::new("Set Hotkey")
        .collapsible(false)
        .resizable(false)
        .fixed_size(egui::vec2(200.0, 80.0))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.label("Press any key combination...");

            let preview = mod_names
                .iter()
                .copied()
                .chain(pressed_key.map(egui::Key::name))
                .collect::<Vec<_>>()
                .join(" + ");

            if !preview.is_empty() {
                ui.label(preview);
            }

            pressed_key
                .and_then(egui_key_to_code)
                .map(|code| HotKey::new(mods, code))
        })
        .and_then(|response| response.inner)
        .flatten()
}
