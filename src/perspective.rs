use std::time::Instant;
use sdl3::pixels::{ FColor};
use sdl3::render::{ Vertex, VertexIndices};
use sdl3::render::{FPoint, WindowCanvas};
use sdl3::surface::Surface;
use sdl3::video::Window;

const focal: f32 = 320.0;
const cameraDistance: f32 =200.0;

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

    let pointTL = (x - widthH / 2.0 + widthV / 2.0, y + height / 2.0, z + depthH / 2.0 + depthV / 2.0);
    let pointTR = (x + widthH / 2.0 + widthV / 2.0, y + height / 2.0, z - depthH / 2.0 + depthV / 2.0);
    let pointBL = (x - widthH / 2.0 - widthV / 2.0, y - height / 2.0, z + depthH / 2.0 - depthV / 2.0);
    let pointBR = (x + widthH / 2.0 - widthV / 2.0, y - height / 2.0, z - depthH / 2.0 - depthV / 2.0);

    let threeDRect = (pointTL, pointTR, pointBL, pointBR);

    (threeDRect)
}

fn projectPoint (x: f32, y: f32, mut z: f32, window: (f32, f32)) -> FPoint {
    if z < 1.0 {
        z = 1.0;
    }
    let invZ = 1.0 / z;
    let sx = window.0 + focal * x * invZ;
    let sy = window.1 - focal * y * invZ;

    FPoint { x: sx, y: sy }
}

pub fn scanlineRender (pointTL: (f32, f32, f32), pointTR: (f32, f32, f32), pointBL: (f32, f32, f32), pointBR: (f32, f32, f32), renderer: &mut WindowCanvas, image: &Surface, window: &Window) {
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
    let mut z = pointTL.2 + cameraDistance;

    let mut pointsInImage: Vec<FPoint> = Vec::with_capacity((imageWidth as usize + 1) * (imageHeight as usize));

    let mut time = Instant::now();

    let mut window = window.size_in_pixels();
    window.0 /= 2;
    window.1 /= 2;

    let window = (window.0 as f32, window.1 as f32);

    for _i in 0..imageWidth as i32 + 1 {

        let mut usedX = x;
        let mut usedY = y;
        let mut usedZ = z;

        for _i in 0..imageHeight as i32 + 1  {
            pointsInImage.push(projectPoint(usedX, usedY, usedZ, window));
            usedX += planeWidthV;
            usedY += planeHeightV;
            usedZ += planeDepthV;
        }

        x += planeWidthH;
        y += planeHeightH;
        z += planeDepthH;
    }

    println!("calc time: {:?}", time.elapsed());
    time = Instant::now();
    for column in 0..imageWidth as usize {
        for row in 0..imageHeight as usize {
            let pointTL = pointsInImage[column* (imageHeight as usize + 1)+row];
            let pointTR = pointsInImage[column* (imageHeight as usize + 1)+(row + 1)];
            let pointBL = pointsInImage[(column + 1)* (imageHeight as usize + 1)+row];
            let pointBR = pointsInImage[(column + 1)* (imageHeight as usize + 1)+row + 1];

            let indices = VertexIndices::from(&[
                0,1,3,
                0,2,3
            ][..]);

            let pixelColor = getPixelColor(image, column, row).expect("Pixel format not recognized");

            let mut vertices = Vec::<Vertex>::new();
            vertices.push(Vertex{ position: pointTL, color: pixelColor, tex_coord: pointTL });
            vertices.push(Vertex{ position: pointTR, color: pixelColor, tex_coord: pointTR });
            vertices.push(Vertex{ position: pointBL, color: pixelColor, tex_coord: pointBL });
            vertices.push(Vertex{ position: pointBR, color: pixelColor, tex_coord: pointBR });

            renderer.render_geometry(&vertices, None, indices).unwrap()
        }
    }
    println!("render time: {:?}", time.elapsed())
    //logic goes here
    //tmp
}

fn getPixelColor (surface: &Surface, column: usize, row: usize) -> Option<FColor> {
    let pixels = unsafe { surface.without_lock().unwrap()};
    let bytesPerPixel = surface.pixel_format().bytes_per_pixel();

    let indexOffset = row * surface.pitch() as usize + column * bytesPerPixel;

    let color;
    match bytesPerPixel {
        4 => {
            color = FColor::RGBA(pixels[indexOffset] as f32 / 255.0, pixels[indexOffset+1] as f32 / 255.0, pixels[indexOffset+2] as f32 / 255.0, pixels[indexOffset+3] as f32 / 255.0);
        }
        3 => {
            color = FColor::RGB(pixels[indexOffset] as f32 / 255.0, pixels[indexOffset+1] as f32 / 255.0, pixels[indexOffset+2] as f32 / 255.0);
        }
        _ => {
            return None;
        }
    }
    Some(color)
}