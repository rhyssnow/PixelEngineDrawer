use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use sdl3::render::{Texture, WindowCanvas};
use sdl3::surface::Surface;
use serde_json::{Value, json};
use crate::perspective::{fpoint3d, renderObject};

pub fn parseIntoJson (backgroundObject: &Option<renderObject>, renderObjects: & Vec<renderObject>, path: String) {
    let mut objects: Vec<Value> = Vec::new();

    fs::create_dir_all(path.clone() + "/assets").unwrap();

    for object in renderObjects {
        fs::copy(object.path.clone(), path.clone() + "/assets/" + object.path.file_name().unwrap().to_str().unwrap()).unwrap();
        objects.push(json!({
            "ballastPoint": object.ballastPoint,
            "imageDimensions": object.imageDimensions,
            "path": "assets/".to_string() + object.path.file_name().unwrap().to_str().unwrap(),
            "verticalAngle": object.verticalAngle,
            "horizontalAngle": object.horizontalAngle,
        }))
    }

    let mut dataMap = serde_json::Map::new();
    dataMap.insert("objects".to_string(), json!(objects));
    match backgroundObject {
        Some(object) => {
            fs::copy(object.path.clone(), path.clone() + "/assets").unwrap();
            dataMap.insert("background".to_string(), json!({
                "path": "assets/".to_string() + object.path.file_name().unwrap().to_str().unwrap(),
                "imageDimensions": object.imageDimensions,
            }));
        }
        None => {}
    }

    let data = Value::Object(dataMap);

    let mut file = File::create(path+"/[RenameSaveFile].json").unwrap();
    file.write_all(serde_json::to_string(&data).unwrap().as_bytes()).unwrap();
}

pub fn parseFromJson (path: PathBuf, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) -> (Vec<renderObject>, Option<renderObject>)  {
    let mut renderObjects = Vec::new();
    std::env::set_current_dir(path.parent().unwrap()).unwrap();

    let content  = fs::read_to_string(path).unwrap();
    let data: Value = serde_json::from_str(&content).unwrap();

    for object in data["objects"].as_array().unwrap() {
        let surface = Surface::load_png(&object["path"].as_str().unwrap()).unwrap();
        let mut texture = renderer.create_texture_from_surface(&surface).unwrap();
        texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);

        renderObjects.push(renderObject::new(
            fpoint3d{x: object["ballastPoint"]["x"].as_f64().unwrap() as f32, y: object["ballastPoint"]["y"].as_f64().unwrap() as f32, z: object["ballastPoint"]["z"].as_f64().unwrap() as f32 },
            (object["imageDimensions"][0].as_f64().unwrap() as f32, object["imageDimensions"][1].as_f64().unwrap() as f32),
            textureVec.len(),
            object["horizontalAngle"].as_f64().unwrap() as f32,
            object["verticalAngle"].as_f64().unwrap() as f32,
            PathBuf::from(object["path"].as_str().unwrap().to_string()),
        ));

        textureVec.push(texture);
    }

    let backgroundObject = match data.get("background") {
        Some(object) => {
            let surface = Surface::load_png(&object["path"].as_str().unwrap()).unwrap();
            let mut texture = renderer.create_texture_from_surface(&surface).unwrap();
            texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);
            textureVec.push(texture);

            Some(renderObject::new(
                fpoint3d{x: 0.0, y: 0.0, z: -60.0},
                (object["imageDimensions"][0].as_f64().unwrap() as f32, object["imageDimensions"][1].as_f64().unwrap() as f32),
                textureVec.len() - 1,
                0.0,
                0.0,
                PathBuf::from(object["path"].as_str().unwrap().to_string()),
            ))
        }
        None => {
            None
        }
    };

    (renderObjects, backgroundObject)
}