use nalgebra_glm::{Vec3, dot};
use crate::ray_intersect::{RayIntersect, Intersect};
use crate::color::Color;
use crate::shader::{fractal_noise, smoothstep};

pub struct Ring {
    pub center: Vec3,
    pub normal: Vec3,
    pub inner_radius: f32,
    pub outer_radius: f32,
    pub ring_type: RingType,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RingType {
    Saturn,
}

impl Ring {
    //Calcula el color del anillo en un punto dado
    pub fn shade(&self, hit_point: &Vec3, distance_from_center: f32) -> (Color, f32) {
        // Normalizar la distancia al rango dentro del anillo
        let t = (distance_from_center - self.inner_radius) / (self.outer_radius - self.inner_radius);
        
        match self.ring_type {
            RingType::Saturn => self.saturn_shader(t),
        }
    }
    
    //Shader tipo Saturno: múltiples bandas claras con gaps
    fn saturn_shader(&self, t: f32) -> (Color, f32) {
        // CAPA 1
        let bands = (t * 25.0).sin() * 0.5 + 0.5;
        
        // CAPA 2
        let cassini_gap = if t > 0.45 && t < 0.5 {
            0.0
        } else {
            1.0
        };
        
        let encke_gap = if t > 0.75 && t < 0.78 {
            0.3
        } else {
            1.0
        };
        
        // CAPA 3
        let color_variation = smoothstep(0.0, 1.0, t);
        let base_color = Color::new(230, 220, 190);
        let outer_color = Color::new(200, 180, 140);
        
        let r = (base_color.to_hex() >> 16) as f32 * (1.0 - color_variation) 
              + (outer_color.to_hex() >> 16) as f32 * color_variation;
        let g = ((base_color.to_hex() >> 8) & 0xFF) as f32 * (1.0 - color_variation)
              + ((outer_color.to_hex() >> 8) & 0xFF) as f32 * color_variation;
        let b = (base_color.to_hex() & 0xFF) as f32 * (1.0 - color_variation)
              + (outer_color.to_hex() & 0xFF) as f32 * color_variation;
        
        let color = Color::new(r as u8, g as u8, b as u8);
        
        // CAPA 4
        let noise = fractal_noise(t * 50.0, 0.0, 3);
        let brightness = 0.8 + noise * 0.4;
        
        // Alpha
        let alpha_bands = bands * cassini_gap * encke_gap;
        let alpha_fade = smoothstep(0.0, 0.1, t) * smoothstep(1.0, 0.9, t);
        let alpha = alpha_bands * alpha_fade * 0.7;
        
        (color * brightness, alpha)
    }
    

}

impl RayIntersect for Ring {
    fn ray_intersect(&self, ray_origin: &Vec3, ray_direction: &Vec3) -> Intersect {
        // Calcular intersección con el plano del anillo
        let denom = dot(&self.normal, ray_direction);
        
        // Si el rayo es paralelo al plano, no hay intersección
        if denom.abs() < 1e-6 {
            return Intersect::empty();
        }
        
        // Distancia al plano
        let t = dot(&(self.center - ray_origin), &self.normal) / denom;
        
        // Si está detrás del rayo, no hay intersección
        if t < 1e-3 {
            return Intersect::empty();
        }
        
        // Punto de intersección con el plano
        let hit_point = ray_origin + ray_direction * t;
        
        // Distancia del punto al centro del anillo
        let to_hit = hit_point - self.center;
        let distance_from_center = to_hit.magnitude();
        
        // Verificar si está dentro del anillo
        if distance_from_center < self.inner_radius || distance_from_center > self.outer_radius {
            return Intersect::empty();
        }
        
        // Normal del anillo
        let normal = if dot(&self.normal, ray_direction) < 0.0 {
            self.normal
        } else {
            -self.normal
        };
        
        Intersect::new(hit_point, normal, t)
    }
}

impl Ring {
    // Constructor para anillos
    pub fn saturn(center: Vec3, planet_radius: f32) -> Self {
        Ring {
            center,
            normal: Vec3::new(0.0, 1.0, 0.0),
            inner_radius: planet_radius * 1.2,
            outer_radius: planet_radius * 2.3,
            ring_type: RingType::Saturn,
        }
    }
}