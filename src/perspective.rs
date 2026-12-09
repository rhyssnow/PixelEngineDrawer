use sdl3::pixels::Color;
use sdl3::render::Texture;
use sdl3::render::{FPoint, FRect, WindowCanvas};
use sdl3::video::Window;

pub fn interpolateGeometry (verticalAngle: f32, horizontalAngle: f32, rect: FRect, window: &Window) -> (FPoint, FPoint, FPoint, FPoint) {
    let mut pointTL = FPoint::new(rect.x, rect.y);
    let mut pointTR = FPoint::new(rect.x + rect.w, rect.y);
    let mut pointBL = FPoint::new(rect.x, rect.y + rect.h);
    let mut pointBR = FPoint::new(rect.x + rect.w, rect.y + rect.h);
    let centerPoint = FPoint::new(pointTL.x + rect.w/2.0, pointTR.y + rect.h/2.0);

    if verticalAngle == 0.0 {
        return (pointTL, pointTR, pointBL, pointBR);
    }

    let verticalPercentage = verticalAngle.to_radians().sin();
    let textureHeight = rect.h * verticalPercentage;

    let horizontalPercentage = horizontalAngle.to_radians().sin();
    let textureWidth = rect.w * horizontalPercentage;

    let vanishingPoint = FPoint::new(window.size_in_pixels().0 as f32 /2.0, window.size_in_pixels().1 as f32/2.0 - window.size_in_pixels().1 as f32 * verticalAngle.to_radians().tan());
    let mut verticalDifference = pointTL.y - vanishingPoint.y;

    let leftHorizontal = pointTL.x - vanishingPoint.x;
    let leftAngle = (leftHorizontal / ((verticalDifference*verticalDifference) + (leftHorizontal*leftHorizontal)).sqrt()).asin().to_degrees();

    let rightHorizontal = pointTR.x - vanishingPoint.x;
    let rightAngle = (rightHorizontal / ((verticalDifference*verticalDifference) + (rightHorizontal*rightHorizontal)).sqrt()).asin().to_degrees();

    pointTL.y = centerPoint.y - textureHeight / 2.0;
    pointTR.y = centerPoint.y - textureHeight / 2.0;
    pointBL.y = centerPoint.y + textureHeight / 2.0;
    pointBR.y = centerPoint.y + textureHeight / 2.0;

    pointTL.x = centerPoint.x - leftAngle.to_radians().tan() * verticalDifference;
    pointTR.x = centerPoint.x - rightAngle.to_radians().tan() * verticalDifference;

    verticalDifference += textureHeight;

    pointBL.x = centerPoint.x - leftAngle.to_radians().tan() * verticalDifference;
    pointBR.x = centerPoint.x - rightAngle.to_radians().tan() * verticalDifference;

    (pointTL, pointTR, pointBL, pointBR)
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