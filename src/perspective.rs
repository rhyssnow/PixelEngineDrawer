use std::path::PathBuf;
use sdl3::EventPump;
use sdl3::keyboard::{ Scancode};
use sdl3::pixels::{Color, FColor};
use sdl3::rect::Point;
use sdl3::render::{Texture, Vertex};
use sdl3::render::{FPoint, WindowCanvas};
use sdl3::video::Window;
use serde::Serialize;

#[derive(Clone, Copy, Serialize, Debug)]
pub struct fpoint3d {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32
}

pub struct camera {
    pub position: fpoint3d,
    pub verticalAngle: f32,
    pub horizontalAngle: f32
}

#[derive(Clone)]
pub struct renderObject {
    pub(crate) ballastPoint: fpoint3d,
    pub ballastPointCW: fpoint3d,
    pub(crate) horizontalAngle: f32,
    pub(crate) verticalAngle: f32,
    pub(crate) imageDimensions: (f32, f32),
    pub(crate) texPos: usize,
    cornersGW: [fpoint3d; 4],
    corners: [fpoint3d; 4],
    pub(crate) path: PathBuf,
}
const FOCAL: f32 = 320.0;

impl renderObject {
    pub fn new(ballastPoint: fpoint3d, imageDimensions: (f32, f32), texPos: usize, horizontalAngle: f32, verticalAngle: f32, path: PathBuf) -> renderObject {renderObject{ballastPoint, ballastPointCW: ballastPoint, imageDimensions, texPos, horizontalAngle, verticalAngle, corners: [fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}], cornersGW: [fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}, fpoint3d{x: 0.0, y: 0.0, z: 0.0}], path}}

    pub fn input(&mut self, events: &mut EventPump, movement: f32, cameraAngle: f32) {
        let keyboardState = events.keyboard_state();

        let cameraCos = cameraAngle.to_radians().cos();
        let cameraSin = cameraAngle.to_radians().sin();

        if keyboardState.is_scancode_pressed(Scancode::W) {
            self.ballastPoint.z += movement * cameraCos;
            self.ballastPoint.x -= movement * cameraSin;
        }
        if keyboardState.is_scancode_pressed(Scancode::S) {
            self.ballastPoint.z -= movement * cameraCos;
            self.ballastPoint.x += movement * cameraSin;
        }
        if keyboardState.is_scancode_pressed(Scancode::A) {
            self.ballastPoint.x -= movement * cameraCos;
            self.ballastPoint.z -= movement * cameraSin;
        }
        if keyboardState.is_scancode_pressed(Scancode::D) {
            self.ballastPoint.x += movement * cameraCos;
            self.ballastPoint.z += movement * cameraSin;
        }
        if keyboardState.is_scancode_pressed(Scancode::LShift) {
            self.ballastPoint.y -= movement;
            //self.ballastPoint.z += movement * cameraAngle.to_radians().sin();
        }
        if keyboardState.is_scancode_pressed(Scancode::Space) {
            self.ballastPoint.y += movement;
            //self.ballastPoint.z -= movement * cameraAngle.to_radians().sin();
        }

        if keyboardState.is_scancode_pressed(Scancode::Up) {
            self.verticalAngle -= movement / 2.0;
        }
        if keyboardState.is_scancode_pressed(Scancode::Down) {
            self.verticalAngle += movement / 2.0;
        }
        if keyboardState.is_scancode_pressed(Scancode::Left) {
            self.horizontalAngle += movement / 2.0;
        }
        if keyboardState.is_scancode_pressed(Scancode::Right) {
            self.horizontalAngle -= movement / 2.0;
        }
    }
    pub fn activeRender (&self, renderer: &mut WindowCanvas, window: &Window) {
        let color = Color::RGB(2, 111, 244);
        let radius = 5.0;
        let dimensions = (window.size_in_pixels().0 as f32 / 2.0, window.size_in_pixels().1 as f32 / 2.0);

        let pointTL = projectPoint(self.corners[0].x, self.corners[0].y, self.corners[0].z, dimensions);
        let pointTR = projectPoint(self.corners[1].x, self.corners[1].y, self.corners[1].z, dimensions);
        let pointBL = projectPoint(self.corners[2].x, self.corners[2].y, self.corners[2].z, dimensions);
        let pointBR = projectPoint(self.corners[3].x, self.corners[3].y, self.corners[3].z, dimensions);

        renderer.set_draw_color(color);

        renderer.draw_line(pointTL, pointTR).unwrap();
        renderer.draw_line(pointTR, pointBR).unwrap();
        renderer.draw_line(pointBL, pointBR).unwrap();
        renderer.draw_line(pointBL, pointTL).unwrap();

        renderCircle(renderer, pointTL.x, pointTL.y, radius, color);
        renderCircle(renderer, pointTR.x, pointTR.y, radius, color);
        renderCircle(renderer, pointBL.x, pointBL.y, radius, color);
        renderCircle(renderer, pointBR.x, pointBR.y, radius, color);
    }
    pub fn render(&mut self, camera: &mut camera, renderer: &mut WindowCanvas, image: &Texture, window: &Window) {
        self.interpolateGeometry(camera);
        self.subdivisionRender(window, camera, renderer, image);
    }
    fn interpolateGeometry (&mut self, camera: &camera) {
        let cameraPos = camera.position;

        let y = self.ballastPoint.y;
        let z = self.ballastPoint.z;
        let x = self.ballastPoint.x;

        let imageWidth = self.imageDimensions.0;
        let imageHeight = self.imageDimensions.1;

        let height = imageHeight * self.verticalAngle.to_radians().sin();
        let heightOverhang = imageHeight * self.verticalAngle.to_radians().cos();
        let depth = heightOverhang * self.horizontalAngle.to_radians().cos();
        let widthOffset = heightOverhang * self.horizontalAngle.to_radians().sin();
        let width = imageWidth * self.horizontalAngle.to_radians().cos();
        let depthOffset = imageWidth * self.horizontalAngle.to_radians().sin();



        let pointTL = fpoint3d{x: x - width / 2.0 + widthOffset / 2.0, y: y + height / 2.0, z: z + depthOffset / 2.0 + depth / 2.0};
        let pointTR = fpoint3d{x: x + width / 2.0 + widthOffset / 2.0, y: y + height / 2.0, z: z - depthOffset / 2.0 + depth / 2.0};
        let pointBL = fpoint3d{x: x - width / 2.0 - widthOffset / 2.0, y: y - height / 2.0, z: z + depthOffset / 2.0 - depth / 2.0};
        let pointBR = fpoint3d{x: x + width / 2.0 - widthOffset / 2.0, y: y - height / 2.0, z: z - depthOffset / 2.0 - depth / 2.0};

        let mut threeDRect = [pointTL, pointTR, pointBL, pointBR];

        self.cornersGW = threeDRect;

        self.ballastPointCW = self.ballastPoint;

        self.ballastPointCW.y += cameraPos.y;
        self.ballastPointCW.x += cameraPos.x;
        self.ballastPointCW.z += cameraPos.z;

        let oz = self.ballastPointCW.z;
        let ox = self.ballastPointCW.x;

        let hypotenuse = (ox * ox + oz * oz).sqrt();
        let angle = ox.atan2(oz) + camera.horizontalAngle.to_radians();

        let xAngle = angle;

        self.ballastPointCW.x = hypotenuse * angle.sin();
        self.ballastPointCW.z = hypotenuse * angle.cos();

        let oz = self.ballastPointCW.z;
        let oy = self.ballastPointCW.y;

        let hypotenuse = (oy * oy + oz * oz).sqrt();
        let angle = oy.atan2(oz) + camera.verticalAngle.to_radians();

        self.ballastPointCW.y = hypotenuse * angle.sin();

        let zDif = self.ballastPoint.z - hypotenuse * angle.cos();
        self.ballastPointCW.z += zDif * xAngle.cos();
        self.ballastPointCW.x += zDif * xAngle.sin();

        for point in threeDRect.iter_mut() {
            let oz = point.z + cameraPos.z;
            let ox = point.x + cameraPos.x;
            let oy = point.y + cameraPos.y;

            let flatDiscAngle = ox.atan2(oz) + camera.horizontalAngle.to_radians();
            let skinnyDiscAngle = oy.atan2(oz) + camera.verticalAngle.to_radians();

            let hypotenuse = (oy * oy + oz * oz + ox * ox).sqrt();

            let flatX = hypotenuse*flatDiscAngle.sin();
            let flatZ = hypotenuse*flatDiscAngle.cos();
            let zDif = self.ballastPointCW.z - flatZ;
            let xDif = self.ballastPointCW.x - flatX;

            let skinnyY = hypotenuse*skinnyDiscAngle.sin();
            let skinnyZ = hypotenuse*skinnyDiscAngle.cos();

            point.y = skinnyY;
            point.x = skinnyZ * xAngle.sin() + xDif;
            point.z = skinnyZ * xAngle.cos() + zDif;
        }


        self.corners = threeDRect;

        println!("{:?}", self.corners);
    }
    fn subdivisionRender (&self, window: &Window, camera: &mut camera, renderer: &mut WindowCanvas, image: &Texture)  {
        let pointTL = self.corners[0].clone();
        let pointTR = self.corners[1].clone();
        let pointBL = self.corners[2].clone();

        let mut windowDimensions = window.size_in_pixels();
        windowDimensions.0 /= 2;
        windowDimensions.1 /= 2;
        let windowDimensions = (windowDimensions.0 as f32, windowDimensions.1 as f32);

        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        let baseX = pointTL.x;
        let baseY = pointTL.y;
        let baseZ = pointTL.z;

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

        let color = FColor::RGBA(1.0, 1.0, 1.0, 1.0);
        let clipColor = FColor::RGBA(0.0, 0.0, 0.0, 0.0);

        let subdivisionMult = 1.0 / subdivisions as f32;

        let planeWidthGrowthH =( pointTR.x - pointTL.x) / subdivisions as f32;
        let planeHeightGrowthH = (pointTR.y - pointTL.y) / subdivisions as f32;
        let planeDepthGrowthH = (pointTR.z - pointTL.z) / subdivisions as f32;

        let planeWidthGrowthV = (pointBL.x - pointTL.x) / subdivisions as f32;
        let planeHeightGrowthV = (pointBL.y - pointTL.y) / subdivisions as f32;
        let planeDepthGrowthV = (pointBL.z - pointTL.z) / subdivisions as f32;

        let mut growthWRow = 0.0;
        let mut growthHRow = 0.0;
        let mut growthDRow = 0.0;

        let mut prevClippedV = false;

        for row in 0..subdivisions + 1 {
            let texY = row as f32 * subdivisionMult;
            let rowBase = row*(subdivisions + 1);

            let mut growthWCol = 0.0;
            let mut growthHCol = 0.0;
            let mut growthDCol = 0.0;

            for column in 0..subdivisions +1 {
                let texX = column as f32 * subdivisionMult;

                let point3d = fpoint3d{x: baseX + growthWCol + growthWRow, y: baseY + growthHCol + growthHRow, z: baseZ + growthDCol + growthDRow};

                growthWCol += planeWidthGrowthH;
                growthHCol += planeHeightGrowthH;
                growthDCol += planeDepthGrowthH;

                if point3d.z < 1.0 {
                    let z = 1.0;
                    let zDif = z - point3d.z;
                    let zPer = zDif / totalDepth;

                    let mut y = point3d.y;
                    let mut x = point3d.x;
                    if self.verticalAngle.to_radians().sin() < (camera.verticalAngle+ 90.0).to_radians().sin() {
                        y += (pointBL.y - pointTL.y) * zPer;
                        x -= (pointBL.x - pointTL.x) * zPer;
                    }
                    else {
                        y -= (pointBL.y - pointTL.y) * zPer;
                        x += (pointBL.x - pointTL.x) * zPer;
                    }

                    let point = projectPoint(x, y, z, windowDimensions);
                    vertices.push(Vertex { position: point, color: clipColor, tex_coord: FPoint { x: texX, y: texY } });
                    let prevClippedH = if vertices[row * column + row + column].color == clipColor {
                        true
                    } else {
                        false
                    };

                    if prevClippedV && prevClippedH {
                        continue;
                    }

                    prevClippedV = true;
                }
                else {
                    let point = projectPoint(point3d.x, point3d.y, point3d.z, windowDimensions);
                    vertices.push(Vertex { position: point, color, tex_coord: FPoint { x: texX, y: texY } })
                };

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

            growthHRow += planeHeightGrowthV;
            growthDRow += planeDepthGrowthV;
            growthWRow += planeWidthGrowthV;
        }

        renderer.render_geometry(&vertices, Some(image), &indices).unwrap();
    }
    pub fn pressed (&self, mouseX: f32, mouseY: f32, window: &Window) -> bool {
        let mousePoint = Point::new(mouseX as i32, mouseY as i32);

        let dimensions = (window.size_in_pixels().0 as f32 / 2.0, window.size_in_pixels().1 as f32 / 2.0);

        let FPointTL = projectPoint(self.corners[0].x, self.corners[0].y, self.corners[0].z, dimensions);
        let FPointTR = projectPoint(self.corners[1].x, self.corners[1].y, self.corners[1].z, dimensions);
        let FPointBL = projectPoint(self.corners[2].x, self.corners[2].y, self.corners[2].z, dimensions);
        let FPointBR = projectPoint(self.corners[3].x, self.corners[3].y, self.corners[3].z, dimensions);

        let pointTL = (FPointTL.x as i32, FPointTL.y as i32).into();
        let pointTR = (FPointTR.x as i32, FPointTR.y as i32).into();
        let pointBL = (FPointBL.x as i32, FPointBL.y as i32).into();
        let pointBR = (FPointBR.x as i32, FPointBR.y as i32).into();

        if pointIsInTriangle(mousePoint, pointTL, pointTR, pointBL) {
            return true;
        }
        else if pointIsInTriangle(mousePoint, pointTR, pointBL, pointBR) {
            return true;
        }

        false
    }
}

fn pointIsInTriangle (point: Point, pointA: Point, pointB: Point, pointC: Point) -> bool {
    let triangleArea = areaTriangle(pointA, pointB, pointC);
    let pTArea1 = areaTriangle(point, pointA, pointB);
    let pTArea2 = areaTriangle(point, pointB, pointC);
    let pTArea3 = areaTriangle(point, pointA, pointC);

    triangleArea == pTArea1 + pTArea2 + pTArea3
}

fn areaTriangle (pointA: Point, pointB: Point, pointC: Point) -> i32 {
    (pointA.x * (pointB.y - pointC.y) + pointB.x * (pointC.y - pointA.y) + pointC.x * (pointA.y-pointB.y)).abs()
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

fn projectPoint (x: f32, y: f32, z: f32, window: (f32, f32)) -> FPoint{
    let invZ = 1.0 / (z*0.5);

    let sx = window.0 + FOCAL * x * invZ;
    let sy = window.1 - FOCAL * y * invZ;

    FPoint {x: sx, y: sy}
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