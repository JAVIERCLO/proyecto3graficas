use nalgebra_glm::{Vec3, dot};
use crate::ray_intersect::{RayIntersect, Intersect};
use crate::shader::{ShaderInfo, ShaderType, Shader, SunShader, RockyPlanetShader, GasGiantShader, MoonShader,LavaPlanetShader, IcePlanetShader, DesertPlanetShader,uv_from_point};
use crate::color::Color;

#[derive(Clone, Copy)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub shader_type: ShaderType,
}

impl Sphere {
    pub fn shade(&self, point: &Vec3, normal: &Vec3, _distance: f32, time: f32) -> Color {
        // Calcular coordenadas UV
        let uv = uv_from_point(point, &self.center);
        
        // Crear info para el shader
        let info = ShaderInfo {
            normal: *normal,
            uv,
            time,
        };
        
        // Aplicar el shader correspondiente
        match self.shader_type {
            ShaderType::Sun => {
                let shader = SunShader::new();
                shader.shade(&info)
            },
            ShaderType::RockyPlanet => {
                let shader = RockyPlanetShader::earth_like();
                shader.shade(&info)
            },
            ShaderType::GasGiant => {
                let shader = GasGiantShader::jupiter_like();
                shader.shade(&info)
            },
            ShaderType::Moon => {
                let shader = MoonShader::new();
                shader.shade(&info)
            },
            ShaderType::LavaPlanet => {
                let shader = LavaPlanetShader::new();
                shader.shade(&info)
            },
            ShaderType::IcePlanet => {
                let shader = IcePlanetShader::new();
                shader.shade(&info)
            },
            ShaderType::DesertPlanet => {
                let shader = DesertPlanetShader::new();
                shader.shade(&info)
            },
        }
    }
}

impl RayIntersect for Sphere {
    fn ray_intersect(&self, ray_origin: &Vec3, ray_direction: &Vec3) -> Intersect {
        // Vector desde el origen del rayo al centro de la esfera
        let oc = ray_origin - self.center;

        // Coeficientes para la ecuación cuadrática
        let a = dot(ray_direction, ray_direction);
        let b = 2.0 * dot(&oc, ray_direction);
        let c = dot(&oc, &oc) - self.radius * self.radius;

        // Discriminante de la ecuación cuadrática
        let discriminant = b * b - 4.0 * a * c;

        if discriminant > 0.0 {
            // Calcular el punto de intersección más cercano
            let t = (-b - discriminant.sqrt()) / (2.0 * a);
            if t > 0.0 {
                // Punto de intersección, normal, y distancia
                let point = ray_origin + ray_direction * t;
                let normal = (point - self.center).normalize();
                let distance = t;

                return Intersect::new(point, normal, distance);
            }
        }

        // Si no hay intersección, retornar intersección vacía
        Intersect::empty()
    }
}