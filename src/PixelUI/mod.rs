use std::path::Path;
use sdl3::EventPump;
use sdl3::render::{ Texture, WindowCanvas};
use sdl3::video::Window;
use crate::perspective::renderObject;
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
}

impl pixelUI {
    pub fn new (textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) -> pixelUI {
        let path = Path::new("src/PixelUI/DovesTypeText-Regular.ttf"); //here
        let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
        let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

        pixelUI {
            scene: "home".to_string(),
            start: false,
            backgroundButton: backgroundButton::new(25.0, 25.0, 350.0, 70.0, textureVec.len(), "Background".to_string(), renderer, textureVec, &font),
            addButton: addButton::new(400.0, 25.0, 150.0, 70.0, textureVec.len(), "Add".to_string(), renderer, textureVec, &font),
            openButton: openButton::new(575.0, 25.0, 200.0, 70.0, textureVec.len(), "Open".to_string(), renderer, textureVec, &font),
            saveButton: saveButton::new(800.0, 25.0, 200.0, 70.0, textureVec.len(), "Save".to_string(), renderer, textureVec, &font),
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

    pub fn render (&mut self, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, meshBox: &mut meshBox) {
        meshBox.update(window);

        //render goes here
        self.backgroundButton.asButton().render(renderer, textureVec, meshBox);
        self.addButton.asButton().render(renderer, textureVec, meshBox);
        self.openButton.asButton().render(renderer, textureVec, meshBox);
        self.saveButton.asButton().render(renderer, textureVec, meshBox);
    }
}
