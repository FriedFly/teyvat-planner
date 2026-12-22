// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};

// [green, blue, purple], for upgrading TO levels 2..=10.
const TALENT_COSTS: [[u32; 3]; 9] = [
    [3, 0, 0],
    [0, 2, 0],
    [0, 4, 0],
    [0, 6, 0],
    [0, 9, 0],
    [0, 0, 4],
    [0, 0, 6],
    [0, 0, 12],
    [0, 0, 16],
];

const TALENTS: [&str; 3] = ["Normal Attack", "Elemental Skill", "Elemental Burst"];
const MATERIALS: [&str; 3] = ["Green", "Blue", "Purple"];
const KEYS: [&str; 3] = ["green", "blue", "purple"];

const GOLD: Color32 = Color32::from_rgb(0xD6, 0xBD, 0x7A);
const GOOD: Color32 = Color32::from_rgb(0x83, 0xC9, 0x94);
const BAD: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x82);
const COLOURS: [Color32; 3] = [
    GOOD,
    Color32::from_rgb(0x83, 0xB9, 0xEB),
    Color32::from_rgb(0xC1, 0xA0, 0xED),
];

fn books_needed(current: u32, target: u32) -> [u32; 3] {
    let mut total = [0; 3];
    for level in current + 1..=target {
        let cost = TALENT_COSTS[(level - 2) as usize];
        for i in 0..3 {
            total[i] += cost[i];
        }
    }
    total
}

#[derive(Debug, Clone, Copy)]
struct Plan {
    required: [u32; 3],
    available: [u32; 3],
    green_to_blue: u32,
    blue_to_purple: u32,
}

fn make_plan(required: [u32; 3], owned: [u32; 3]) -> Plan {
    let [need_g, need_b, need_p] = required;
    let [own_g, own_b, own_p] = owned;

    let purple_short = need_p.saturating_sub(own_p);
    let craftable_blue = own_g.saturating_sub(need_g) / 3;

    // Only plan purples that can actually be completed, so that no books
    // are crafted into a dead end.
    let blue_to_purple = purple_short.min((own_b + craftable_blue).saturating_sub(need_b) / 3);
    let blue_target = need_b + blue_to_purple * 3;
    let green_to_blue = craftable_blue.min(blue_target.saturating_sub(own_b));

    Plan {
        required,
        available: [
            own_g - green_to_blue * 3,
            own_b + green_to_blue - blue_to_purple * 3,
            own_p + blue_to_purple,
        ],
        green_to_blue,
        blue_to_purple,
    }
}

struct App {
    levels: [(u32, u32); 3],
    owned: [u32; 3],
    on_top: bool,
    result: Option<Result<Plan, String>>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let load = |key: &str| cc.storage.and_then(|s| s.get_string(key));
        let owned = KEYS.map(|k| {
            load(k)
                .and_then(|v| v.parse().ok())
                .unwrap_or(0)
                .min(999_999)
        });
        let on_top = load("always_on_top").as_deref() == Some("true");

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(0x17, 0x25, 0x22);
        visuals.faint_bg_color = Color32::from_rgb(0x22, 0x33, 0x2F);
        visuals.selection.bg_fill = Color32::from_rgb(0x26, 0x7D, 0x68);
        cc.egui_ctx.set_visuals(visuals);

        set_window_level(&cc.egui_ctx, on_top);
        Self {
            levels: [(1, 1); 3],
            owned,
            on_top,
            result: None,
        }
    }

    fn calculate(&self) -> Result<Plan, String> {
        let mut total = [0; 3];
        for (name, &(current, target)) in TALENTS.iter().zip(&self.levels) {
            if target < current {
                return Err(format!(
                    "{name}: Target level cannot be lower than current level."
                ));
            }
            let books = books_needed(current, target);
            for i in 0..3 {
                total[i] += books[i];
            }
        }
        Ok(make_plan(total, self.owned))
    }
}

fn set_window_level(ctx: &egui::Context, on_top: bool) {
    let level = if on_top {
        egui::WindowLevel::AlwaysOnTop
    } else {
        egui::WindowLevel::Normal
    };
    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
}

fn stepper(ui: &mut egui::Ui, value: &mut u32, min: u32, max: u32) {
    ui.horizontal(|ui| {
        if ui.small_button("-").clicked() {
            *value = value.saturating_sub(1).max(min);
        }
        ui.add_sized(
            [48.0, 26.0],
            egui::DragValue::new(value).range(min..=max).speed(0.1),
        );
        if ui.small_button("+").clicked() {
            *value = (*value + 1).min(max);
        }
    });
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).color(GOLD).strong());
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .fill(ui.visuals().faint_bg_color)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn show_plan(ui: &mut egui::Ui, plan: &Plan) {
    ui.label(RichText::new("CRAFTING PLAN").color(GOLD).strong());
    if plan.green_to_blue > 0 {
        ui.label(format!(
            "{} Green → {} Blue",
            plan.green_to_blue * 3,
            plan.green_to_blue
        ));
    }
    if plan.blue_to_purple > 0 {
        ui.label(format!(
            "{} Blue → {} Purple",
            plan.blue_to_purple * 3,
            plan.blue_to_purple
        ));
    }
    if plan.green_to_blue == 0 && plan.blue_to_purple == 0 {
        ui.label("No conversions needed.");
    }

    heading(ui, "FINAL INVENTORY");
    let mut all_met = true;
    egui::Grid::new("summary")
        .num_columns(4)
        .spacing([30.0, 6.0])
        .show(ui, |ui| {
            for title in ["Material", "Required", "Available", "Left"] {
                ui.label(RichText::new(title).weak());
            }
            ui.end_row();
            for i in 0..3 {
                let (need, have) = (plan.required[i], plan.available[i]);
                let left = i64::from(have) - i64::from(need);
                all_met &= left >= 0;
                ui.label(RichText::new(MATERIALS[i]).color(COLOURS[i]).strong());
                ui.label(need.to_string());
                ui.label(have.to_string());
                ui.label(
                    RichText::new(format!("{left:+}")).color(if left >= 0 { GOOD } else { BAD }),
                );
                ui.end_row();
            }
        });

    ui.separator();
    let (text, colour) = if all_met {
        ("All materials covered!", GOOD)
    } else {
        ("You still need materials.", BAD)
    };
    ui.label(RichText::new(text).color(colour).strong());
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.label(
                    RichText::new("TEYVAT PLANNER")
                        .size(26.0)
                        .color(GOLD)
                        .strong(),
                );
                ui.label(RichText::new("Your Genshin material companion").weak());

                heading(ui, "TALENT UPGRADES");
                card(ui, |ui| {
                    egui::Grid::new("talents").spacing([8.0, 8.0]).show(ui, |ui| {
                        for (name, (current, target)) in TALENTS.iter().zip(&mut self.levels) {
                            ui.label(*name);
                            stepper(ui, current, 1, 10);
                            ui.label("→");
                            stepper(ui, target, 1, 10);
                            ui.end_row();
                        }
                    });
                });

                heading(ui, "MATERIAL INVENTORY");
                card(ui, |ui| {
                    ui.columns(3, |cols| {
                        for (i, ui) in cols.iter_mut().enumerate() {
                            ui.label(RichText::new(MATERIALS[i]).color(COLOURS[i]).strong());
                            stepper(ui, &mut self.owned[i], 0, 999_999);
                        }
                    });
                });

                ui.add_space(8.0);
                let button = egui::Button::new(RichText::new("CALCULATE MATERIALS").strong())
                    .fill(ui.visuals().selection.bg_fill)
                    .min_size([ui.available_width(), 40.0].into());
                if ui.add(button).clicked() {
                    self.result = Some(self.calculate());
                }

                if ui
                    .checkbox(&mut self.on_top, "Keep planner above other windows")
                    .changed()
                {
                    set_window_level(ctx, self.on_top);
                }

                heading(ui, "MATERIAL SUMMARY");
                card(ui, |ui| match &self.result {
                    None => {
                        ui.label("Select your talent levels and inventory, then calculate.");
                    }
                    Some(Err(message)) => {
                        ui.colored_label(BAD, message);
                    }
                    Some(Ok(plan)) => show_plan(ui, plan),
                });
            });
        });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        for (key, value) in KEYS.iter().zip(self.owned) {
            storage.set_string(key, value.to_string());
        }
        storage.set_string("always_on_top", self.on_top.to_string());
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 700.0])
            .with_min_inner_size([400.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Teyvat Planner",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_upgrade_cost() {
        assert_eq!(books_needed(1, 10), [3, 21, 38]);
        assert_eq!(books_needed(5, 5), [0, 0, 0]);
    }

    #[test]
    fn chain_crafting() {
        let plan = make_plan([0, 0, 1], [9, 0, 0]);
        assert_eq!((plan.green_to_blue, plan.blue_to_purple), (3, 1));
        assert_eq!(plan.available, [0, 0, 1]);
    }

    #[test]
    fn no_dead_end_crafting() {
        let plan = make_plan([0, 0, 1], [6, 0, 0]);
        assert_eq!(plan.available, [6, 0, 0]);
    }
}
