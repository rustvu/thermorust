//! A simple heat diffusion simulation.

use nannou::{image, prelude::*};

// Size of the grid
const SIZE_X: usize = 320;
const SIZE_Y: usize = 240;

// Diffusion constant
const ALPHA: f64 = 0.25;
const SOURCE_INTENSITY: f64 = 0.01;

// Image coordinates: (0, 0) is the top left, and y increases downward.
type Grid = [[f64; SIZE_Y]; SIZE_X];
struct Model {
    source: Box<Grid>, // heat source
    temperature: Box<Grid>,
}

fn model(_app: &App) -> Model {
    let source_img = image::open("rustvu.png").unwrap().to_luma16();
    let x_offset = (SIZE_X - source_img.width() as usize) / 2;
    let y_offset = (SIZE_Y - source_img.height() as usize) / 2;

    let mut source = Box::new([[0.0; SIZE_Y]; SIZE_X]);
    for (x, y, pixel) in source_img.enumerate_pixels() {
        let grid_x = x as usize + x_offset;
        let grid_y = y as usize + y_offset;
        source[grid_x][grid_y] = SOURCE_INTENSITY * pixel[0] as f64 / u16::MAX as f64;
    }

    Model {
        source,
        temperature: Box::new([[0.0; SIZE_Y]; SIZE_X]),
    }
}

fn update(_app: &App, model: &mut Model, _update: Update) {
    let mut new_temperature = Box::new([[0.0; SIZE_Y]; SIZE_X]);

    for x in 1..SIZE_X - 1 {
        for y in 1..SIZE_Y - 1 {
            let laplacian = model.temperature[x - 1][y]
                + model.temperature[x + 1][y]
                + model.temperature[x][y - 1]
                + model.temperature[x][y + 1]
                - 4.0 * model.temperature[x][y];
            new_temperature[x][y] = model.temperature[x][y] + ALPHA * laplacian + model.source[x][y]
        }
    }

    model.temperature = new_temperature;
}

fn view(app: &App, model: &Model, frame: Frame) {
    let rect = app.window_rect();
    let draw = app.draw();
    draw.background().color(BLACK);

    let sx = rect.w() / SIZE_X as f32;
    let sy = rect.h() / SIZE_Y as f32;

    for (x, col) in model.temperature.iter().enumerate() {
        for (y, &temperature) in col.iter().enumerate() {
            let c = colorous::INFERNO.eval_continuous(temperature.clamp(0.0, 1.0));
            draw.rect()
                .x_y(
                    rect.left() + sx * (x as f32 + 0.5),
                    rect.top() - sy * (y as f32 + 0.5),
                )
                .w_h(sx, sy)
                .color(rgb8(c.r, c.g, c.b));
        }
    }

    draw.to_frame(app, &frame).unwrap();
}

fn main() {
    nannou::app(model).update(update).simple_window(view).run();
}
