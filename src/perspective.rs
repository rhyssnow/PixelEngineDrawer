use sdl3::pixels::Color;
use sdl3::render::Texture;
use sdl3::render::{FPoint, FRect, WindowCanvas};
use sdl3::video::Window;

pub fn interpolateGeometry (mut verticalAngle: f32, horizontalAngle: f32, rect: FRect, mut ballastPoint: (f32, f32, f32), window: &Window) -> (FPoint, FPoint, FPoint, FPoint) {
    let cameraAngle = 45.0;
    verticalAngle += cameraAngle;

    let YZRatio =  90.0/ cameraAngle;
    ballastPoint.1 += ballastPoint.2 /YZRatio;

    let depthH = rect.w * horizontalAngle.to_radians().sin();
    let widthH = rect.w * horizontalAngle.to_radians().cos();
    let height = rect.h * verticalAngle.to_radians().sin();
    let heightDepth = rect.h * verticalAngle.to_radians().cos();
    let depthV = heightDepth * horizontalAngle.to_radians().cos();
    let widthV = heightDepth * horizontalAngle.to_radians().sin();

    let x = ballastPoint.0;
    let y = ballastPoint.1;
    let z = ballastPoint.2;

    let pointTL = (x - widthH / 2.0 + widthV / 2.0, y + height / 2.0, z - depthH / 2.0 + depthV / 2.0);
    let pointTR = (x + widthH / 2.0 + widthV / 2.0, y + height / 2.0, z + depthH / 2.0 + depthV / 2.0);
    let pointBL = (x - widthH / 2.0 - widthV / 2.0, y - height / 2.0, z + depthH / 2.0 - depthV / 2.0);
    let pointBR = (x + widthH / 2.0 - widthV / 2.0, y - height / 2.0, z - depthH / 2.0 - depthV / 2.0);

    let pointTL = projectPoint(pointTL.0, pointTL.1, pointTL.2, window);
    let pointTR = projectPoint(pointTR.0, pointTR.1, pointTR.2, window);
    let pointBL = projectPoint(pointBL.0, pointBL.1, pointBL.2, window);
    let pointBR = projectPoint(pointBR.0, pointBR.1, pointBR.2, window);

    (pointTL, pointTR, pointBL, pointBR)
}

fn projectPoint (mut x: f32, mut y: f32, z: f32, window: &Window) -> FPoint {
    let focal = 320.0;
    if x == 0.0 {
        x = 0.1;
    }
    if y == 0.0 {
        y = 0.1;
    }
    let sx = window.size_in_pixels().0 as f32 /2.0 + focal * x / z;
    let sy = window.size_in_pixels().1 as f32 /2.0 - focal * y / z;

    FPoint { x: sx, y: sy }
}

pub fn scanlineRender (pointTL: FPoint, pointTR: FPoint, pointBL: FPoint, pointBR: FPoint, renderer: &mut WindowCanvas, image: &Texture) {
    //logic goes here
    //tmp
    renderer.set_draw_color(Color::RGB(255, 255, 255));
    renderer.draw_line(pointTL, pointTR).unwrap();
    renderer.draw_line(pointTR, pointBR).unwrap();
    renderer.draw_line(pointBR, pointBL).unwrap();
    renderer.draw_line(pointBL, pointTL).unwrap();
}