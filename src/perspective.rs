use std::time::Instant;
use sdl3::pixels::{ FColor};
use sdl3::render::{Texture, Vertex};
use sdl3::render::{FPoint, WindowCanvas};
use sdl3::video::Window;

#[derive(Clone)]
pub struct fpoint3d {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32
}

pub struct camera {
    pub position: fpoint3d,
    pub angle: f32
}

pub struct renderObject {
    ballastPoint: fpoint3d,
    horizontalAngle: f32,
    verticalAngle: f32,
    imageDimensions: (f32, f32),
    texPos: usize,
    corners: [fpoint3d; 4],
}
const FOCAL: f32 = 320.0;

impl renderObject {
    pub fn new(ballastPoint: fpoint3d, imageDimensions: (f32, f32), texPos: usize, horizontalAngle: f32, verticalAngle: f32) -> renderObject {renderObject{ballastPoint, imageDimensions, texPos, horizontalAngle, verticalAngle, corners: [fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}]}}

    pub fn render(&mut self, camera: &camera, renderer: &mut WindowCanvas, image: &Texture, window: &Window) {
        self.interpolateGeometry(camera);
        self.subdivisionRender(renderer, image, window);
    }
    fn interpolateGeometry (&mut self, camera: &camera) {
        let cameraAngle: f32 = camera.angle;
        let cameraPos = camera.position.clone();

        let y = self.ballastPoint.y + self.ballastPoint.z * cameraAngle.to_radians().sin() *2.0;
        let z = self.ballastPoint.z * cameraAngle.to_radians().cos();
        let x = self.ballastPoint.x;
        
        let depthHeight = self.imageDimensions.0 * self.horizontalAngle.to_radians().sin();
        let widthH = self.imageDimensions.0 * self.horizontalAngle.to_radians().cos();
        let heightH = depthHeight * (self.verticalAngle + cameraAngle).to_radians().sin();
        let mut depthH = depthHeight * (self.verticalAngle + cameraAngle).to_radians().cos();
        let height = self.imageDimensions.1 * (self.verticalAngle + cameraAngle).to_radians().sin();
        let heightDepth = self.imageDimensions.1 * (self.verticalAngle + cameraAngle).to_radians().cos();
        let mut depthV = heightDepth * self.horizontalAngle.to_radians().cos();
        let widthV = self.imageDimensions.1 * self.horizontalAngle.to_radians().sin();

        let cHeight = (depthV + depthH) * cameraAngle.to_radians().sin();

        let dVP = depthV / (depthH + depthV);

        depthV -= cHeight * dVP;
        depthH -= cHeight * (1.0-dVP);

        let pointTL = fpoint3d{x: x - widthH / 2.0 + widthV / 2.0 + cameraPos.x, y: y + height / 2.0 + heightH / 2.0 + cameraPos.y, z: z + depthH / 2.0 + depthV / 2.0 + cameraPos.z};
        let pointTR = fpoint3d{x: x + widthH / 2.0 + widthV / 2.0 + cameraPos.x, y: y + height / 2.0 - heightH / 2.0 + cameraPos.y, z: z - depthH / 2.0 + depthV / 2.0 + cameraPos.z};
        let pointBL = fpoint3d{x: x - widthH / 2.0 - widthV / 2.0 + cameraPos.x, y: y - height / 2.0 + heightH / 2.0 + cameraPos.y, z: z + depthH / 2.0 - depthV / 2.0 + cameraPos.z};
        let pointBR = fpoint3d{x: x + widthH / 2.0 - widthV / 2.0 + cameraPos.x, y: y - height / 2.0 - heightH / 2.0 + cameraPos.y, z: z - depthH / 2.0 - depthV / 2.0 + cameraPos.z};

        let threeDRect = [pointTL, pointTR, pointBL, pointBR];

        self.corners = threeDRect;
    }
    fn subdivisionRender (&self,  renderer: &mut WindowCanvas, image: &Texture, window: &Window) {
        let pointTL = self.corners[0].clone();
        let pointTR = self.corners[1].clone();
        let pointBL = self.corners[2].clone();

        let time = Instant::now();

        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        let baseX = pointTL.x;
        let baseY = pointTL.y;
        let baseZ = pointTL.z;

        let planeWidthH = pointTR.x - pointTL.x;
        let planeHeightH = pointTR.y - pointTL.y;
        let planeDepthH = pointTR.z - pointTL.z;

        let planeWidthV = pointBL.x - pointTL.x;
        let planeHeightV = pointBL.y - pointTL.y;
        let planeDepthV = pointBL.z - pointTL.z;

        let mut shallowD = pointTL.z;
        let mut deepD = pointTL.z;

        for point in self.corners.iter().skip(1) {
            if point.z < shallowD {
                shallowD = point.z;
            }
            else if point.z > deepD {
                deepD = point.z;
            }
        }

        let totalDepth = deepD - shallowD;
        let subdivisions = findSubdivisionCount(totalDepth, 5.0, 96);
        println!("Subdivisions: {}", subdivisions);

        let mut windowDimensions = window.size_in_pixels();
        windowDimensions.0 /= 2;
        windowDimensions.1 /= 2;
        let windowDimensions = (windowDimensions.0 as f32, windowDimensions.1 as f32);

        let color = FColor::RGBA(1.0, 1.0, 1.0, 1.0);

        let subdivisionMult = 1.0 / subdivisions as f32;

        for row in 0..subdivisions + 1 {
            let texY = row as f32 * subdivisionMult;
            let rowBase = row*(subdivisions + 1);

            let growthWRow = planeWidthV * texY;
            let growthHRow = planeHeightV * texY;
            let growthDRow = planeDepthV * texY;

            for column in 0..subdivisions +1 {
                let texX = column as f32 * subdivisionMult;

                let point = projectPoint(baseX + planeWidthH * texX + growthWRow, baseY + planeHeightH * texX + growthHRow, baseZ + planeDepthH * texX + growthDRow, windowDimensions);

                vertices.push(Vertex{position: point, color, tex_coord: FPoint{x: texX, y: texY}});

                let base = rowBase + column;

                if column != subdivisions && row != subdivisions {
                    indices.push(base as u32);
                    indices.push(base as u32 + subdivisions as u32 + 1);
                    indices.push(base as u32 + subdivisions as u32 + 2);

                    indices.push(base as u32);
                    indices.push(base as u32 + subdivisions as u32 + 2);
                    indices.push(base as u32 + 1);
                }
            }
        }

        println!("render time: {:?}", time.elapsed());

        renderer.render_geometry(&vertices, Some(image), &indices).unwrap();
    }
}

fn findSubdivisionCount (planeDepth: f32, desiredDepth: f32, maxSubdivisions: usize) -> usize {
    for subdivision in 1..maxSubdivisions {
        let divisionDepth = planeDepth / subdivision as f32;
        if divisionDepth < desiredDepth {
            return subdivision;
        }
    }
    maxSubdivisions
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