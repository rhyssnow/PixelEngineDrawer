use rfd::FileDialog;
use sdl3::EventPump;
use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect, Texture, WindowCanvas};
use sdl3::surface::Surface;
use sdl3::ttf::Font;
use crate::perspective::{fpoint3d, renderObject};
use crate::PixelUI::meshBox;
use crate::parse::{parseFromJson, parseIntoJson};

#[derive(Clone)]
pub(crate) struct button {
    pub active: bool,
    pub pressed: bool,
    pub(crate) hitbox: FRect,
    pub textRenderArea: FRect,
    pub(crate) text: String,
    pub texturePos: usize,
}

impl button {
    pub fn new(x: f32, y: f32, width: f32, height: f32, texturePos: usize, textureVec: &mut Vec<Texture>, text: String, renderer: &WindowCanvas, font: &Font) -> button {
        let textSurface = font.render(&*text).blended(Color::RGB(245, 245, 245)).unwrap();
        let textTexture = renderer.create_texture_from_surface(&textSurface).unwrap();

        drop(textSurface);

        textureVec.push(textTexture);
        button {text,active: false, pressed: false, hitbox: FRect::new(x, y, width, height), textRenderArea: FRect::new(0.0,0.0,0.0,0.0), texturePos }
    }

    pub(crate) fn input(&mut self, events: &EventPump, meshBox: &meshBox, mousePressed: bool) {
        let usedHitbox = FRect::new(
            self.hitbox.x * meshBox.scalingFactor,
            self.hitbox.y * meshBox.scalingFactor,
            self.hitbox.w * meshBox.scalingFactor,
            self.hitbox.h * meshBox.scalingFactor
        );
        if frectContains(events.mouse_state().x(), events.mouse_state().y(), usedHitbox) {
            self.active = true;
        } else {
            self.active = false;
        }

        if mousePressed && self.active {
            self.pressed = true;
        }
        else {
            self.pressed = false;
        }
    }

    pub(crate) fn render(&mut self, renderer: &mut WindowCanvas, textureVec: &Vec<Texture>, meshBox: &meshBox) {
        let usedHitbox = FRect::new(
            self.hitbox.x * meshBox.scalingFactor,
            self.hitbox.y * meshBox.scalingFactor,
            self.hitbox.w * meshBox.scalingFactor,
            self.hitbox.h * meshBox.scalingFactor
        );
        let radius = usedHitbox.h / 2.0;
        let borderColor = match self.active {
            true => Color::RGB(200, 200, 200),
            false => Color::RGB(150, 150, 150)
        };
        let color = match self.active {
            true => Color::RGB(105, 105, 105),
            false => Color::RGB(55, 55, 55)
        };
        let mut rectRenderRect = FRect::new(
            usedHitbox.x + radius,
            usedHitbox.y,
            usedHitbox.w - usedHitbox.h,
            usedHitbox.h + 1.0
        );
        renderCircle(renderer, rectRenderRect.x, rectRenderRect.y + radius, radius, borderColor);
        renderCircle(renderer, rectRenderRect.x + rectRenderRect.w, rectRenderRect.y + radius, radius, borderColor);
        renderer.set_draw_color(borderColor);
        renderer.fill_rect(rectRenderRect).unwrap();

        renderCircle(renderer, rectRenderRect.x, rectRenderRect.y + radius, radius - 2.0, color);
        renderCircle(renderer, rectRenderRect.x + rectRenderRect.w, rectRenderRect.y + radius, radius - 2.0, color);

        rectRenderRect.x += 2.0;
        rectRenderRect.y += 2.0;
        rectRenderRect.w -= 4.0;
        rectRenderRect.h -= 4.0;

        renderer.set_draw_color(color);
        renderer.fill_rect(rectRenderRect).unwrap();

        rectRenderRect.y += 3.0;
        rectRenderRect.h -= 6.0;
        rectRenderRect.x = rectRenderRect.x + rectRenderRect.w /2.0;

        rectRenderRect.w = rectRenderRect.h * 0.4 * self.text.len() as f32;

        rectRenderRect.x -= rectRenderRect.w /2.0;
        self.textRenderArea = rectRenderRect;
        renderer.copy(&textureVec[self.texturePos], None, rectRenderRect).unwrap();
    }
}

pub(crate) trait buttonTrait {
    fn asButton(&mut self) -> &mut button;
}

pub struct backgroundButton {
    button: button,
}

impl buttonTrait for backgroundButton {
    fn asButton(&mut self) -> &mut button {&mut self.button}
}

impl backgroundButton {
    pub fn new ( x: f32, y: f32, width: f32, height: f32, texturePos: usize, text: String, renderer: &WindowCanvas, textureVec: &mut Vec<Texture>, font: &Font) -> backgroundButton{ backgroundButton{button: button::new(x, y, width, height, texturePos, textureVec, text, renderer, font)} }
    pub fn update (&self, backgroundObject: &mut Option<renderObject>, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) {
        if self.button.pressed {
            let file = FileDialog::new().add_filter("rust", &["png"]).set_directory("~").pick_file();
            match file {
                Some(file) => {
                    match backgroundObject {
                        Some(object) => {
                            let surface = Surface::load_png(&file).unwrap();
                            let mut texture = renderer.create_texture_from_surface(&surface).unwrap();
                            texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);
                            
                            object.imageDimensions.0 = texture.width() as f32;
                            object.imageDimensions.1 = texture.height() as f32;
                            object.path = file.display().to_string();
                            
                            textureVec[object.texPos] = texture;
                            
                        }
                        None => {
                            let surface = Surface::load_png(&file).unwrap();
                            let mut texture = renderer.create_texture_from_surface(&surface).unwrap();
                            texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);

                            *backgroundObject = Some(renderObject::new(fpoint3d { x: 0.0, y: -60.0, z: 20.0 }, (texture.width() as f32, texture.height() as f32), textureVec.len(), 0.0, 0.0, file.to_path_buf().file_name().unwrap().to_str().unwrap().to_string()));

                            textureVec.push(texture);
                        }
                    }
                }
                None => {}
            }
        }
    }
}

pub struct addButton {
    button: button,
}

impl buttonTrait for addButton {
    fn asButton(&mut self) -> &mut button {&mut self.button}
}

impl addButton {
    pub fn new ( x: f32, y: f32, width: f32, height: f32, texturePos: usize, text: String, renderer: &WindowCanvas, textureVec: &mut Vec<Texture>, font: &Font) -> addButton{ addButton{button: button::new(x, y, width, height, texturePos, textureVec, text, renderer, font)} }
    pub fn update (&self, renderObjects: &mut Vec<renderObject>, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) {
        if self.button.pressed {
            let file = FileDialog::new().add_filter("rust", &["png"]).set_directory("~").pick_file();
            match file {
                Some(file) => {
                    let surface = Surface::load_png(&file).unwrap();
                    let mut texture = renderer.create_texture_from_surface(&surface).unwrap();
                    texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);

                    renderObjects.push(renderObject::new(fpoint3d { x: 0.0, y: -60.0 - texture.height() as f32 / 2.9057187017, z: 20.0 }, (texture.width() as f32, texture.height() as f32), textureVec.len(), 0.0, -45.0, file.to_path_buf().file_name().unwrap().to_str().unwrap().to_string()));

                    textureVec.push(texture);
                }
                None => {}
            }
        }
    }
}

pub struct openButton {
    button: button,
}

impl buttonTrait for openButton {
    fn asButton(&mut self) -> &mut button {&mut self.button}
}

impl openButton {
    pub fn new ( x: f32, y: f32, width: f32, height: f32, texturePos: usize, text: String, renderer: &WindowCanvas, textureVec: &mut Vec<Texture>, font: &Font) -> openButton{ openButton{button: button::new(x, y, width, height, texturePos, textureVec, text, renderer, font)} }
    pub fn update (&mut self, renderObjects: &mut Vec<renderObject>, backgroundObject: &mut Option<renderObject>, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) {
        if self.button.pressed {
            let file = FileDialog::new().add_filter("rust", &["json"]).pick_file();
            match file {
                Some(file) => {
                    let result = parseFromJson(file.into_string().unwrap(), textureVec, renderer);
                    *renderObjects = result.0;
                    *backgroundObject = result.1;
                }
                None => {}
            }
        }
    }
}

pub struct saveButton {
    button: button,
}

impl buttonTrait for saveButton {
    fn asButton(&mut self) -> &mut button {&mut self.button}
}

impl saveButton {
    pub fn new ( x: f32, y: f32, width: f32, height: f32, texturePos: usize, text: String, renderer: &WindowCanvas, textureVec: &mut Vec<Texture>, font: &Font) -> saveButton{ saveButton{button: button::new(x, y, width, height, texturePos, textureVec, text, renderer, font)} }
    pub fn update (&mut self, renderObjects: &mut Vec<renderObject>, backgroundObject: &mut Option<renderObject>, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) {
        if self.button.pressed {
            let file = FileDialog::new().pick_folder();
            match file {
                Some(file) => {
                    parseIntoJson(backgroundObject, renderObjects, file.into_string().unwrap());
                }
                None => {}
            }
        }
    }
}


fn frectContains (pointX: f32, pointY: f32, rect: FRect) -> bool{
    let mut isWithin = true;

    if pointX < rect.x || pointX > rect.x + rect.w {
        isWithin = false;
    }
    if pointY < rect.y || pointY > rect.y + rect.h {
        isWithin = false;
    }

    isWithin
}

fn renderCircle(renderer: &mut WindowCanvas, centerX: f32, centerY: f32, radius:f32, color: Color) {
    renderer.set_draw_color(color);

    let mut offsetx = 0.0;
    let mut offsety = radius;
    let mut d = radius - 1.0;
    let status = 0.0;

    while offsety >= offsetx {
        renderer.draw_line(FPoint::new(centerX - offsety, centerY + offsetx), FPoint::new(centerX + offsety, centerY + offsetx)).unwrap();
        renderer.draw_line(FPoint::new(centerX - offsetx, centerY + offsety), FPoint::new(centerX + offsetx, centerY + offsety)).unwrap();
        renderer.draw_line(FPoint::new(centerX - offsetx, centerY - offsety), FPoint::new(centerX + offsetx, centerY - offsety)).unwrap();
        renderer.draw_line(FPoint::new(centerX - offsety, centerY - offsetx), FPoint::new(centerX + offsety, centerY - offsetx)).unwrap();


        if status < 0.0{
            break;
        }
        if d >= offsetx*2.0 {
            d -= offsetx*2.0 + 1.0;
            offsetx += 1.0;
        }
        else if d > 2.0 * (radius - offsety) {
            d += offsety*2.0 - 1.0;
            offsety -= 1.0;
        }
        else {
            d += 2.0*(offsety-offsetx-1.0);
            offsety -= 1.0;
            offsetx += 1.0;
        }
    }
}