#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use rfd::FileDialog;
use sdl3::pixels::Color;
use sdl3::render::{FRect, Texture, WindowCanvas};
use sdl3::surface::Surface;
use sdl3::video::Window;
use crate::perspective::{interpolateGeometry, scanlineRender};

mod perspective;

fn main() {
    let videoSubsystem = sdl3::init().unwrap().video().unwrap();
    let window = videoSubsystem.window("PixelEngine Drawer", 1920, 1080).position_centered().opengl().build().unwrap();
    let mut renderer = sdl3::render::create_renderer(window.clone(), None).unwrap();

    let file = FileDialog::new().add_filter("rust", &["png"]).set_directory("~").pick_file();

    let imageSurface = Surface::load_png(file.unwrap()).unwrap();
    let mut imageTexture = renderer.create_texture_from_surface(imageSurface).unwrap();
    imageTexture.set_scale_mode(sdl3::render::ScaleMode::Nearest);

    renderLoop(&mut renderer, &window, imageTexture);
}

fn renderLoop(renderer: &mut WindowCanvas, window: & Window, imageTexture: Texture) {
    let mut running = true;
    let scalingFactor = 320.0;

    //let w = imageTexture.width() as f32 * scalingFactor;
    //let h = imageTexture.height() as f32 * scalingFactor;
    let w = 40.0;
    let h = 40.0;
    let x = (window.size_in_pixels().0 as f32 - w) / 2.0;
    let y = (window.size_in_pixels().1 as f32 - h) / 2.0;

    let imageLocation = FRect::new(x, y, w, h);

    while running {
        input(&mut running, window);
        render(&imageTexture, renderer, window, imageLocation);

        renderer.set_draw_color(Color::RGB(0, 0, 0));

        renderer.present();
        renderer.clear();
    }
}

fn input ( running: &mut bool, window: &Window) {
    let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();

    for event in eventPump.poll_iter() {
        use sdl3::event::Event;
        match event {
            Event::Quit { .. } => {
                *running = false;
            },
            _ => {}
        }
    }
}

fn render(imageTexture: &Texture, renderer: &mut WindowCanvas, window: &Window, imageLocation: FRect) {
    let points = interpolateGeometry(60.0, 0.0, imageLocation, (0.0, 0.0, 30.0), window);
    scanlineRender(points.0, points.1, points.2, points.3, renderer, imageTexture);
}