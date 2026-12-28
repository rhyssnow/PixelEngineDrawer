use std::path::Path;
use sdl3::EventPump;
use sdl3::pixels::Color;
use sdl3::render::{FRect, Texture, WindowCanvas};
use sdl3::ttf::Font;
use sdl3::video::Window;
use crate::perspective::{camera, renderObject};
use crate::PixelUI::button::{addButton, backgroundButton, buttonTrait, openButton, saveButton};

mod button;

pub struct meshBox {
    pub width: f32,
    pub height: f32,
    pub scalingFactor: f32,
}

impl meshBox {
    pub fn new(window: &Window) -> meshBox {
        let height = 1080.0;
        let scalingFactor = window.size_in_pixels().1 as f32 / height;
        let width = window.size_in_pixels().0 as f32 / scalingFactor;
        meshBox{ width, height, scalingFactor}
    }

    pub fn update(&mut self, window: &Window) {
        self.scalingFactor = window.size_in_pixels().1 as f32 / self.height;
        self.width = window.size_in_pixels().0 as f32 / self.scalingFactor;
    }
}

pub struct pixelUI {
    pub(crate) scene: String,
    pub start: bool,
    backgroundButton: backgroundButton,
    addButton: addButton,
    openButton: openButton,
    saveButton: saveButton,
    texturePos: usize
}

impl pixelUI {
    pub fn new (textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) -> pixelUI {
        let path = Path::new("src/PixelUI/DovesTypeText-Regular.ttf"); //here
        let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
        let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

        let text1 = font.render(&*("Camera Coordinates: ".to_string())).blended(Color::WHITE).unwrap();
        let t1Tex = renderer.create_texture_from_surface(&text1).unwrap();

        let text2 = font.render(&*("Vertical Angle ".to_string())).blended(Color::WHITE).unwrap();
        let t2Tex = renderer.create_texture_from_surface(&text2).unwrap();

        let text3 = font.render(&*("Horizontal Angle ".to_string())).blended(Color::WHITE).unwrap();
        let t3Tex = renderer.create_texture_from_surface(&text3).unwrap();

        let texPos = textureVec.len();

        textureVec.push(t1Tex);
        textureVec.push(t2Tex);
        textureVec.push(t3Tex);

        pixelUI {
            scene: "home".to_string(),
            start: false,
            backgroundButton: backgroundButton::new(25.0, 25.0, 350.0, 70.0, textureVec.len(), "Background".to_string(), renderer, textureVec, &font),
            addButton: addButton::new(400.0, 25.0, 150.0, 70.0, textureVec.len(), "Add".to_string(), renderer, textureVec, &font),
            openButton: openButton::new(575.0, 25.0, 200.0, 70.0, textureVec.len(), "Open".to_string(), renderer, textureVec, &font),
            saveButton: saveButton::new(800.0, 25.0, 200.0, 70.0, textureVec.len(), "Save".to_string(), renderer, textureVec, &font),
            texturePos: texPos,
        }
    }

    pub fn input (&mut self, running: &mut bool, window: &Window, meshBox: &meshBox, eventPump: &EventPump, mousePressed: bool) {
        //input goes here
        self.backgroundButton.asButton().input(eventPump, meshBox, mousePressed);
        self.addButton.asButton().input(eventPump, meshBox, mousePressed);
        self.openButton.asButton().input(eventPump, meshBox, mousePressed);
        self.saveButton.asButton().input(eventPump, meshBox, mousePressed);
    }

    pub fn update (&mut self, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, backgroundObject: &mut Option<renderObject>, renderObjects: &mut Vec<renderObject>) {
        if self.scene.contains("save") {
            self.start = true;
        }
        //update goes here
        self.backgroundButton.update(backgroundObject, textureVec, renderer);
        self.addButton.update(renderObjects, textureVec, renderer);
        self.openButton.update(renderObjects, backgroundObject, textureVec, renderer);
        self.saveButton.update(renderObjects, backgroundObject, textureVec, renderer);
    }

    pub fn render (&mut self, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, meshBox: &mut meshBox, font: &Font, camera: &camera, moved: bool) {
        meshBox.update(window);

        //render goes here
        self.backgroundButton.asButton().render(renderer, textureVec, meshBox);
        self.addButton.asButton().render(renderer, textureVec, meshBox);
        self.openButton.asButton().render(renderer, textureVec, meshBox);
        self.saveButton.asButton().render(renderer, textureVec, meshBox);

        let text1 = &*("X: ".to_string() +  format!("{0:.1}", camera.position.x).as_str() + " Y: " + format!("{0:.1}", camera.position.y).as_str() + " Z: " + format!("{0:.1}", camera.position.z).as_str());
        let text2 = &*("Vertical Angle ".to_string() + format!("{0:.1}", camera.verticalAngle).as_str());
        let text3 = &*("Horizontal Angle ".to_string() + format!("{0:.1}", camera.horizontalAngle).as_str());

        if moved {
            let text1 = font.render(text1).blended(Color::WHITE).unwrap();
            let t1Tex = renderer.create_texture_from_surface(&text1).unwrap();

            let text2 = font.render(text2).blended(Color::WHITE).unwrap();
            let t2Tex = renderer.create_texture_from_surface(&text2).unwrap();

            let text3 = font.render(text3).blended(Color::WHITE).unwrap();
            let t3Tex = renderer.create_texture_from_surface(&text3).unwrap();

            unsafe {
                sdl3::sys::render::SDL_DestroyTexture(textureVec[self.texturePos].raw());
                sdl3::sys::render::SDL_DestroyTexture(textureVec[self.texturePos+1].raw());
                sdl3::sys::render::SDL_DestroyTexture(textureVec[self.texturePos+2].raw());

                textureVec[self.texturePos] = t1Tex;
                textureVec[self.texturePos+1] = t2Tex;
                textureVec[self.texturePos+2] = t3Tex;

                sdl3::sys::surface::SDL_DestroySurface(text1.raw());
                sdl3::sys::surface::SDL_DestroySurface(text2.raw());
                sdl3::sys::surface::SDL_DestroySurface(text3.raw());
            }
        }

        let t1Rect = FRect::new(
            25.0, 855.0, 40.0*0.3*text1.len() as f32, 40.0,
        );
        let t2Rect = FRect::new(
            25.0, 930.0, 40.0*0.3*text2.len() as f32, 40.0,
        );
        let t3Rect = FRect::new(
            25.0, 1005.0, 40.0*0.3*text3.len() as f32, 40.0,
        );

        renderer.copy(&textureVec[self.texturePos], None, t1Rect).unwrap();
        renderer.copy(&textureVec[self.texturePos+1], None, t2Rect).unwrap();
        renderer.copy(&textureVec[self.texturePos+2], None, t3Rect).unwrap();
    }
}
