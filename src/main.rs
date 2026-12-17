#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use rfd::FileDialog;
use sdl3::pixels::Color;
use sdl3::render::{ScaleMode, Texture, WindowCanvas};
use sdl3::surface::Surface;
use sdl3::video::Window;
use crate::perspective::{fpoint3d, renderObject};

mod perspective;

fn main() {
    let videoSubsystem = sdl3::init().unwrap().video().unwrap();
    let window = videoSubsystem.window("PixelEngine Drawer", 1920, 1080).position_centered().opengl().build().unwrap();
    let mut renderer = sdl3::render::create_renderer(window.clone(), None).unwrap();

    let file = FileDialog::new().add_filter("rust", &["png"]).set_directory("~").pick_file();

    let imageSurface = Surface::load_png(file.unwrap()).unwrap();
    let mut imageTexture = renderer.create_texture_from_surface(&imageSurface).unwrap();
    imageTexture.set_scale_mode(ScaleMode::Nearest);

    renderLoop(&mut renderer, &window, imageTexture);
}

fn renderLoop(renderer: &mut WindowCanvas, window: & Window, image: Texture) {
    let mut running = true;

    let w = image.width() as f32;
    let h = image.height() as f32;

    let mut renderObject = renderObject::new(fpoint3d{x: 0.0, y: -0.0, z: 5.0}, (w, h), 0, 20.0, 0.0);

    while running {
        input(&mut running);
        render(&image, renderer, window, &mut renderObject);

        renderer.set_draw_color(Color::RGB(0, 0, 0));

        renderer.present();
        renderer.clear();
    }
}

fn input ( running: &mut bool) {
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


fn render(image: &Texture, renderer: &mut WindowCanvas, window: &Window, renderObject: &mut renderObject) {
    let cameraPosition = fpoint3d{x:0.0, y:0.0, z:200.0};
    renderObject.render(cameraPosition, renderer, image, window)
}