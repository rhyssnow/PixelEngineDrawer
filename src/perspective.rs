use std::time::Instant;
use sdl3::pixels::Color;
use sdl3::render::Texture;
use sdl3::render::{FPoint, FRect, WindowCanvas};
use sdl3::video::Window;

pub fn interpolateGeometry (mut verticalAngle: f32, horizontalAngle: f32, imageDimensions: (f32, f32), mut ballastPoint: (f32, f32, f32)) -> ((f32, f32, f32), (f32, f32, f32), (f32, f32, f32), (f32, f32, f32)) {
    let cameraAngle = 45.0;
    verticalAngle += cameraAngle;

    let YZRatio =  90.0/ cameraAngle;
    ballastPoint.1 += ballastPoint.2 /YZRatio;

    let depthH = imageDimensions.0 * horizontalAngle.to_radians().sin();
    let widthH = imageDimensions.0 * horizontalAngle.to_radians().cos();
    let height = imageDimensions.1 * verticalAngle.to_radians().sin();
    let heightDepth = imageDimensions.1 * verticalAngle.to_radians().cos();
    let depthV = heightDepth * horizontalAngle.to_radians().cos();
    let widthV = heightDepth * horizontalAngle.to_radians().sin();

    let x = ballastPoint.0;
    let y = ballastPoint.1;
    let z = ballastPoint.2;

    let pointTL = (x - widthH / 2.0 + widthV / 2.0, y + height / 2.0, z - depthH / 2.0 + depthV / 2.0);
    let pointTR = (x + widthH / 2.0 + widthV / 2.0, y + height / 2.0, z + depthH / 2.0 + depthV / 2.0);
    let pointBL = (x - widthH / 2.0 - widthV / 2.0, y - height / 2.0, z + depthH / 2.0 - depthV / 2.0);
    let pointBR = (x + widthH / 2.0 - widthV / 2.0, y - height / 2.0, z - depthH / 2.0 - depthV / 2.0);

    let threeDRect = (pointTL, pointTR, pointBL, pointBR);

    (threeDRect)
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

pub fn scanlineRender (pointTL: (f32, f32, f32), pointTR: (f32, f32, f32), pointBL: (f32, f32, f32), pointBR: (f32, f32, f32), renderer: &mut WindowCanvas, image: &Texture, window: &Window) {
    let imageHeight = image.height() as f32;
    let imageWidth = image.width() as f32;

    let planeWidthH = (pointTR.0 - pointTL.0) / imageWidth;
    let planeHeightH = (pointTR.1 - pointTL.1) / imageWidth;
    let planeDepthH = (pointTR.2 - pointTL.2) / imageWidth;

    let planeWidthV = (pointBL.0 - pointTL.0) / imageHeight;
    let planeHeightV = (pointBL.1 - pointTL.1) / imageHeight;
    let planeDepthV = (pointBL.2 - pointTL.2) / imageHeight;

    let mut x = pointTL.0;
    let mut y = pointTL.1;
    let mut z = pointTL.2;

    let mut pointsInImage: Vec<Vec<FPoint>> = Vec::new();

    let time = Instant::now();
    for _i in 0..imageWidth as i32 + 1 {
        let mut pointsInColumn = Vec::new();

        for row in 0..imageHeight as i32 + 1  {
            pointsInColumn.push(projectPoint(x + planeWidthV * row as f32, y + planeHeightV * row as f32, z + planeDepthV * row as f32, window));
        }

        pointsInImage.push(pointsInColumn);

        x += planeWidthH;
        y += planeHeightH;
        z += planeDepthH;
    }
    println!("Scanline render time: {:?}", time.elapsed());
    for column in 0..imageWidth as usize {
        for row in 0..imageHeight as usize {
            let pointTL = pointsInImage[column][row];
            let pointBR = pointsInImage[column + 1][row + 1];
            let width = pointBR.x - pointTL.x;
            let height = pointBR.y - pointTL.y;

            let renderRect = FRect::new(pointTL.x, pointTL.y, width, height);
            let sourceRect = FRect::new(column as f32, row as f32, 1.0, 1.0);

            renderer.copy(image, sourceRect, renderRect).unwrap();
        }
    }
    //logic goes here
    //tmp
}