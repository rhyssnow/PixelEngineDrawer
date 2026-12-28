#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::path::Path;
use std::time::Instant;
use sdl3::keyboard::{ Scancode};
use sdl3::mouse::MouseButton;
use sdl3::pixels::Color;
use sdl3::render::{ Texture, WindowCanvas};
use sdl3::ttf::Font;
use sdl3::video::Window;
use crate::perspective::{camera, fpoint3d, renderObject};
use crate::order::{sort};
use crate::PixelUI::{pixelUI, meshBox};

mod perspective;
mod order;
mod PixelUI;
mod parse;

fn main() {
    let videoSubsystem = sdl3::init().unwrap().video().unwrap();
    let window = videoSubsystem.window("PixelEngine Drawer", 1920, 1080).position_centered().resizable().vulkan().build().unwrap();
    let mut renderer = sdl3::render::create_renderer(window.clone(), None).unwrap();


    renderLoop(&mut renderer, &window);
}

fn renderLoop(renderer: &mut WindowCanvas, window: & Window) {
    let mut running = true;

    let mut textureVec: Vec<Texture> = Vec::new();
    let mut backgroundObject: Option<renderObject> = None;
    let mut renderObjects = Vec::new();
    let mut meshBox = meshBox::new(window);
    let mut pixelUI = pixelUI::new(&mut textureVec, renderer);

    let mut camera = camera{position: fpoint3d{x:0.0, y:-200.0, z:900.0}, verticalAngle: 0.0, horizontalAngle: 0.0};

    let mut activeObject: Option<usize> = None;

    let mut inputTime = Instant::now();

    let path = Path::new("src/PixelUI/DovesTypeText-Regular.ttf"); //here
    let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
    let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

    while running {
        let moved = input(&mut running, &mut camera, &mut inputTime, &mut renderObjects, &mut activeObject, window, &mut pixelUI, &mut meshBox);
        render(&mut textureVec, renderer, window, &mut renderObjects, &mut camera, &mut activeObject, &mut pixelUI, &mut meshBox, &mut backgroundObject, &font, moved);
        update(&mut pixelUI, &mut textureVec, renderer, &mut backgroundObject, &mut renderObjects);

        renderer.set_draw_color(Color::RGB(0, 0, 0));

        renderer.present();
        renderer.clear();
    }
}

fn input (running: &mut bool, camera: &mut camera, time: &mut Instant, renderObjects: &mut Vec<renderObject>, activeObject: &mut Option<usize>, window: &Window, pixelUI: &mut pixelUI, meshBox: &mut meshBox) -> bool {
    let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();

    let keyboardState = eventPump.keyboard_state();
    let movement = time.elapsed().as_secs_f32() * 300.0;
    *time = Instant::now();

    let cameraCos = camera.horizontalAngle.to_radians().cos();
    let cameraSin = camera.horizontalAngle.to_radians().sin();

    let mut moved = false;
    
    if activeObject.is_none() {
        if keyboardState.is_scancode_pressed(Scancode::W) {
            camera.position.z -= movement * cameraCos;
            camera.position.x += movement * cameraSin;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::S) {
            camera.position.z += movement * cameraCos;
            camera.position.x -= movement * cameraSin;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::D) {
            camera.position.x -= movement * cameraCos;
            camera.position.z -= movement * cameraSin;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::A) {
            camera.position.x += movement * cameraCos;
            camera.position.z += movement * cameraSin;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::Space) {
            camera.position.y -= movement;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::LShift) {
            camera.position.y += movement;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::Up) {
            camera.verticalAngle -= movement / 4.0;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::Down) {
            camera.verticalAngle += movement / 4.0;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::Left) {
            camera.horizontalAngle += movement / 4.0;
            moved = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::Right) {
            camera.horizontalAngle -= movement / 4.0;
            moved = true;
        }
    }

    match activeObject {
        Some(id) => {
            renderObjects[*id].input(&mut eventPump, movement, camera.horizontalAngle);
        }
        None => {}
    }

    let mouseState = eventPump.mouse_state();

    let mut mousePressed = false;

    for event in eventPump.poll_iter() {
        use sdl3::event::Event;
        match event {
            Event::Quit { .. } => {
                *running = false;
            },
            Event::MouseButtonDown { mouse_btn, .. } => {
                if mouse_btn == MouseButton::Left {
                    sort(renderObjects, activeObject);
                    mousePressed = true;
                    let mut pressed = false;

                    for (i, renderObject) in renderObjects.iter_mut().enumerate().rev(){
                        if renderObject.pressed(mouseState.x(), mouseState.y(), window) {
                            pressed = true;
                            *activeObject = Some(i);
                            break;
                        }
                    }

                    if !pressed {
                        *activeObject = None;
                    }
                }
            }
            _ => {}
        }
    }

    pixelUI.input(running, window, meshBox, &mut eventPump, mousePressed);

    moved
}


fn render(textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, renderObjects: &mut Vec<renderObject>, camera: &mut camera, activeObject:  &mut Option<usize>, pixelUI: &mut pixelUI, meshBox: &mut meshBox, backgroundObject: &mut Option<renderObject>, font: &Font, moved: bool) {
    match backgroundObject{
        Some(object) => {
            object.render(camera, renderer, &textureVec[object.texPos], window);
        }
        None => {}
    }

    sort(renderObjects, activeObject);

    for renderObject in renderObjects.iter_mut() {
        renderObject.render(camera, renderer, &textureVec[renderObject.texPos], window);
    }

    match activeObject {
        Some(id) => {
            renderObjects[*id].activeRender(renderer, window);
        }
        None => {}
    }

    pixelUI.render(textureVec, renderer, window, meshBox, font, camera, moved);
}

fn update (pixelUI: &mut pixelUI, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, backgroundObject: &mut Option<renderObject>, renderObjects: &mut Vec<renderObject>) {
    pixelUI.update(textureVec, renderer, backgroundObject, renderObjects);
}