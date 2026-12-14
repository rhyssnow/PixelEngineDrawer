use std::time::Instant;
use sdl3::pixels::{ FColor};
use sdl3::render::{Texture, Vertex, VertexIndices};
use sdl3::render::{FPoint, WindowCanvas};
use sdl3::video::Window;

const FOCAL: f32 = 320.0;
pub fn interpolateGeometry (mut verticalAngle: f32, horizontalAngle: f32, imageDimensions: (f32, f32), mut ballastPoint: (f32, f32, f32), cameraPos: (f32, f32, f32)) -> ((f32, f32, f32), (f32, f32, f32), (f32, f32, f32), (f32, f32, f32)) {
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

    let pointTL = (x - widthH / 2.0 + widthV / 2.0 + cameraPos.0, y + height / 2.0 + cameraPos.1, z + depthH / 2.0 + depthV / 2.0 + cameraPos.2);
    let pointTR = (x + widthH / 2.0 + widthV / 2.0 + cameraPos.0, y + height / 2.0 + cameraPos.1, z - depthH / 2.0 + depthV / 2.0 + cameraPos.2);
    let pointBL = (x - widthH / 2.0 - widthV / 2.0 + cameraPos.0, y - height / 2.0 + cameraPos.1, z + depthH / 2.0 - depthV / 2.0 + cameraPos.2);
    let pointBR = (x + widthH / 2.0 - widthV / 2.0 + cameraPos.0, y - height / 2.0 + cameraPos.1, z - depthH / 2.0 - depthV / 2.0 + cameraPos.2);

    let threeDRect = (pointTL, pointTR, pointBL, pointBR);

    threeDRect
}

fn projectPoint (x: f32, y: f32, mut z: f32, window: (f32, f32)) -> FPoint {
    if z < 1.0 {
        z = 1.0;
    }
    let invZ = 1.0 / z;
    let sx = window.0 + FOCAL * x * invZ;
    let sy = window.1 - FOCAL * y * invZ;

    FPoint { x: sx, y: sy }
}

pub fn scanlineRender (pointTL: (f32, f32, f32), pointTR: (f32, f32, f32), pointBL: (f32, f32, f32), pointBR: (f32, f32, f32), renderer: &mut WindowCanvas, image: &Texture, window: &Window) {
    const SUBDIVISIONS: usize = 16;

    let time = Instant::now();

    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let baseX = pointTL.0;
    let baseY = pointTL.1;
    let baseZ = pointTL.2;

    let planeWidthH = pointTR.0 - pointTL.0;
    let planeHeightH = pointTR.1 - pointTL.1;
    let planeDepthH = pointTR.2 - pointTL.2;

    let planeWidthV = pointBL.0 - pointTL.0;
    let planeHeightV = pointBL.1 - pointTL.1;
    let planeDepthV = pointBL.2 - pointTL.2;

    let mut windowDimensions = window.size_in_pixels();
    windowDimensions.0 /= 2;
    windowDimensions.1 /= 2;
    let windowDimensions = (windowDimensions.0 as f32, windowDimensions.1 as f32);

    let color = FColor::RGBA(1.0, 1.0, 1.0, 1.0);

    for row in 0..SUBDIVISIONS + 1 {
        let texX = row as f32 / (SUBDIVISIONS+1) as f32;
        let rowBase = row*(SUBDIVISIONS + 1);

        let growthWRow = planeWidthV * texX;
        let growthHRow = planeHeightV * texX;
        let growthDRow = planeDepthV * texX;

        for column in 0..SUBDIVISIONS +1 {
            let texY = column as f32 / (SUBDIVISIONS+1) as f32;

            let point = projectPoint(baseX + planeWidthH * texY + growthWRow, baseY + planeHeightH * texY + growthHRow, baseZ + planeDepthH * texY + growthDRow, windowDimensions);

            vertices.push(Vertex{position: point, color, tex_coord: FPoint{x: texX, y: texY}});

            let base = rowBase + column;

            if column != SUBDIVISIONS && row != SUBDIVISIONS {
                indices.push(base as u32);
                indices.push(base as u32 + SUBDIVISIONS as u32 + 1);
                indices.push(base as u32 + SUBDIVISIONS as u32 + 2);

                indices.push(base as u32);
                indices.push(base as u32 + SUBDIVISIONS as u32 + 2);
                indices.push(base as u32 + 1);
            }
        }
    }

    println!("render time: {:?}", time.elapsed());

    renderer.render_geometry(&vertices, Some(image), &indices).unwrap();
}