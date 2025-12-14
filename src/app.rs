use eframe::{App, CreationContext};
use egui::{Color32, Sense, ViewportCommand};

use crate::game::Game;

// pub const CELL_SIZE: f32 = 10.0;
// pub const GRID_WIDTH: usize = 80;
// pub const GRID_HEIGHT: usize = 60;

pub struct SimApp {
    game: Game,
    running: bool,
    settings: bool,
    fullscreen: bool,
    side_panel: bool,
    frame: f32,
    cpu_usage: f32,
    rect: Option<egui::Rect>,
    bg: Color32,
    watching: Option<(usize, usize)>,
}

impl SimApp {
    pub fn new(cc: &CreationContext<'_>) -> Self {
        cc.egui_ctx.style_mut(|style| {
            let w = 8.0;
            style.spacing.scroll.bar_width = w;
            style.spacing.scroll.floating_allocated_width = w - 2.0;
            style.spacing.scroll.handle_min_length = 24.0;
            style.visuals.slider_trailing_fill = true;

            style.wrap_mode = Some(egui::TextWrapMode::Extend);
            for (_, font_id) in style.text_styles.iter_mut() {
                font_id.size += 5.0;
            }
        });

        let bg = cc.egui_ctx.style().visuals.window_fill();

        // crate::fonts::fonts_update(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);

        let game = Game::new();

        Self {
            bg,
            rect: None,
            game,
            settings: false,
            fullscreen: false,
            side_panel: true,
            running: false,
            cpu_usage: 0.0,
            frame: 0.0,
            watching: None,
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        if ui.button("☰").clicked() {
            self.side_panel = !self.side_panel;
        }
        // if ui.button("Open").clicked() {
        //     self.file_dialog.pick_multiple();
        // }
        ui.menu_button("File", |ui| {
            ui.checkbox(&mut self.fullscreen, "Full Screen");
            if ui.button("settings").clicked() {
                self.settings = !self.settings;
            }
            ui.separator();
            if ui.button("Quit").clicked() {
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
        });

        ui.label(format!("cpu usage: {}ms", self.cpu_usage));
    }
}

impl App for SimApp {
    fn persist_egui_memory(&self) -> bool {
        true
    }
    fn update(&mut self, ctx: &egui::Context, f: &mut eframe::Frame) {
        if ctx.input_mut(|i| i.consume_shortcut(&sc::QUIT)) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if ctx.input_mut(|i| i.consume_shortcut(&sc::FULLSCREEN)) {
            self.fullscreen = !self.fullscreen;
        }
        if ctx.input_mut(|i| i.consume_shortcut(&sc::TOGGLE_RUNNING)) {
            self.running = !self.running;
        }

        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));

        self.frame += 1.0;
        if self.frame % 10.0 == 0.0 {
            let cpu = f.info().cpu_usage.unwrap_or_default();
            self.cpu_usage = cpu * 1e3;
        }

        egui::Window::new("Settings")
            .open(&mut self.settings)
            .scroll([true, true])
            .constrain(true)
            .show(ctx, |ui| ctx.settings_ui(ui));

        let header = egui::TopBottomPanel::top("header")
            .frame(egui::Frame::default().inner_margin(8.0));
        header.show(ctx, |ui| ui.horizontal(|ui| self.header(ui)));

        ctx.request_repaint();
        egui::SidePanel::left("Menu").resizable(false).show_animated(
            ctx,
            self.side_panel,
            |ui| {
                ui.add(
                    egui::Slider::new(&mut self.game.cell_size, 2.0..=50.0)
                        .step_by(0.1)
                        .orientation(egui::SliderOrientation::Horizontal)
                        .text("Cell Size"),
                );

                ui.add(
                    egui::Slider::new(&mut self.game.fps, 1..=60)
                        .step_by(1.0)
                        .orientation(egui::SliderOrientation::Horizontal)
                        .text("FPS"),
                );
                self.game.update_speed();

                // ui.add(
                //     egui::Slider::new(
                //         &mut self.game.offset.x,
                //         -1000.0..=1000.0,
                //     )
                //     .step_by(1.0)
                //     .orientation(egui::SliderOrientation::Horizontal)
                //     .text("X Axis"),
                // );
                // ui.add(
                //     egui::Slider::new(
                //         &mut self.game.offset.y,
                //         -1000.0..=1000.0,
                //     )
                //     .step_by(1.0)
                //     .orientation(egui::SliderOrientation::Horizontal)
                //     .text("Y Axis"),
                // );
                // ui.add(
                //     egui::Slider::new(&mut self.game.b_size, 10..=500)
                //         .step_by(1.0)
                //         .orientation(egui::SliderOrientation::Horizontal)
                //         .text("Board Size"),
                // );

                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new("Toggle")).clicked() {
                        self.running = !self.running;
                    }
                    if ui.add(egui::Button::new("Random")).clicked() {
                        self.game.generate_random();
                        // self.game.center_cells();
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("zero offset").clicked() {
                        self.game.offset.x = 0.0;
                        self.game.offset.y = 0.0;
                    }
                    if ui.add(egui::Button::new("Clear World")).clicked() {
                        self.game.clear_world();
                    }
                });
                ui.separator();
                if let Some(r) = self.rect {
                    ui.label(format!("rect: {}", r.min));
                }
                ui.label(format!("offs: {}", self.game.offset));
                ui.separator();
                let Some((wx, wy)) = self.watching else { return };
                let Some(c) = self.game.get_cultivator(wx, wy) else { return };

                c.show(ui);

                // ui.horizontal(|ui| {
                //     ui.add(egui::TextEdit::singleline(&mut self.filename).desired_width(150.0));
                //     if ui.add(egui::Button::new("Load from file")).clicked() {
                //         self.game.generate_from_file(&self.filename);
                //         self.game.center_cells(self.rect.unwrap());
                //     }
                // });
            },
        );
        egui::CentralPanel::default().show(ctx, |ui| {
            let size = ui.available_size();
            let (res, painter) = ui.allocate_painter(
                size,
                Sense::DRAG | Sense::CLICK | Sense::HOVER,
            );
            let rect = painter.clip_rect();

            if res.dragged() {
                self.game.offset -= res.drag_delta();
                // let egui::Vec2 { x, y } = res.drag_delta();
                // self.game.x_axis -= x as i32;
                // self.game.y_axis -= y as i32;
            }

            if let Some(pos) = res.hover_pos() {
                let egui::Vec2 { x, y } =
                    ((pos - rect.min) + self.game.offset) / self.game.cell_size;

                if x < 0.0 || y < 0.0 {
                    self.game.hovering = None;
                } else {
                    self.game.hovering = Some((x as usize, y as usize));
                }
            }

            if res.clicked() {
                ctx.input(|i| {
                    let Some(pos) = i.pointer.interact_pos() else { return };

                    let egui::Vec2 { x, y } = ((pos - rect.min)
                        + self.game.offset)
                        / self.game.cell_size;

                    if x < 0.0 || y < 0.0 {
                        self.watching = None;
                    } else {
                        self.watching = Some((x as usize, y as usize));
                    }
                });
            }

            if res.hovered() {
                ctx.input(|i| {
                    let zoom = i.raw_scroll_delta.y;
                    if zoom == 0.0 {
                        return;
                    }

                    let cs = self.game.cell_size + (zoom / 15.0).floor();
                    self.game.cell_size = cs.clamp(2.0, 50.0);
                    // let Some(pos) = i.pointer.hover_pos() else { return };
                })
            }

            // let painter = egui::Painter::new(
            //     ui.ctx().clone(),
            //     ui.layer_id(),
            // );
            ui.expand_to_include_rect(rect);
            self.rect = Some(rect);
            let mut shapes = vec![egui::Shape::rect_filled(
                self.rect.unwrap(),
                egui::CornerRadius::ZERO,
                self.bg,
            )];
            self.game.generate_cells(&mut shapes, self.rect.unwrap());
            painter.extend(shapes);
            if self.running {
                self.game.update();
            }
        });
    }
}

mod sc {
    #![allow(dead_code)]

    macro_rules! shortcuts {
        ($($var:ident : $mod:ident + $key:ident,)*) => {
            $(
            pub const $var: egui::KeyboardShortcut = egui::KeyboardShortcut::new(
                egui::Modifiers::$mod, egui::Key::$key
            );
            )*
        };
    }

    shortcuts! {
        QUIT: CTRL + Q,
        FULLSCREEN: NONE + F,
        OPEN_FILE: CTRL + O,
        TOGGLE_RUNNING: NONE + Space,
    }
}
