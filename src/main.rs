#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::path::Path;
use std::time::Instant;
use sdl3::keyboard::{ Scancode};
use sdl3::mouse::MouseButton;
use sdl3::pixels::Color;
use sdl3::render::{ Texture, WindowCanvas};
use sdl3::video::Window;
use crate::perspective::{camera, fpoint3d, renderObject};
use crate::order::{sort};
use crate::PixelUI::{pixelUI, meshBox};

mod perspective;
mod order;
mod PixelUI;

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

    let mut camera = camera{position: fpoint3d{x:0.0, y:0.0, z:200.0}, angle: -90.0};

    let mut activeObject: Option<usize> = None;

    let mut inputTime = Instant::now();
    while running {
        input(&mut running, &mut camera, &mut inputTime, &mut renderObjects, &mut activeObject, window, &mut pixelUI, &mut meshBox);
        render(&mut textureVec, renderer, window, &mut renderObjects, &mut camera, &mut activeObject, &mut pixelUI, &mut meshBox, backgroundObject);
        update(&mut pixelUI, &mut textureVec, renderer, &mut backgroundObject, &mut renderObjects);

        renderer.set_draw_color(Color::RGB(0, 0, 0));

        renderer.present();
        renderer.clear();
    }
}

fn input (running: &mut bool, camera: &mut camera, time: &mut Instant, renderObjects: &mut Vec<renderObject>, activeObject: &mut Option<usize>, window: &Window, pixelUI: &mut pixelUI, meshBox: &mut meshBox) {
    let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();

    let keyboardState = eventPump.keyboard_state();
    let movement = time.elapsed().as_secs_f32() * 300.0;
    *time = Instant::now();

    let scalingFactorD = camera.angle.to_radians().cos();
    let scalingFactorH = camera.angle.to_radians().sin();

    if activeObject.is_none() {
        if keyboardState.is_scancode_pressed(Scancode::W) {
            camera.position.z -= movement;
        }
        if keyboardState.is_scancode_pressed(Scancode::S) {
            camera.position.z += movement;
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
        if keyboardState.is_scancode_pressed(Scancode::Up) {
            camera.angle += movement / 4.0;
        }
        if keyboardState.is_scancode_pressed(Scancode::Down) {
            camera.angle -= movement / 4.0;
        }
    }

    match activeObject {
        Some(id) => {
            renderObjects[*id].input(&mut eventPump, movement, camera.angle);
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
                    sort(renderObjects, activeObject, camera);
                    mousePressed = true;
                    let mut pressed = false;

                    for (i, renderObject) in renderObjects.iter_mut().enumerate().rev(){
                        if renderObject.pressed(mouseState.x(), mouseState.y(), window, camera) {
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
}


fn render(textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, renderObjects: &mut Vec<renderObject>, camera: &mut camera, activeObject:  &mut Option<usize>, pixelUI: &mut pixelUI, meshBox: &mut meshBox, backgroundObject: Option<renderObject>) {
    match backgroundObject{
        Some(mut object) => {
            object.render(camera, renderer, &textureVec[object.texPos], window);
        }
        None => {}
    }

    sort(renderObjects, activeObject, camera);

    for renderObject in renderObjects.iter_mut() {
        renderObject.render(camera, renderer, &textureVec[renderObject.texPos], window);
    }

    match activeObject {
        Some(id) => {
            renderObjects[*id].activeRender(renderer, window, camera);
        }
        None => {}
    }

    pixelUI.render(textureVec, renderer, window, meshBox);
}

fn update (pixelUI: &mut pixelUI, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, backgroundObject: &mut Option<renderObject>, renderObjects: &mut Vec<renderObject>) {
    pixelUI.update(textureVec, renderer, backgroundObject, renderObjects);
}