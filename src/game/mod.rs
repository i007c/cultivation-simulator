use egui::{Color32, CornerRadius, Rect, Shape, vec2};
use rand::Rng;
use std::time::{Duration, Instant};

const WORLD_SIZE: usize = 256;

// const NEIGHBOURHOOD: [(i32, i32); 8] = [(-1, -1), (-1, 0), (-1, 1), (1, -1), (1, 0), (1, 1), (0, -1), (0, 1)];

#[derive(Copy, Clone)]
pub struct Cultivation {
    talent: f32,
    progres: f32,
    total: f32,
}

impl Cultivation {
    pub fn new() -> Self {
        let u: f32 = rand::rng().random();
        let biased = u.powf(3.0);

        let talent = 0.001 + biased * (10.0 - 0.001);

        Self { talent, progres: 0.0, total: 5.0 }
    }

    pub fn update(&mut self) -> f32 {
        self.progres += self.talent;
        if self.progres >= self.total {
            self.progres = 0.0;
            self.total *= 1.1;
            return 1.01;
        }

        1.0
    }
}

#[derive(Copy, Clone)]
pub struct Cultivator {
    pub age: f32,
    pub lifespan: f32,
    pub cultivation: Cultivation,
}

impl Cultivator {
    pub fn new() -> Self {
        Self { age: 0.0, lifespan: 100.0, cultivation: Cultivation::new() }
    }

    pub fn update(&mut self) -> bool {
        self.age += 1.0;
        if self.age >= self.lifespan {
            return true;
        }

        self.lifespan *= self.cultivation.update();

        false
    }

    pub fn show(&self, ui: &mut egui::Ui) {
        ui.heading("Cultivator");
        ui.label(format!("age: {}/{:.1}", self.age, self.lifespan));
        ui.label(format!("talent: {}", self.cultivation.talent));
        ui.label(format!(
            "cultivation: {:.1}/{:.1}",
            self.cultivation.progres, self.cultivation.total
        ));
    }

    pub fn shape(&self, game: &Game, x: usize, y: usize, r: &Rect) -> Shape {
        let mut color = match self.cultivation.talent {
            a if a > 9.0 => Color32::GOLD,
            a if a > 5.0 => Color32::LIGHT_BLUE,
            a if a > 1.0 => Color32::GREEN,
            _ => Color32::BROWN,
        };

        if let Some((hx, hy)) = game.hovering {
            if hx == x && hy == y {
                color = Color32::CYAN;
            }
        }

        let (x, y) = (x as f32, y as f32);
        let size = game.cell_size;
        let off = game.offset;

        Shape::rect_filled(
            Rect {
                min: r.min + vec2(size * x, size * y) - off,
                max: r.min + vec2(size * (x + 1.0), size * (y + 1.0)) - off,
            },
            CornerRadius::same(3),
            color,
        )
    }
}

pub struct Game {
    pub fps: u32,
    pub speed: u128,
    pub cell_size: f32,
    pub offset: egui::Vec2,
    world: [[Option<Cultivator>; WORLD_SIZE]; WORLD_SIZE],
    last_frame_time: Instant,
    pub hovering: Option<(usize, usize)>,
}

impl Game {
    pub fn new() -> Self {
        Self {
            fps: 10,
            speed: Self::fps_to_speed(10.0),
            world: [[None; WORLD_SIZE]; WORLD_SIZE],
            last_frame_time: Instant::now(),
            hovering: None,
            cell_size: 10.0,
            offset: egui::Vec2::ZERO,
        }
    }

    // pub fn neighbours(&self, p: &Pos) -> usize {
    //     let mut neighbours = 0;
    //     for step in NEIGHBOURHOOD {
    //         if self.cells.contains(&Pos(p.0 + step.0, p.1 + step.1)) {
    //             neighbours += 1;
    //         }
    //     }
    //     neighbours
    // }

    pub fn clear_world(&mut self) {
        self.world = [[None; WORLD_SIZE]; WORLD_SIZE];
    }

    pub fn get_cultivator(&self, x: usize, y: usize) -> Option<&Cultivator> {
        if x >= WORLD_SIZE || y >= WORLD_SIZE {
            return None;
        }

        self.world[y][x].as_ref()
    }

    pub fn generate_random(&mut self) {
        self.clear_world();
        for row in self.world.iter_mut() {
            for slot in row {
                let ran = rand::rng().random_range(1..=10);
                if ran == 1 {
                    *slot = Some(Cultivator::new())
                }
            }
        }
    }

    pub fn fps_to_speed(fps: f32) -> u128 {
        Duration::new(0, (1000000000.0 / fps) as u32).as_millis()
    }

    pub fn update_speed(&mut self) {
        self.speed = Self::fps_to_speed(self.fps as f32);
    }

    pub fn update(&mut self) {
        let duration_since_last_frame =
            Instant::now().duration_since(self.last_frame_time);
        if duration_since_last_frame.as_millis().lt(&self.speed) {
            return;
        }
        for row in self.world.iter_mut() {
            for slot in row {
                let Some(c) = slot else { continue };

                if c.update() {
                    *slot = None;
                }
            }
        }
        self.last_frame_time = Instant::now();
    }

    // fn find_min(&self) -> (i32, i32) {
    //     let mut min_x = -1;
    //     let mut min_y = -1;
    //     for el in &self.cells {
    //         if min_x == -1 || el.0 < min_x {
    //             min_x = el.0;
    //         }
    //         if min_y == -1 || el.1 < min_y {
    //             min_y = el.1;
    //         }
    //     }
    //     (min_x, min_y)
    // }
    //
    // fn find_max(&self) -> (i32, i32) {
    //     let mut max_x = -1;
    //     let mut max_y = -1;
    //     for el in &self.cells {
    //         if el.0 > max_x {
    //             max_x = el.0;
    //         }
    //         if el.1 > max_y {
    //             max_y = el.1;
    //         }
    //     }
    //     (max_x, max_y)
    // }

    // pub fn center_cells(&mut self) {
    //     let (min_x, min_y) = self.find_min();
    //     let (max_x, max_y) = self.find_max();
    //     let mut elems_c = HashSet::new();
    //     // if rect.max.x > rect.max.y {
    //     //     self.cell_size = ((rect.max.x - rect.min.x) as i32 / self.b_size) as f32;
    //     // } else {
    //     //     self.cell_size = ((rect.max.y - rect.min.y) as i32 / self.b_size) as f32;
    //     // }
    //     for el in &self.cells {
    //         elems_c.insert(Pos(
    //             self.b_size / 2 - (max_x - min_x) / 2 + el.0,
    //             self.b_size / 2 - (max_y - min_y) / 2 + el.1,
    //         ));
    //     }
    //
    //     self.cells = elems_c;
    // }

    pub fn generate_cells(&self, shapes: &mut Vec<Shape>, rect: Rect) {
        for (y, row) in self.world.iter().enumerate() {
            for (x, slot) in row.iter().enumerate() {
                let Some(c) = slot else { continue };
                shapes.push(c.shape(&self, x, y, &rect));
            }
        }
    }

    // pub fn generate_from_file(&mut self, f: &str) {
    //     if fs::read_to_string(f).is_err() {
    //         println!("Error reading from file");
    //         return;
    //     };
    //     let contents = fs::read_to_string(f).expect("Error reading from file");
    //
    //     let mut x = HashSet::new();
    //     for (ind, l) in contents.split('\n').enumerate() {
    //         for (i, c) in l.chars().enumerate() {
    //             if c == '#' {
    //                 x.insert(Pos(i as i32, ind as i32));
    //             }
    //         }
    //     }
    //     self.cells = x;
    // }
}
