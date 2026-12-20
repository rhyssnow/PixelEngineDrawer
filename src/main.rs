#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::time::Instant;
use rfd::FileDialog;
use sdl3::keyboard::{ Scancode};
use sdl3::mouse::MouseButton;
use sdl3::pixels::Color;
use sdl3::render::{ScaleMode, Texture, Vertex, WindowCanvas};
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

    let mut renderObjects = Vec::new();
    renderObjects.push(renderObject::new(fpoint3d{x: 0.0, y: -50.0, z: 50.0}, (w, h), 0, 0.0, 0.0));
    //renderObjects.push(renderObject::new(fpoint3d{x: 10.0, y: -50.0, z: 5.0}, (w, h), 0, 20.0, 0.0));
    //renderObjects.push(renderObject::new(fpoint3d{x: -10.0, y: 50.0, z: 5.0}, (w, h), 0, 20.0, 0.0));

    let mut camera = camera{position: fpoint3d{x:0.0, y:0.0, z:200.0}, angle: -60.0};

    let mut activeObject: Option<usize> = None;

    let mut inputTime = Instant::now();
    while running {
        input(&mut running, &mut camera, &mut inputTime, &mut renderObjects, &mut activeObject, window);
        render(&image, renderer, window, &mut renderObjects, &camera, &activeObject);

        renderer.set_draw_color(Color::RGB(0, 0, 0));

        renderer.present();
        renderer.clear();
    }
}

fn input (running: &mut bool, camera: &mut camera, time: &mut Instant, renderObjects: &mut Vec<renderObject>, activeObject: &mut Option<usize>, window: &Window) {
    let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();

    let keyboardState = eventPump.keyboard_state();
    let movement = time.elapsed().as_secs_f32() * 300.0;
    *time = Instant::now();

    let scalingFactorD = camera.angle.to_radians().cos();
    let scalingFactorH = camera.angle.to_radians().sin();

    if activeObject.is_none() {
        if keyboardState.is_scancode_pressed(Scancode::W) {
            camera.position.z -= movement * scalingFactorD;
        }
        if keyboardState.is_scancode_pressed(Scancode::S) {
            camera.position.z += movement * scalingFactorD;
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
    }

    match activeObject {
        Some(id) => {
            renderObjects[*id].input(&mut eventPump, movement, camera.angle);
        }
        None => {}
    }

    let mouseState = eventPump.mouse_state();

    for event in eventPump.poll_iter() {
        use sdl3::event::Event;
        match event {
            Event::Quit { .. } => {
                *running = false;
            },
            Event::MouseWheel { y, .. } => {
                camera.position.z += (camera.position.z / 20.0 + 1.0) * y;
            }
            Event::MouseButtonDown { mouse_btn, .. } => {
                if mouse_btn == MouseButton::Left {
                    renderObjects.sort_by(|a, b| ((a.ballastPoint.z * camera.angle.to_radians().cos()) + (-a.ballastPoint.y * camera.angle.to_radians().sin())).partial_cmp(&((b.ballastPoint.z * camera.angle.to_radians().cos()) + (-b.ballastPoint.y * camera.angle.to_radians().sin()))).unwrap());
                    let mut pressed = false;

                    for (i, renderObject) in renderObjects.iter().enumerate() {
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
}


fn render(image: &Texture, renderer: &mut WindowCanvas, window: &Window, renderObjects: &mut Vec<renderObject>, camera: &camera, activeObject: &Option<usize>) {
    let mut renderDivisions: Vec<(Vec<u32>, (usize, f32), usize)> = Vec::new();
    //let mut vertices = Vec::new();

    for (i, renderObject) in renderObjects.iter_mut().enumerate() {
        let mut result = renderObject.render(camera, renderer, image, window);
        renderer.render_geometry(&result.0, Some(image), &*result.1.0).unwrap();

        /*vertices.push(result.0);

        let mut indiceCount = 0;
        while indiceCount < result.1.0.len() {
            let mut division = Vec::new();
            let divisionCurrent = indiceCount / 6;
            division.push(result.1.0[indiceCount]);
            division.push(result.1.0[indiceCount + 1]);
            division.push(result.1.0[indiceCount + 2]);
            division.push(result.1.0[indiceCount + 3]);
            division.push(result.1.0[indiceCount + 4]);
            division.push(result.1.0[indiceCount + 5]);

            renderDivisions.push((division, result.1.1[divisionCurrent], i));
            indiceCount += 6;
        }

         */
    }

    renderDivisions.sort_by(|a, b| b.1.1.partial_cmp(&a.1.1).unwrap());

    for division in renderDivisions.iter() {
        //renderer.render_geometry(&*vertices[division.2], Some(image), &division.0).unwrap();
    }

    match activeObject {
        Some(id) => {
            renderObjects[*id].activeRender(renderer, window, camera);
        }
        None => {}
    }
}

