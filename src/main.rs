#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::time::Instant;
use rfd::FileDialog;
use sdl3::keyboard::{Keycode, Scancode};
use sdl3::libc::time;
use sdl3::pixels::Color;
use sdl3::render::{ScaleMode, Texture, WindowCanvas};
use sdl3::surface::Surface;
use sdl3::video::Window;
use crate::perspective::{camera, fpoint3d, renderObject};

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

    let mut camera = camera{position: fpoint3d{x:0.0, y:0.0, z:200.0}, angle: 30.0};

    let mut inputTime = Instant::now();
    while running {
        input(&mut running, &mut camera, &mut inputTime);
        render(&image, renderer, window, &mut renderObject, &camera);

        renderer.set_draw_color(Color::RGB(0, 0, 0));

        renderer.present();
        renderer.clear();
    }
}

fn input (running: &mut bool, camera: &mut camera, time: &mut Instant) {
    let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();

    let keyboardState = eventPump.keyboard_state();
    let movement = time.elapsed().as_secs_f32() * 500.0;
    *time = Instant::now();

    let scalingFactorD = camera.angle.to_radians().cos();
    let scalingFactorH = camera.angle.to_radians().sin();

    if keyboardState.is_scancode_pressed(Scancode::W) {
        camera.position.z -= movement * scalingFactorD;
        camera.position.y -= movement;
    }
    if keyboardState.is_scancode_pressed(Scancode::S) {
        camera.position.z += movement * scalingFactorD;
        camera.position.y += movement;
    }
    if keyboardState.is_scancode_pressed(Scancode::D) {
        camera.position.x -= movement * (1.0 + scalingFactorD);
    }
    if keyboardState.is_scancode_pressed(Scancode::A) {
        camera.position.x += movement * (1.0 + scalingFactorD);
    }
    if keyboardState.is_scancode_pressed(Scancode::Space) {
        camera.position.y -= movement;
        camera.position.z += movement * scalingFactorH;
    }
    if keyboardState.is_scancode_pressed(Scancode::LShift) {
        camera.position.y += movement;
        camera.position.z -= movement * scalingFactorH;
    }

    for event in eventPump.poll_iter() {
        use sdl3::event::Event;
        match event {
            Event::Quit { .. } => {
                *running = false;
            },
            Event::MouseWheel { y, .. } => {
                camera.position.z += (camera.position.z / 20.0 + 1.0) * y;
            }
            _ => {}
        }
    }
}


fn render(image: &Texture, renderer: &mut WindowCanvas, window: &Window, renderObject: &mut renderObject, cameraPosition: &camera) {
    renderObject.render(cameraPosition, renderer, image, window)
}