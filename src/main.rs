use nalgebra_glm::{Vec3, normalize, cross};
use minifb::{Key, Window, WindowOptions};
use std::time::Duration;
use std::f32::consts::PI;

mod framebuffer;
mod ray_intersect;
mod sphere;
mod color;
mod camera;
mod shader;
mod ring;
mod orbit;
mod skybox;

use framebuffer::Framebuffer;
use ray_intersect::{RayIntersect, Intersect};
use sphere::Sphere;
use ring::Ring;
use color::Color;
use camera::Camera;
use shader::ShaderType;
use orbit::Orbit;
use skybox::Skybox;

// Estructura para representar un cuerpo celeste con órbita
struct CelestialBody {
    sphere: Sphere,
    orbit_radius: f32,
    orbit_speed: f32,
    orbit_angle: f32,
    orbit_center: Vec3,
}

impl CelestialBody {
    fn new(radius: f32, shader_type: ShaderType, orbit_radius: f32, orbit_speed: f32, initial_angle: f32) -> Self {
        let orbit_center = Vec3::new(0.0, 0.0, 0.0); // Centro en el sol
        let x = orbit_center.x + orbit_radius * initial_angle.cos();
        let z = orbit_center.z + orbit_radius * initial_angle.sin();
        
        CelestialBody {
            sphere: Sphere {
                center: Vec3::new(x, 0.0, z),
                radius,
                shader_type,
            },
            orbit_radius,
            orbit_speed,
            orbit_angle: initial_angle,
            orbit_center,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.orbit_angle += self.orbit_speed * delta_time;
        
        let x = self.orbit_center.x + self.orbit_radius * self.orbit_angle.cos();
        let z = self.orbit_center.z + self.orbit_radius * self.orbit_angle.sin();
        
        self.sphere.center = Vec3::new(x, 0.0, z);
    }
}

fn nearest_sphere_hit(ray_o: &Vec3, ray_d: &Vec3, objects: &[Sphere]) -> Option<(Intersect, usize)> {
    let mut nearest: Option<(Intersect, usize)> = None;
    let mut min_t = f32::INFINITY;
    
    for (idx, obj) in objects.iter().enumerate() {
        let isect = obj.ray_intersect(ray_o, ray_d);
        if isect.is_intersecting && isect.distance < min_t && isect.distance > 1e-3 {
            min_t = isect.distance;
            nearest = Some((isect, idx));
        }
    }
    
    nearest
}

fn intersect_rings(ray_o: &Vec3, ray_d: &Vec3, rings: &[Ring]) -> Vec<(Intersect, usize)> {
    let mut hits = Vec::new();
    
    for (idx, ring) in rings.iter().enumerate() {
        let isect = ring.ray_intersect(ray_o, ray_d);
        if isect.is_intersecting {
            hits.push((isect, idx));
        }
    }
    
    hits.sort_by(|a, b| a.0.distance.partial_cmp(&b.0.distance).unwrap());
    hits
}

fn primary_ray_dir(
    x: usize, 
    y: usize, 
    w: usize, 
    h: usize, 
    fov: f32, 
    cam_eye: &Vec3, 
    cam_center: &Vec3, 
    cam_up: &Vec3
) -> Vec3 {
    let forward = normalize(&(cam_center - cam_eye));
    let right = normalize(&cross(&forward, cam_up));
    let up = cross(&right, &forward);

    let aspect = w as f32 / h as f32;
    let px = (2.0 * ((x as f32 + 0.5) / w as f32) - 1.0) * (fov * 0.5).tan() * aspect;
    let py = (1.0 - 2.0 * ((y as f32 + 0.5) / h as f32)) * (fov * 0.5).tan();

    normalize(&(forward + right * px + up * py))
}

fn render_with_shaders(
    ray_o: Vec3,
    ray_d: Vec3,
    spheres: &[Sphere],
    rings: &[Ring],
    time: f32,
    background_color: Color,
) -> Color {
    let sphere_hit = nearest_sphere_hit(&ray_o, &ray_d, spheres);
    let ring_hits = intersect_rings(&ray_o, &ray_d, rings);
    
    // Color base
    let mut final_color = background_color;
    
    if let Some((hit, idx)) = sphere_hit {
        let sphere_color = spheres[idx].shade(&hit.point, &hit.normal, hit.distance, time);
        
        let mut rings_in_front = false;
        for (ring_hit, _) in &ring_hits {
            if ring_hit.distance < hit.distance {
                rings_in_front = true;
                break;
            }
        }
        
        if !rings_in_front {
            final_color = sphere_color;
        }
    }
    
    for (ring_hit, ring_idx) in ring_hits.iter().rev() {
        let to_hit = ring_hit.point - rings[*ring_idx].center;
        let distance_from_center = to_hit.magnitude();
        
        let (ring_color, alpha) = rings[*ring_idx].shade(&ring_hit.point, distance_from_center);
        final_color = ring_color * alpha + final_color * (1.0 - alpha);
    }
    
    final_color
}

// Función para verificar colisión con esferas
fn check_collision(position: &Vec3, spheres: &[Sphere], min_distance: f32) -> bool {
    for sphere in spheres {
        let distance = (position - sphere.center).magnitude();
        if distance < sphere.radius + min_distance {
            return true;
        }
    }
    false
}


fn draw_fps_text(fb: &mut Framebuffer, fps: f32, x: usize, y: usize) {
    let fps_text = format!("FPS: {:.1}", fps);
    
    let digits = [
        [0b111, 0b101, 0b101, 0b101, 0b111],
        [0b010, 0b110, 0b010, 0b010, 0b111],
        [0b111, 0b001, 0b111, 0b100, 0b111],
        [0b111, 0b001, 0b111, 0b001, 0b111],
        [0b101, 0b101, 0b111, 0b001, 0b001],
        [0b111, 0b100, 0b111, 0b001, 0b111],
        [0b111, 0b100, 0b111, 0b101, 0b111],
        [0b111, 0b001, 0b001, 0b001, 0b001],
        [0b111, 0b101, 0b111, 0b101, 0b111],
        [0b111, 0b101, 0b111, 0b001, 0b111],
    ];
    
    let mut offset_x = x;
    fb.set_current_color(0xFFFFFF); // Blanco
    
    for ch in fps_text.chars() {
        if ch.is_numeric() {
            let digit = ch.to_digit(10).unwrap() as usize;
            let pattern = digits[digit];
            
            for (row, &bits) in pattern.iter().enumerate() {
                for col in 0..3 {
                    if (bits >> (2 - col)) & 1 == 1 {
                        let px = offset_x + col * 2;
                        let py = y + row * 2;
                        if px < fb.width && py < fb.height {
                            fb.point(px, py);
                            fb.point(px + 1, py);
                            fb.point(px, py + 1);
                            fb.point(px + 1, py + 1);
                        }
                    }
                }
            }
            offset_x += 8;
        } else if ch == '.' {
            // Dibujar punto
            if offset_x < fb.width && y + 8 < fb.height {
                fb.point(offset_x, y + 8);
                fb.point(offset_x + 1, y + 8);
            }
            offset_x += 4;
        } else {
            offset_x += 6;
        }
    }
}

fn main() {
    let width: usize = 800;
    let height: usize = 600;

    let mut fb = Framebuffer::new(width, height);
    fb.set_background_color(0x00000000);

    let mut window = Window::new(
        "Sistema Solar",
        width,
        height,
        WindowOptions::default(),
    ).unwrap();

    // Cámara
    let mut camera = Camera::new(
        Vec3::new(0.0, 15.0, 0.1),  // Posición alta mirando hacia abajo
        Vec3::new(0.0, 0.0, 0.0),   // Mirando al centro
        Vec3::new(0.0, 0.0, -1.0),
    );
    
    let fov = PI / 3.0;
    let rotation_speed = PI / 100.0;
    let move_speed = 0.3;  // Velocidad de movimiento
    let zoom_speed = 0.5;
    let min_camera_distance = 2.0; // Distancia mínima para colisiones

    // Sol
    let sun = Sphere {
        center: Vec3::new(0.0, 0.0, 0.0),
        radius: 0.6,
        shader_type: ShaderType::Sun,
    };

    // Planetas con órbitas
    let mut planets = vec![
        CelestialBody::new(0.35, ShaderType::IcePlanet, 2.5, 0.8, 0.0),        // Planeta Helado
        CelestialBody::new(0.4, ShaderType::DesertPlanet, 4.0, 0.6, PI / 3.0), // Planeta Desértico
        CelestialBody::new(0.45, ShaderType::RockyPlanet, 5.5, 0.5, PI),       // Tierra con luna
        CelestialBody::new(0.35, ShaderType::LavaPlanet, 7.0, 0.4, PI * 1.5),  // Planeta de lava
        CelestialBody::new(0.7, ShaderType::GasGiant, 10.0, 0.2, PI / 2.0),    // Planeta gaseoso con anillos
    ];

    // Luna
    let mut moon = CelestialBody {
        sphere: Sphere {
            center: Vec3::new(0.0, 0.0, 0.0),
            radius: 0.12,
            shader_type: ShaderType::Moon,
        },
        orbit_radius: 0.7,
        orbit_speed: 2.0,
        orbit_angle: 0.0,
        orbit_center: planets[2].sphere.center, // Centro en la Tierra
    };

    // Anillos para Planeta Gaseoso
    let mut rings = vec![
        Ring::saturn(planets[4].sphere.center, 0.7)
    ];

    // Órbitas
    let orbits = vec![
        Orbit::new(Vec3::new(0.0, 0.0, 0.0), 2.5, Color::new(255, 255, 255), 1),  
        Orbit::new(Vec3::new(0.0, 0.0, 0.0), 4.0, Color::new(255, 255, 255), 1),  
        Orbit::new(Vec3::new(0.0, 0.0, 0.0), 5.5, Color::new(255, 255, 255), 1),  
        Orbit::new(Vec3::new(0.0, 0.0, 0.0), 7.0, Color::new(255, 255, 255), 1),  
        Orbit::new(Vec3::new(0.0, 0.0, 0.0), 10.0, Color::new(255, 255, 255), 1), 
    ];

    // Skybox con estrellas
    let skybox = Skybox::new(width, height, 800);

    let frame_delay = Duration::from_millis(33); //Objetivo de 30 fps
    let mut time = 0.0f32;
    
    let mut frame_count = 0;
    let mut fps_timer = std::time::Instant::now();
    let mut current_fps = 0.0;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let old_eye = camera.eye;
        

        if window.is_key_down(Key::Left) {
            camera.orbit(rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Right) {
            camera.orbit(-rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Up) {
            camera.orbit(0.0, -rotation_speed);
        }
        if window.is_key_down(Key::Down) {
            camera.orbit(0.0, rotation_speed);
        }


        // Movimiento
        
        let forward = (camera.center - camera.eye).normalize();
        let right = forward.cross(&camera.up).normalize();
        let up = camera.up.normalize();
        

        if window.is_key_down(Key::A) {
            camera.eye = camera.eye - right * move_speed;
            camera.center = camera.center - right * move_speed;
        }
        if window.is_key_down(Key::D) {
            camera.eye = camera.eye + right * move_speed;
            camera.center = camera.center + right * move_speed;
        }
        
        if window.is_key_down(Key::W) {
            camera.eye = camera.eye + forward * move_speed;
            camera.center = camera.center + forward * move_speed;
        }
        if window.is_key_down(Key::S) {
            camera.eye = camera.eye - forward * move_speed;
            camera.center = camera.center - forward * move_speed;
        }
        
        if window.is_key_down(Key::Q) {
            camera.eye = camera.eye + up * move_speed;
            camera.center = camera.center + up * move_speed;
        }
        if window.is_key_down(Key::E) {
            camera.eye = camera.eye - up * move_speed;
            camera.center = camera.center - up * move_speed;
        }

        // Zoom
        if window.is_key_down(Key::Z) {
            let direction = (camera.center - camera.eye).normalize();
            camera.eye = camera.eye + direction * zoom_speed;
        }
        if window.is_key_down(Key::X) {
            let direction = (camera.center - camera.eye).normalize();
            camera.eye = camera.eye - direction * zoom_speed;
        }

        // Crear lista de todas las esferas para colisión
        let mut all_spheres = vec![sun];
        for planet in &planets {
            all_spheres.push(planet.sphere);
        }
        all_spheres.push(moon.sphere);

        // Verificar colisión 
        if check_collision(&camera.eye, &all_spheres, min_camera_distance) {
            camera.eye = old_eye;
        }

        // Actualizar posiciones de planetas
        for planet in &mut planets {
            planet.update(0.016);
        }

        // Actualizar luna
        moon.orbit_center = planets[2].sphere.center;
        moon.update(0.016);

        // Actualizar posición de anillos
        rings[0].center = planets[4].sphere.center;

        time += 0.016;

        // Calcular FPS
        frame_count += 1;
        let elapsed = fps_timer.elapsed();
        if elapsed.as_secs_f32() >= 1.0 {
            current_fps = frame_count as f32 / elapsed.as_secs_f32();
            frame_count = 0;
            fps_timer = std::time::Instant::now();
        }

        // Renderizar
        fb.clear();

        // Dibujar skybox
        skybox.draw_with_twinkle(&mut fb, time);


        for y in 0..height {
            for x in 0..width {
                // Leer el color actual del pixel
                let background_pixel = fb.buffer[y * width + x];
                let background_color = Color::from_hex(background_pixel);
                
                let dir = primary_ray_dir(
                    x, y, 
                    width, height, 
                    fov, 
                    &camera.eye, 
                    &camera.center, 
                    &camera.up
                );

                let color = render_with_shaders(camera.eye, dir, &all_spheres, &rings, time, background_color);
                fb.set_current_color(color.to_hex());
                fb.point(x, y);
            }
        }

        // Dibujar órbitas
        for orbit in &orbits {
            orbit.draw(&mut fb, &camera, width, height, fov);
        }

        // Mostrar FPS
        draw_fps_text(&mut fb, current_fps, 10, 10);

        window.update_with_buffer(&fb.buffer, width, height).unwrap();
        std::thread::sleep(frame_delay);
    }
}