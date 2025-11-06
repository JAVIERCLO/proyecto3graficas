use crate::color::Color;
use crate::framebuffer::Framebuffer;

pub struct Skybox {
    stars: Vec<Star>,
}
struct Star {
    x: usize,
    y: usize,
    brightness: u8,
    size: usize,
}

impl Skybox {
    pub fn new(width: usize, height: usize, star_count: usize) -> Self {
        let mut stars = Vec::new();
        
        // Generar estrellas con posiciones pseudo-aleatorias
        for i in 0..star_count {
            // Algoritmo de generación pseudo-aleatoria
            let seed = i as f32;
            let x = ((seed * 12.9898).sin() * 43758.5453).fract();
            let y = ((seed * 78.233).sin() * 43758.5453).fract();
            let brightness_seed = ((seed * 45.164).sin() * 43758.5453).fract();
            let size_seed = ((seed * 67.891).sin() * 43758.5453).fract();
            
            let x_pos = (x * width as f32) as usize;
            let y_pos = (y * height as f32) as usize;
            
            // Variar brillo
            let brightness = (150.0 + brightness_seed * 105.0) as u8;
            
            // Variar tamaño
            let size = if size_seed > 0.9 {
                3 // Estrellas grandes
            } else if size_seed > 0.7 {
                2 // Estrellas medianas
            } else {
                1 // Estrellas pequeñas
            };
            
            stars.push(Star {
                x: x_pos,
                y: y_pos,
                brightness,
                size,
            });
        }
        
        Skybox { stars }
    }
    
    
    fn draw_cross(&self, fb: &mut Framebuffer, x: i32, y: i32) {
        let offsets = [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)];
        
        for (dx, dy) in offsets.iter() {
            let px = x + dx;
            let py = y + dy;
            if px >= 0 && px < fb.width as i32 && py >= 0 && py < fb.height as i32 {
                fb.point(px as usize, py as usize);
            }
        }
    }
    
    fn draw_large_star(&self, fb: &mut Framebuffer, x: i32, y: i32) {
        let offsets = [
            (0, 0),   // Centro
            (-1, 0), (1, 0), (0, -1), (0, 1),  // Cruz
            (-1, -1), (1, -1), (-1, 1), (1, 1),  // Diagonales
        ];
        
        for (dx, dy) in offsets.iter() {
            let px = x + dx;
            let py = y + dy;
            if px >= 0 && px < fb.width as i32 && py >= 0 && py < fb.height as i32 {
                fb.point(px as usize, py as usize);
            }
        }
    }
    
    // Dibujar estrellas
    pub fn draw_with_twinkle(&self, fb: &mut Framebuffer, time: f32) {
        for (i, star) in self.stars.iter().enumerate() {
            // Parpadeo
            let twinkle_seed = (i as f32 * 0.1 + time).sin() * 0.5 + 0.5;
            let brightness = (star.brightness as f32 * (0.7 + twinkle_seed * 0.3)) as u8;
            
            let color = Color::new(brightness, brightness, brightness);
            fb.set_current_color(color.to_hex());
            
            // Dibujar estrella según su tamaño
            match star.size {
                1 => {
                    if star.x < fb.width && star.y < fb.height {
                        fb.point(star.x, star.y);
                    }
                },
                2 => {
                    self.draw_cross(fb, star.x as i32, star.y as i32);
                },
                3 => {
                    self.draw_large_star(fb, star.x as i32, star.y as i32);
                },
                _ => {},
            }
        }
    }
}