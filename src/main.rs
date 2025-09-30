use nannou::color::WHITE;
use nannou::{app, App, Frame};

fn main() {
    app(Model::new).view(view).run();
}

struct Model {}

impl Model {
    fn new(app: &App) -> Self {
        app.new_window().build().expect("Failed to open window.");
        Self {}
    }
}

fn view(app: &App, model: &Model, frame: Frame) {
    frame.clear(WHITE);
    
    let draw = app.draw();
    draw.to_frame(app, &frame).unwrap();
}
