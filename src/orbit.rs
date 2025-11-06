use nalgebra_glm::{Vec3, normalize, cross};
use crate::framebuffer::Framebuffer;
use crate::color::Color;
use crate::camera::Camera;
use std::f32::consts::PI;

pub struct Orbit {
    pub center: Vec3,
    pub radius: f32,
    pub color: Color,
    pub segments: usize,
    pub thickness: usize, // Grosor de la línea
}

impl Orbit {
    pub fn new(center: Vec3, radius: f32, color: Color, thickness: usize) -> Self {
        Orbit {
            center,
            radius,
            color,
            segments: 150,
            thickness,
        }
    }

    // Proyecta un punto 3D a coordenadas de pantalla 2D
    fn project_to_screen(
        &self,
        point: &Vec3,
        camera: &Camera,
        width: usize,
        height: usize,
        fov: f32,
    ) -> Option<(usize, usize)> {
        // Vector desde la cámara al punto
        let to_point = point - camera.eye;
        
        // Vectores de la cámara
        let forward = normalize(&(camera.center - camera.eye));
        let right = normalize(&cross(&forward, &camera.up));
        let up = cross(&right, &forward);

        // Proyectar el punto en el plano de la cámara
        let distance = to_point.dot(&forward);
        
        // Si está detrás de la cámara, no renderizar
        if distance < 0.01 {
            return None;
        }

        // Calcular coordenadas en el plano de la cámara
        let x_cam = to_point.dot(&right);
        let y_cam = to_point.dot(&up);

        // Perspectiva
        let aspect = width as f32 / height as f32;
        let tan_half_fov = (fov * 0.5).tan();
        
        let x_ndc = x_cam / (distance * tan_half_fov * aspect);
        let y_ndc = y_cam / (distance * tan_half_fov);

        // Verificar si está dentro del campo de visión extendido
        if x_ndc.abs() > 1.5 || y_ndc.abs() > 1.5 {
            return None;
        }

        // Convertir de [-1, 1] a coordenadas de pantalla
        let screen_x = ((x_ndc + 1.0) * 0.5 * width as f32) as i32;
        let screen_y = ((1.0 - y_ndc) * 0.5 * height as f32) as i32;

        // Verificar que está dentro de la pantalla
        if screen_x >= 0 && screen_x < width as i32 && screen_y >= 0 && screen_y < height as i32 {
            Some((screen_x as usize, screen_y as usize))
        } else {
            None
        }
    }

    // Dibuja la órbita en el framebuffer
    pub fn draw(
        &self,
        fb: &mut Framebuffer,
        camera: &Camera,
        width: usize,
        height: usize,
        fov: f32,
    ) {
        let mut prev_point: Option<(usize, usize)> = None;
        let mut points_drawn = 0;

        // Generar puntos de la órbita en el plano 
        for i in 0..=self.segments {
            let angle = (i as f32 / self.segments as f32) * 2.0 * PI;
            
            let x = self.center.x + self.radius * angle.cos();
            let z = self.center.z + self.radius * angle.sin();
            let point_3d = Vec3::new(x, self.center.y, z);

            // Proyectar a pantalla
            if let Some(screen_pos) = self.project_to_screen(&point_3d, camera, width, height, fov) {
                // Dibujar línea desde el punto anterior
                if let Some(prev) = prev_point {
                    self.draw_line(fb, prev, screen_pos);
                    points_drawn += 1;
                }
                prev_point = Some(screen_pos);
            } else {
                prev_point = None;
            }
        }
    }

    fn draw_line(&self, fb: &mut Framebuffer, from: (usize, usize), to: (usize, usize)) {
        let (x0, y0) = (from.0 as i32, from.1 as i32);
        let (x1, y1) = (to.0 as i32, to.1 as i32);

        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = x0;
        let mut y = y0;

        fb.set_current_color(self.color.to_hex());
        let radius = self.thickness as i32;

        loop {
            for offset_x in -radius..=radius {
                for offset_y in -radius..=radius {
                    // Verificar si está dentro del círculo
                    if offset_x * offset_x + offset_y * offset_y <= radius * radius {
                        let px = x + offset_x;
                        let py = y + offset_y;
                        if px >= 0 && px < fb.width as i32 && py >= 0 && py < fb.height as i32 {
                            fb.point(px as usize, py as usize);
                        }
                    }
                }
            }

            if x == x1 && y == y1 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }
}