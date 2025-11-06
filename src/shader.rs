use nalgebra_glm::Vec3;
use crate::color::Color;
#[derive(Debug, Clone, Copy)]

pub struct ShaderInfo {
    pub normal: Vec3,          // Normal en el punto
    pub uv: (f32, f32),        // Coordenadas UV
    pub time: f32,             // Tiempo para animaciones
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShaderType {
    Sun,            
    RockyPlanet,   
    GasGiant,       
    Moon,           
    IcePlanet,     
    LavaPlanet,     
    DesertPlanet,   
}


pub trait Shader {
    fn shade(&self, info: &ShaderInfo) -> Color;
}

pub fn uv_from_point(point: &Vec3, center: &Vec3) -> (f32, f32) {
    let dir = (point - center).normalize();
    
    // Latitud
    let v = (dir.y.asin() / std::f32::consts::PI + 0.5).clamp(0.0, 1.0);
    
    // Longitud
    let u = (dir.z.atan2(dir.x) / (2.0 * std::f32::consts::PI) + 0.5).clamp(0.0, 1.0);
    
    (u, v)
}


pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    a * (1.0 - t) + b * t
}

// Suavizado
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn simple_noise(x: f32, y: f32) -> f32 {
    let xi = (x * 12.9898 + y * 78.233).sin() * 43758.5453;
    xi.fract().abs()
}

pub fn fractal_noise(x: f32, y: f32, octaves: u32) -> f32 {
    let mut value = 0.0;
    let mut amplitude = 1.0;
    let mut frequency = 1.0;
    let mut max_value = 0.0;
    
    for _ in 0..octaves {
        value += simple_noise(x * frequency, y * frequency) * amplitude;
        max_value += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    
    value / max_value
}

// Patrón de células
pub fn cellular_pattern(u: f32, v: f32, scale: f32) -> f32 {
    let x = u * scale;
    let y = v * scale;
    
    let xi = x.floor();
    let yi = y.floor();
    
    let mut min_dist: f32 = 2.0;
    
    // Buscar el punto más cercano en las celdas vecinas
    for i in -1..=1 {
        for j in -1..=1 {
            let nx = xi + i as f32;
            let ny = yi + j as f32;
            
            // Generar punto aleatorio en esta celda
            let px = nx + simple_noise(nx, ny);
            let py = ny + simple_noise(ny, nx);
            
            // Distancia a este punto
            let dx = x - px;
            let dy = y - py;
            let dist = (dx * dx + dy * dy).sqrt();
            
            min_dist = min_dist.min(dist);
        }
    }
    
    min_dist
}

pub struct SunShader {
    pub base_color: Color,        // Color base del sol
    pub spot_color: Color,         // Color de manchas solares
    pub corona_color: Color,       // Color de la corona
}

impl Shader for SunShader {
    fn shade(&self, info: &ShaderInfo) -> Color {
        let (u, v) = info.uv;

        // Capa 1
        let center_intensity = 1.0 - (u - 0.5).abs() * 2.0;
        let base = mix_color(self.base_color, self.corona_color, center_intensity * 0.3);
        
        // Capa 2
        let spot_noise = fractal_noise(u * 5.0 + info.time * 0.1, v * 5.0, 4);
        let spot_threshold = 0.6;
        let spot_factor = if spot_noise > spot_threshold {
            smoothstep(spot_threshold, spot_threshold + 0.1, spot_noise)
        } else {
            0.0
        };
        let with_spots = mix_color(base, self.spot_color, spot_factor * 0.4);
        
        // Capa 3
        let plasma = fractal_noise(u * 8.0 + info.time * 0.2, v * 8.0 + info.time * 0.15, 3);
        let brightness = 1.0 + (plasma - 0.5) * 0.3;
        
        // Capa 4
        let fresnel = (1.0 - info.normal.dot(&Vec3::new(0.0, 0.0, -1.0)).abs()).powf(3.0);
        let glow = mix_color(with_spots, self.corona_color, fresnel * 0.5);
        
        // Aplicar brillo final
        glow * brightness
    }
}

pub struct RockyPlanetShader {
    pub ocean_color: Color,        
    pub land_color: Color,        
    pub mountain_color: Color,     
    pub ice_color: Color,          
}

impl Shader for RockyPlanetShader {
    fn shade(&self, info: &ShaderInfo) -> Color {
        let (u, v) = info.uv;

        // Capa 1
        let band_count = 6.0;
        let band_index = (v * band_count).floor() as usize % 6;
        

        let base = match band_index {
            0 | 5 => self.ice_color,           
            1 | 4 => self.ocean_color,         
            2 | 3 => self.land_color,          
            _ => self.land_color,
        };

        // Capa 2
        let noise = fractal_noise(u * 8.0, v * 8.0, 4);
        let variation = if band_index == 2 || band_index == 3 {

            mix_color(base, self.mountain_color, noise * 0.4)
        } else if band_index == 1 || band_index == 4 {

            mix_color(base, Color::new(10, 50, 100), noise * 0.3)
        } else {

            base * (0.9 + noise * 0.2)
        };

        // Capa 3
        let band_position = (v * band_count).fract();
        let edge_blend = smoothstep(0.1, 0.3, band_position) * smoothstep(0.9, 0.7, band_position);
        let blended = variation * (0.7 + edge_blend * 0.3);

        // Capa 4
        let cloud_noise = fractal_noise(u * 12.0 + info.time * 0.05, v * 12.0, 3);
        let cloud_threshold = 0.65;
        let cloud_factor = if cloud_noise > cloud_threshold {
            smoothstep(cloud_threshold, cloud_threshold + 0.15, cloud_noise) * 0.4
        } else {
            0.0
        };
        let cloud_color = Color::new(255, 255, 255);
        let with_clouds = mix_color(blended, cloud_color, cloud_factor);
        
        // Iluminación simple
        let light_dir = Vec3::new(1.0, -1.0, 1.0).normalize();
        let n_dot_l = info.normal.dot(&light_dir).max(0.0);
        let lighting = 0.5 + n_dot_l * 0.5;
        
        with_clouds * lighting
    }
}

pub struct MoonShader {
    pub base_color: Color,         
    pub crater_color: Color,        
    pub shadow_color: Color,        
}

pub struct GasGiantShader {
    pub band_colors: Vec<Color>,   // Colores de las bandas
    pub storm_color: Color,         // Color de tormentas
}

impl Shader for MoonShader {
    fn shade(&self, info: &ShaderInfo) -> Color {
        let (u, v) = info.uv;
        
        // Capa 1
        let dust_noise = fractal_noise(u * 8.0, v * 8.0, 3);
        let base_variation = 0.9 + dust_noise * 0.2;
        let base = self.base_color * base_variation;

        // Capa 2
        let crater_pattern = cellular_pattern(u, v, 5.0);
        let crater_threshold = 0.3;
        
        let large_crater_factor = if crater_pattern < crater_threshold {
            // Dentro de un cráter grande
            let depth = (crater_threshold - crater_pattern) / crater_threshold;
            smoothstep(0.0, 1.0, depth)
        } else {
            0.0
        };
        
        let with_large_craters = mix_color(base, self.crater_color, large_crater_factor * 0.4);

        // Capa 3
        let small_craters = fractal_noise(u * 20.0, v * 20.0, 4);
        let small_threshold = 0.7;
        
        let small_crater_factor = if small_craters > small_threshold {
            smoothstep(small_threshold, small_threshold + 0.1, small_craters) * 0.3
        } else {
            0.0
        };
        
        let with_all_craters = mix_color(with_large_craters, self.shadow_color, small_crater_factor);

        // Capa 4
        let light_dir = Vec3::new(1.0, -0.5, 0.5).normalize();
        let n_dot_l = info.normal.dot(&light_dir).max(0.0);
        // Iluminación para dar reileve
        let lighting = 0.3 + n_dot_l * 0.7;
        
        with_all_craters * lighting
    }
}

impl Shader for GasGiantShader {
    fn shade(&self, info: &ShaderInfo) -> Color {
        let (u, v) = info.uv;

        // Capa 1
        let band_count = self.band_colors.len() as f32;
        let band_index = (v * band_count).floor() as usize % self.band_colors.len();
        let next_index = (band_index + 1) % self.band_colors.len();
        
        let band_position = (v * band_count).fract();
        let base_band = mix_color(
            self.band_colors[band_index],
            self.band_colors[next_index],
            smoothstep(0.4, 0.6, band_position)
        );

        // Capa 2
        let turbulence = fractal_noise(u * 15.0 + info.time * 0.03, v * 8.0, 4);
        let turbulence_offset = (turbulence - 0.5) * 0.15;
        
        let v_turbulent = (v + turbulence_offset).clamp(0.0, 1.0);
        let turb_band_index = (v_turbulent * band_count).floor() as usize % self.band_colors.len();
        let with_turbulence = mix_color(
            base_band,
            self.band_colors[turb_band_index],
            0.3
        );
        
        // Capa 3
        let storm_center_u = 0.3 + (info.time * 0.01).sin() * 0.05;
        let storm_center_v = 0.35;
        
        let du = (u - storm_center_u) * 2.0;
        let dv = (v - storm_center_v) * 4.0;
        let storm_dist = (du * du + dv * dv).sqrt();
        
        let storm_radius = 0.15;
        let storm_factor = if storm_dist < storm_radius {
            let noise = simple_noise(u * 20.0, v * 20.0);
            smoothstep(storm_radius, 0.0, storm_dist) * (0.7 + noise * 0.3)
        } else {
            0.0
        };
        
        let with_storm = mix_color(with_turbulence, self.storm_color, storm_factor);
        
        // Capa 4
        let latitude_brightness = 0.7 + (v - 0.5).abs() * -0.4;
        
        with_storm * latitude_brightness.max(0.5)
    }
}

impl MoonShader {
    pub fn new() -> Self {
        MoonShader {
            base_color: Color::new(180, 180, 180),      
            crater_color: Color::new(120, 120, 120),    
            shadow_color: Color::new(80, 80, 80),       
        }
    }    
}

impl LavaPlanetShader {
    pub fn new() -> Self {
        LavaPlanetShader {
            lava_color: Color::new(255, 80, 20),        
            rock_color: Color::new(60, 40, 40),         
            glow_color: Color::new(255, 200, 50),       
        }
    }
}

impl IcePlanetShader {
    pub fn new() -> Self {
        IcePlanetShader {
            ice_color: Color::new(220, 235, 255),       
            crack_color: Color::new(100, 130, 160),     
            deep_color: Color::new(40, 80, 120),        
        }
    }
    
}

impl DesertPlanetShader {
    pub fn new() -> Self {
        DesertPlanetShader {
            sand_color: Color::new(220, 180, 120),      
            rock_color: Color::new(150, 110, 70),       
            dust_color: Color::new(200, 160, 100),      
        }
    }
}

impl SunShader {
    pub fn new() -> Self {
        SunShader {
            base_color: Color::new(255, 200, 50),
            spot_color: Color::new(200, 120, 20),
            corona_color: Color::new(255, 255, 200),
        }
    }
}

impl RockyPlanetShader {
    pub fn earth_like() -> Self {
        RockyPlanetShader {
            ocean_color: Color::new(30, 100, 180),
            land_color: Color::new(100, 180, 80),
            mountain_color: Color::new(120, 100, 80),
            ice_color: Color::new(240, 250, 255),
        }
    }
}

impl GasGiantShader {
    pub fn jupiter_like() -> Self {
        GasGiantShader {
            band_colors: vec![
                Color::new(200, 180, 150), 
                Color::new(180, 140, 100), 
                Color::new(220, 200, 170), 
                Color::new(160, 120, 80),  
            ],
            storm_color: Color::new(200, 80, 60),
        }
    }
}

pub struct LavaPlanetShader {
    pub lava_color: Color,         
    pub rock_color: Color,         
    pub glow_color: Color,         
}

impl Shader for LavaPlanetShader {
    fn shade(&self, info: &ShaderInfo) -> Color {
        let (u, v) = info.uv;
        
        // Capa 1
        let crack_pattern = cellular_pattern(u, v, 8.0);
        let crack_threshold = 0.4;
        
        let is_lava = crack_pattern < crack_threshold;
        
        // Capa 2
        let flow = fractal_noise(u * 10.0 + info.time * 0.3, v * 10.0 + info.time * 0.2, 3);
        
        let base = if is_lava {
            
            let lava_intensity = 0.8 + flow * 0.4;
            mix_color(self.lava_color, self.glow_color, flow * 0.5) * lava_intensity
        } else {
            let rock_variation = fractal_noise(u * 15.0, v * 15.0, 3);
            self.rock_color * (0.7 + rock_variation * 0.3)
        };
        
        // Capa 3
        let hotspot1 = {
            let du = u - 0.3;
            let dv = v - 0.4;
            let dist = (du * du + dv * dv).sqrt();
            if dist < 0.15 {
                smoothstep(0.15, 0.0, dist)
            } else {
                0.0
            }
        };
        
        let hotspot2 = {
            let du = u - 0.7;
            let dv = v - 0.6;
            let dist = (du * du + dv * dv).sqrt();
            if dist < 0.1 {
                smoothstep(0.1, 0.0, dist)
            } else {
                0.0
            }
        };
        
        let with_hotspots = mix_color(base, self.glow_color, (hotspot1 + hotspot2) * 0.7);
        
        // Capa 4
        let glow_pulse = (info.time * 2.0).sin() * 0.5 + 0.5;
        let glow_factor = if is_lava { 0.3 + glow_pulse * 0.2 } else { 0.0 };
        
        mix_color(with_hotspots, self.glow_color, glow_factor) * (1.0 + glow_factor)
    }
}

pub struct IcePlanetShader {
    pub ice_color: Color,         
    pub crack_color: Color,       
    pub deep_color: Color,         
}

impl Shader for IcePlanetShader {
    fn shade(&self, info: &ShaderInfo) -> Color {
        let (u, v) = info.uv;
        
        // Capa 1
        let ice_noise = fractal_noise(u * 12.0, v * 12.0, 4);
        let base = mix_color(self.ice_color, Color::new(255, 255, 255), ice_noise * 0.3);
        
        // Capa 2
        let crack_large = fractal_noise(u * 5.0, v * 5.0, 3);
        let crack_threshold = 0.55;
        
        let large_crack_factor = if crack_large > crack_threshold {
            smoothstep(crack_threshold, crack_threshold + 0.1, crack_large) * 0.5
        } else {
            0.0
        };
        
        let with_large_cracks = mix_color(base, self.crack_color, large_crack_factor);
        
        // Capa 3
        let crack_fine_u = (u * 40.0).sin() * 0.5 + 0.5;
        let crack_fine_v = (v * 40.0).sin() * 0.5 + 0.5;
        let crack_fine = (crack_fine_u * crack_fine_v).powf(10.0);
        let with_fine_cracks = mix_color(with_large_cracks, self.crack_color, crack_fine * 0.3);
        
        // Capa 4
        let deep_regions = cellular_pattern(u, v, 3.0);
        let deep_threshold = 0.25;
        
        let deep_factor = if deep_regions < deep_threshold {
            smoothstep(deep_threshold, 0.0, deep_regions) * 0.4
        } else {
            0.0
        };
        
        let final_color = mix_color(with_fine_cracks, self.deep_color, deep_factor);
        
        // Iluminación especular fuerte
        let light_dir = Vec3::new(1.0, -0.5, 1.0).normalize();
        let n_dot_l = info.normal.dot(&light_dir).max(0.0);
        let specular = n_dot_l.powf(20.0) * 0.5;
        
        final_color * (0.8 + n_dot_l * 0.2) + Color::new(255, 255, 255) * specular
    }
}

pub struct DesertPlanetShader {
    pub sand_color: Color,         
    pub rock_color: Color,         
    pub dust_color: Color,         
}

impl Shader for DesertPlanetShader {
    fn shade(&self, info: &ShaderInfo) -> Color {
        let (u, v) = info.uv;
        
        // Capa 1
        let dunes = ((u * 20.0 + v * 5.0).sin() * 0.5 + 0.5).powf(2.0);
        let base = mix_color(self.sand_color, self.rock_color, dunes * 0.4);
        
        // Capa 2
        let rock_formations = cellular_pattern(u, v, 6.0);
        let rock_threshold = 0.35;
        
        let rock_factor = if rock_formations < rock_threshold {
            smoothstep(rock_threshold, 0.0, rock_formations) * 0.6
        } else {
            0.0
        };
        
        let with_rocks = mix_color(base, self.rock_color, rock_factor);
        
        // Capa 3
        let dust_storm = fractal_noise(u * 8.0 + info.time * 0.1, v * 8.0, 3);
        let dust_threshold = 0.6;
        
        let dust_factor = if dust_storm > dust_threshold {
            smoothstep(dust_threshold, dust_threshold + 0.2, dust_storm) * 0.4
        } else {
            0.0
        };
        
        let with_dust = mix_color(with_rocks, self.dust_color, dust_factor);
        
        // Capa 4
        let latitude_variation = 1.0 - (v - 0.5).abs() * 0.3;
        
        with_dust * latitude_variation
    }
}