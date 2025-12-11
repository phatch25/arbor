//! ARBOR - Procedural Botanical Simulator
//!
//! An L-system based plant and fractal generator.
//! L-systems (Lindenmayer systems) use simple rewriting rules
//! to create complex, natural-looking structures.

use clap::{Parser, Subcommand, ValueEnum};
use gif::{Encoder, Frame, Repeat};
use image::{ImageBuffer, Rgb, RgbImage};
use rand::prelude::*;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fs::File;
use std::io::BufWriter;

/// Procedural botanical simulator using L-systems
#[derive(Parser)]
#[command(name = "arbor")]
#[command(about = "Generate beautiful botanical structures from simple rules")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a preset botanical structure
    Grow {
        /// Preset to use
        #[arg(value_enum)]
        preset: Preset,

        /// Number of iterations
        #[arg(short, long, default_value = "5")]
        iterations: usize,

        /// Output file (PNG)
        #[arg(short, long, default_value = "arbor_output.png")]
        output: String,

        /// Image width
        #[arg(long, default_value = "800")]
        width: u32,

        /// Image height
        #[arg(long, default_value = "800")]
        height: u32,

        /// Random seed
        #[arg(short, long)]
        seed: Option<u64>,

        /// Show ASCII preview
        #[arg(long)]
        ascii: bool,

        /// Line color (hex, e.g., 228B22 for forest green)
        #[arg(long)]
        color: Option<String>,
    },

    /// Generate growth animation as GIF
    Animate {
        /// Preset to use
        #[arg(value_enum)]
        preset: Preset,

        /// Maximum iterations
        #[arg(short, long, default_value = "6")]
        iterations: usize,

        /// Output file (GIF)
        #[arg(short, long, default_value = "arbor_growth.gif")]
        output: String,

        /// Image size
        #[arg(long, default_value = "400")]
        size: u32,

        /// Random seed
        #[arg(short, long)]
        seed: Option<u64>,

        /// Frame delay in centiseconds
        #[arg(long, default_value = "100")]
        delay: u16,
    },

    /// Create a custom L-system
    Custom {
        /// Axiom (starting string)
        #[arg(short, long)]
        axiom: String,

        /// Production rules (format: "F=FF,X=F[+X][-X]")
        #[arg(short, long)]
        rules: String,

        /// Turn angle in degrees
        #[arg(long, default_value = "25")]
        angle: f64,

        /// Number of iterations
        #[arg(short, long, default_value = "4")]
        iterations: usize,

        /// Output file
        #[arg(short, long, default_value = "arbor_custom.png")]
        output: String,

        /// Image width
        #[arg(long, default_value = "800")]
        width: u32,

        /// Image height
        #[arg(long, default_value = "800")]
        height: u32,
    },

    /// Generate a random species
    Species {
        /// Random seed
        #[arg(short, long)]
        seed: Option<u64>,

        /// Number of iterations
        #[arg(short, long, default_value = "5")]
        iterations: usize,

        /// Output file
        #[arg(short, long, default_value = "arbor_species.png")]
        output: String,

        /// Image size
        #[arg(long, default_value = "800")]
        size: u32,
    },

    /// List all available presets with descriptions
    List,

    /// Explain L-system symbols
    Explain,
}

#[derive(Clone, Copy, ValueEnum, Debug)]
enum Preset {
    /// Simple binary tree
    BinaryTree,
    /// Stochastic tree with random branching
    StochasticTree,
    /// Tall pine tree
    Pine,
    /// Weeping willow
    Willow,
    /// Oak tree with thick branches
    Oak,
    /// Classic fern frond
    Fern,
    /// Barnsley fern approximation
    BarnsleyFern,
    /// Simple bush
    Bush,
    /// Flowering bush
    FlowerBush,
    /// Underwater seaweed
    Seaweed,
    /// Dragon curve fractal
    Dragon,
    /// Koch snowflake
    Koch,
    /// Sierpinski triangle
    Sierpinski,
    /// Hilbert curve
    Hilbert,
    /// Penrose tiling element
    Penrose,
    /// Spiral phyllotaxis (sunflower)
    Spiral,
    /// Branching coral
    Coral,
    /// Grass tuft
    Grass,
    /// Vine with tendrils
    Vine,
    /// Bonsai tree
    Bonsai,
}

/// L-System definition
#[derive(Clone)]
struct LSystem {
    axiom: String,
    rules: HashMap<char, Vec<(f64, String)>>, // char -> [(probability, replacement)]
    angle: f64,                                // turn angle in radians
    length_factor: f64,                        // length reduction per iteration
    width_factor: f64,                         // width reduction per branch
    initial_angle: f64,                        // starting direction
    color: [u8; 3],                            // RGB color
    name: String,
}

impl LSystem {
    fn new(name: &str, axiom: &str, angle_deg: f64) -> Self {
        LSystem {
            axiom: axiom.to_string(),
            rules: HashMap::new(),
            angle: angle_deg * PI / 180.0,
            length_factor: 1.0,
            width_factor: 0.7,
            initial_angle: -PI / 2.0, // Start pointing up
            color: [34, 139, 34],      // Forest green
            name: name.to_string(),
        }
    }

    fn rule(mut self, from: char, to: &str) -> Self {
        self.rules
            .entry(from)
            .or_insert_with(Vec::new)
            .push((1.0, to.to_string()));
        self
    }

    fn stochastic_rule(mut self, from: char, prob: f64, to: &str) -> Self {
        self.rules
            .entry(from)
            .or_insert_with(Vec::new)
            .push((prob, to.to_string()));
        self
    }

    fn length_factor(mut self, factor: f64) -> Self {
        self.length_factor = factor;
        self
    }

    fn width_factor(mut self, factor: f64) -> Self {
        self.width_factor = factor;
        self
    }

    fn initial_angle(mut self, angle_deg: f64) -> Self {
        self.initial_angle = angle_deg * PI / 180.0;
        self
    }

    fn color(mut self, r: u8, g: u8, b: u8) -> Self {
        self.color = [r, g, b];
        self
    }

    /// Generate the L-system string after n iterations
    fn generate(&self, iterations: usize, rng: &mut impl Rng) -> String {
        let mut current = self.axiom.clone();

        for _ in 0..iterations {
            let mut next = String::with_capacity(current.len() * 2);

            for ch in current.chars() {
                if let Some(replacements) = self.rules.get(&ch) {
                    // Handle stochastic rules
                    if replacements.len() == 1 {
                        next.push_str(&replacements[0].1);
                    } else {
                        let total: f64 = replacements.iter().map(|(p, _)| p).sum();
                        let mut r = rng.gen::<f64>() * total;
                        for (prob, replacement) in replacements {
                            r -= prob;
                            if r <= 0.0 {
                                next.push_str(replacement);
                                break;
                            }
                        }
                    }
                } else {
                    next.push(ch);
                }
            }

            current = next;
        }

        current
    }
}

/// Turtle graphics state
#[derive(Clone)]
struct TurtleState {
    x: f64,
    y: f64,
    angle: f64,
    width: f64,
}

/// A line segment to render
#[derive(Clone)]
struct Segment {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    width: f64,
}

/// Interpret L-system string as turtle graphics
fn interpret(
    lsystem: &LSystem,
    commands: &str,
    iterations: usize,
) -> Vec<Segment> {
    let mut segments = Vec::new();
    let mut stack: Vec<TurtleState> = Vec::new();

    // Calculate step length based on iterations
    let step_length = 10.0 * lsystem.length_factor.powi(iterations as i32);

    let mut state = TurtleState {
        x: 0.0,
        y: 0.0,
        angle: lsystem.initial_angle,
        width: 3.0,
    };

    for ch in commands.chars() {
        match ch {
            'F' | 'G' | 'A' | 'B' => {
                // Move forward and draw
                let new_x = state.x + step_length * state.angle.cos();
                let new_y = state.y + step_length * state.angle.sin();

                segments.push(Segment {
                    x1: state.x,
                    y1: state.y,
                    x2: new_x,
                    y2: new_y,
                    width: state.width,
                });

                state.x = new_x;
                state.y = new_y;
            }
            'f' => {
                // Move forward without drawing
                state.x += step_length * state.angle.cos();
                state.y += step_length * state.angle.sin();
            }
            '+' => {
                // Turn right
                state.angle += lsystem.angle;
            }
            '-' => {
                // Turn left
                state.angle -= lsystem.angle;
            }
            '|' => {
                // Turn around
                state.angle += PI;
            }
            '[' => {
                // Push state
                stack.push(state.clone());
                state.width *= lsystem.width_factor;
            }
            ']' => {
                // Pop state
                if let Some(s) = stack.pop() {
                    state = s;
                }
            }
            '>' => {
                // Multiply length
                // Used for some systems
            }
            '<' => {
                // Divide length
            }
            _ => {}
        }
    }

    segments
}

/// Calculate bounding box of segments
fn bounding_box(segments: &[Segment]) -> (f64, f64, f64, f64) {
    if segments.is_empty() {
        return (0.0, 0.0, 1.0, 1.0);
    }

    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;

    for seg in segments {
        min_x = min_x.min(seg.x1).min(seg.x2);
        min_y = min_y.min(seg.y1).min(seg.y2);
        max_x = max_x.max(seg.x1).max(seg.x2);
        max_y = max_y.max(seg.y1).max(seg.y2);
    }

    // Add padding
    let padding_x = (max_x - min_x) * 0.1;
    let padding_y = (max_y - min_y) * 0.1;

    (
        min_x - padding_x,
        min_y - padding_y,
        max_x + padding_x,
        max_y + padding_y,
    )
}

/// Render segments to an image
fn render(
    segments: &[Segment],
    width: u32,
    height: u32,
    color: [u8; 3],
    bg_color: [u8; 3],
) -> RgbImage {
    let mut img: RgbImage = ImageBuffer::from_pixel(width, height, Rgb(bg_color));

    if segments.is_empty() {
        return img;
    }

    let (min_x, min_y, max_x, max_y) = bounding_box(segments);
    let scale_x = (width as f64 - 20.0) / (max_x - min_x);
    let scale_y = (height as f64 - 20.0) / (max_y - min_y);
    let scale = scale_x.min(scale_y);

    let offset_x = (width as f64 - (max_x - min_x) * scale) / 2.0 - min_x * scale;
    let offset_y = (height as f64 - (max_y - min_y) * scale) / 2.0 - min_y * scale;

    for seg in segments {
        let x1 = (seg.x1 * scale + offset_x) as i32;
        let y1 = (seg.y1 * scale + offset_y) as i32;
        let x2 = (seg.x2 * scale + offset_x) as i32;
        let y2 = (seg.y2 * scale + offset_y) as i32;

        draw_line_aa(&mut img, x1, y1, x2, y2, color, seg.width * scale / 10.0);
    }

    img
}

/// Draw an anti-aliased line using Xiaolin Wu's algorithm
fn draw_line_aa(
    img: &mut RgbImage,
    mut x0: i32,
    mut y0: i32,
    mut x1: i32,
    mut y1: i32,
    color: [u8; 3],
    width: f64,
) {
    let steep = (y1 - y0).abs() > (x1 - x0).abs();

    if steep {
        std::mem::swap(&mut x0, &mut y0);
        std::mem::swap(&mut x1, &mut y1);
    }

    if x0 > x1 {
        std::mem::swap(&mut x0, &mut x1);
        std::mem::swap(&mut y0, &mut y1);
    }

    let dx = x1 - x0;
    let dy = y1 - y0;

    let gradient = if dx == 0 { 1.0 } else { dy as f64 / dx as f64 };

    // Handle first endpoint
    let xend = x0;
    let yend = y0 as f64;
    let xpxl1 = xend;
    let mut intery = yend + gradient;

    // Handle second endpoint
    let xpxl2 = x1;

    // Main loop
    let line_width = width.max(1.0);

    for x in xpxl1..=xpxl2 {
        for w in 0..=(line_width.ceil() as i32) {
            let offset = w as f64 - line_width / 2.0;
            let y_base = intery + offset;

            if steep {
                plot(img, y_base.floor() as i32, x, color, 1.0 - y_base.fract());
                plot(img, y_base.floor() as i32 + 1, x, color, y_base.fract());
            } else {
                plot(img, x, y_base.floor() as i32, color, 1.0 - y_base.fract());
                plot(img, x, y_base.floor() as i32 + 1, color, y_base.fract());
            }
        }

        if x < xpxl2 {
            intery += gradient;
        }
    }
}

fn plot(img: &mut RgbImage, x: i32, y: i32, color: [u8; 3], brightness: f64) {
    if x >= 0 && y >= 0 && x < img.width() as i32 && y < img.height() as i32 {
        let pixel = img.get_pixel_mut(x as u32, y as u32);
        let br = brightness.clamp(0.0, 1.0);

        // Blend with existing pixel
        pixel[0] = ((pixel[0] as f64 * (1.0 - br) + color[0] as f64 * br)) as u8;
        pixel[1] = ((pixel[1] as f64 * (1.0 - br) + color[1] as f64 * br)) as u8;
        pixel[2] = ((pixel[2] as f64 * (1.0 - br) + color[2] as f64 * br)) as u8;
    }
}

/// Render to ASCII art
fn render_ascii(segments: &[Segment], width: usize, height: usize) -> String {
    if segments.is_empty() {
        return String::new();
    }

    let mut canvas = vec![vec![' '; width]; height];
    let (min_x, min_y, max_x, max_y) = bounding_box(segments);

    let scale_x = (width as f64 - 2.0) / (max_x - min_x);
    let scale_y = (height as f64 - 2.0) / (max_y - min_y);
    let scale = scale_x.min(scale_y);

    let offset_x = ((width as f64 - (max_x - min_x) * scale) / 2.0 - min_x * scale).max(0.0);
    let offset_y = ((height as f64 - (max_y - min_y) * scale) / 2.0 - min_y * scale).max(0.0);

    for seg in segments {
        let x1 = ((seg.x1 * scale + offset_x) as usize).min(width - 1);
        let y1 = ((seg.y1 * scale + offset_y) as usize).min(height - 1);
        let x2 = ((seg.x2 * scale + offset_x) as usize).min(width - 1);
        let y2 = ((seg.y2 * scale + offset_y) as usize).min(height - 1);

        // Draw line using Bresenham's algorithm
        draw_ascii_line(&mut canvas, x1, y1, x2, y2);
    }

    canvas
        .iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn draw_ascii_line(canvas: &mut [Vec<char>], x0: usize, y0: usize, x1: usize, y1: usize) {
    let dx = (x1 as i32 - x0 as i32).abs();
    let dy = (y1 as i32 - y0 as i32).abs();
    let sx: i32 = if x0 < x1 { 1 } else { -1 };
    let sy: i32 = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;

    let mut x = x0 as i32;
    let mut y = y0 as i32;

    let height = canvas.len();
    let width = if height > 0 { canvas[0].len() } else { 0 };

    loop {
        if y >= 0 && (y as usize) < height && x >= 0 && (x as usize) < width {
            // Choose character based on direction
            let ch = if dx > dy * 2 {
                '-'
            } else if dy > dx * 2 {
                '|'
            } else if (sx > 0) == (sy > 0) {
                '\\'
            } else {
                '/'
            };
            canvas[y as usize][x as usize] = ch;
        }

        if x == x1 as i32 && y == y1 as i32 {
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

/// Create an animated GIF of growth
fn create_animation(
    lsystem: &LSystem,
    max_iterations: usize,
    size: u32,
    output: &str,
    delay: u16,
    rng: &mut impl Rng,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(output)?;
    let mut encoder = Encoder::new(BufWriter::new(file), size as u16, size as u16, &[])?;
    encoder.set_repeat(Repeat::Infinite)?;

    println!("Generating growth animation...");

    for i in 0..=max_iterations {
        let commands = lsystem.generate(i, rng);
        let segments = interpret(lsystem, &commands, i);

        // We need to use consistent bounding for smooth animation
        // Use the final iteration's bounds
        let final_commands = lsystem.generate(max_iterations, rng);
        let final_segments = interpret(lsystem, &final_commands, max_iterations);
        let (min_x, min_y, max_x, max_y) = bounding_box(&final_segments);

        let mut img: RgbImage = ImageBuffer::from_pixel(size, size, Rgb([255, 255, 255]));

        if !segments.is_empty() {
            let scale_x = (size as f64 - 20.0) / (max_x - min_x);
            let scale_y = (size as f64 - 20.0) / (max_y - min_y);
            let scale = scale_x.min(scale_y);

            let offset_x = (size as f64 - (max_x - min_x) * scale) / 2.0 - min_x * scale;
            let offset_y = (size as f64 - (max_y - min_y) * scale) / 2.0 - min_y * scale;

            for seg in &segments {
                let x1 = (seg.x1 * scale + offset_x) as i32;
                let y1 = (seg.y1 * scale + offset_y) as i32;
                let x2 = (seg.x2 * scale + offset_x) as i32;
                let y2 = (seg.y2 * scale + offset_y) as i32;

                draw_line_aa(&mut img, x1, y1, x2, y2, lsystem.color, seg.width * scale / 10.0);
            }
        }

        // Convert to GIF frame
        let mut frame_data = vec![0u8; (size * size * 3) as usize];
        for (i, pixel) in img.pixels().enumerate() {
            frame_data[i * 3] = pixel[0];
            frame_data[i * 3 + 1] = pixel[1];
            frame_data[i * 3 + 2] = pixel[2];
        }

        let mut frame = Frame::from_rgb(size as u16, size as u16, &frame_data);
        frame.delay = delay;
        encoder.write_frame(&frame)?;

        print!("\rFrame {}/{}", i + 1, max_iterations + 1);
    }

    println!("\nAnimation saved to {}", output);
    Ok(())
}

/// Get preset L-system
fn get_preset(preset: Preset) -> LSystem {
    match preset {
        Preset::BinaryTree => LSystem::new("Binary Tree", "X", 45.0)
            .rule('X', "F[+X][-X]")
            .rule('F', "FF")
            .length_factor(0.5)
            .color(101, 67, 33),

        Preset::StochasticTree => LSystem::new("Stochastic Tree", "X", 25.0)
            .stochastic_rule('X', 0.5, "F[+X]F[-X]+X")
            .stochastic_rule('X', 0.5, "F[-X]F[+X]-X")
            .rule('F', "FF")
            .length_factor(0.5)
            .color(101, 67, 33),

        Preset::Pine => LSystem::new("Pine Tree", "FFFA", 18.0)
            .rule('A', "F[++A][+A][A][-A][--A]")
            .length_factor(0.65)
            .width_factor(0.6)
            .color(34, 100, 34),

        Preset::Willow => LSystem::new("Weeping Willow", "FFFX", 20.0)
            .rule('X', "FF[+X][-X][++X][--X]FF[+X][-X]X")
            .rule('F', "FF")
            .length_factor(0.4)
            .width_factor(0.8)
            .color(85, 107, 47),

        Preset::Oak => LSystem::new("Oak Tree", "FX", 30.0)
            .stochastic_rule('X', 0.33, "F[+FX][-FX]FX")
            .stochastic_rule('X', 0.33, "F[-FX]FX")
            .stochastic_rule('X', 0.34, "F[+FX]FX")
            .rule('F', "FF")
            .length_factor(0.5)
            .width_factor(0.65)
            .color(101, 67, 33),

        Preset::Fern => LSystem::new("Fern", "X", 25.0)
            .rule('X', "F+[[X]-X]-F[-FX]+X")
            .rule('F', "FF")
            .length_factor(0.5)
            .color(34, 139, 34),

        Preset::BarnsleyFern => LSystem::new("Barnsley Fern", "X", 25.7)
            .rule('X', "F+[[X]-X]-F[-FX]+X")
            .rule('F', "FF")
            .length_factor(0.45)
            .initial_angle(-65.0)
            .color(0, 100, 0),

        Preset::Bush => LSystem::new("Bush", "F", 22.5)
            .rule('F', "FF+[+F-F-F]-[-F+F+F]")
            .length_factor(0.5)
            .color(34, 139, 34),

        Preset::FlowerBush => LSystem::new("Flowering Bush", "X", 25.0)
            .rule('X', "F[+X]F[-X]+X")
            .rule('F', "FF")
            .length_factor(0.5)
            .color(255, 105, 180), // Pink

        Preset::Seaweed => LSystem::new("Seaweed", "F", 22.0)
            .rule('F', "FF[-F++F][+F--F]++F--F")
            .length_factor(0.4)
            .initial_angle(-90.0)
            .color(0, 128, 128), // Teal

        Preset::Dragon => LSystem::new("Dragon Curve", "FX", 90.0)
            .rule('X', "X+YF+")
            .rule('Y', "-FX-Y")
            .length_factor(1.0)
            .initial_angle(0.0)
            .color(128, 0, 128), // Purple

        Preset::Koch => LSystem::new("Koch Snowflake", "F++F++F", 60.0)
            .rule('F', "F-F++F-F")
            .length_factor(0.33)
            .initial_angle(0.0)
            .color(70, 130, 180), // Steel blue

        Preset::Sierpinski => LSystem::new("Sierpinski Triangle", "F-G-G", 120.0)
            .rule('F', "F-G+F+G-F")
            .rule('G', "GG")
            .length_factor(0.5)
            .initial_angle(0.0)
            .color(255, 140, 0), // Orange

        Preset::Hilbert => LSystem::new("Hilbert Curve", "X", 90.0)
            .rule('X', "-YF+XFX+FY-")
            .rule('Y', "+XF-YFY-FX+")
            .length_factor(0.5)
            .initial_angle(0.0)
            .color(65, 105, 225), // Royal blue

        Preset::Penrose => LSystem::new("Penrose Tiling", "[X]++[X]++[X]++[X]++[X]", 36.0)
            .rule('F', "")
            .rule('W', "YF++ZF----XF[-YF----WF]++")
            .rule('X', "+YF--ZF[---WF--XF]+")
            .rule('Y', "-WF++XF[+++YF++ZF]-")
            .rule('Z', "--YF++++WF[+ZF++++XF]--XF")
            .length_factor(0.6)
            .initial_angle(0.0)
            .color(218, 165, 32), // Goldenrod

        Preset::Spiral => LSystem::new("Spiral Phyllotaxis", "X", 137.5)
            .rule('X', "F[+X][-X]FX")
            .rule('F', "FF")
            .length_factor(0.5)
            .color(255, 215, 0), // Gold

        Preset::Coral => LSystem::new("Coral", "F", 25.0)
            .stochastic_rule('F', 0.33, "FF[+F][−F]")
            .stochastic_rule('F', 0.33, "F[+F]F")
            .stochastic_rule('F', 0.34, "F[-F]F")
            .length_factor(0.6)
            .color(255, 127, 80), // Coral color

        Preset::Grass => LSystem::new("Grass Tuft", "X", 20.0)
            .stochastic_rule('X', 0.25, "F[+X][-X]")
            .stochastic_rule('X', 0.25, "F[-X]FX")
            .stochastic_rule('X', 0.25, "F[+X]FX")
            .stochastic_rule('X', 0.25, "F")
            .rule('F', "FF")
            .length_factor(0.6)
            .width_factor(0.9)
            .color(124, 252, 0), // Lawn green

        Preset::Vine => LSystem::new("Vine", "X", 35.0)
            .rule('X', "F-[[X]+X]+F[+FX]-X")
            .rule('F', "FF")
            .length_factor(0.5)
            .color(34, 139, 34),

        Preset::Bonsai => LSystem::new("Bonsai", "X", 30.0)
            .stochastic_rule('X', 0.4, "F[-X][+X]FX")
            .stochastic_rule('X', 0.4, "F[+X][-X]FX")
            .stochastic_rule('X', 0.2, "FX")
            .rule('F', "FF")
            .length_factor(0.5)
            .width_factor(0.6)
            .color(139, 69, 19), // Saddle brown
    }
}

/// Generate a random species
fn generate_species(rng: &mut impl Rng) -> LSystem {
    let angles = [15.0, 20.0, 22.5, 25.0, 25.7, 30.0, 35.0, 45.0];
    let angle = angles[rng.gen_range(0..angles.len())];

    let axioms = ["X", "F", "FX", "FFX"];
    let axiom = axioms[rng.gen_range(0..axioms.len())];

    let mut system = LSystem::new("Random Species", axiom, angle);

    // Generate random rules
    let rule_patterns = [
        "F[+X][-X]",
        "F[-X]F[+X]X",
        "F[+X]F[-X]+X",
        "FF+[+F-F-F]-[-F+F+F]",
        "F+[[X]-X]-F[-FX]+X",
        "F[++X][+X][X][-X][--X]",
        "FF[-F++F][+F--F]",
        "F[-X][+X]FX",
        "F-[[X]+X]+F[+FX]-X",
    ];

    let x_rule = rule_patterns[rng.gen_range(0..rule_patterns.len())];
    system = system.rule('X', x_rule);

    if rng.gen_bool(0.7) {
        system = system.rule('F', "FF");
    }

    system = system.length_factor(0.4 + rng.gen::<f64>() * 0.3);
    system = system.width_factor(0.5 + rng.gen::<f64>() * 0.4);

    // Random color (nature-inspired)
    let colors = [
        [34, 139, 34],   // Forest green
        [0, 100, 0],     // Dark green
        [85, 107, 47],   // Olive
        [101, 67, 33],   // Brown
        [139, 69, 19],   // Saddle brown
        [34, 100, 34],   // Dark forest
        [107, 142, 35],  // Olive drab
        [154, 205, 50],  // Yellow green
        [124, 252, 0],   // Lawn green
        [0, 128, 128],   // Teal
    ];
    let color = colors[rng.gen_range(0..colors.len())];
    system = system.color(color[0], color[1], color[2]);

    system
}

fn parse_color(hex: &str) -> Option<[u8; 3]> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}

fn print_preset_list() {
    let presets = [
        ("binary-tree", "Simple symmetric binary branching tree"),
        ("stochastic-tree", "Tree with random branching variations"),
        ("pine", "Tall coniferous pine tree"),
        ("willow", "Weeping willow with drooping branches"),
        ("oak", "Sturdy oak tree with irregular branching"),
        ("fern", "Classic fern frond pattern"),
        ("barnsley-fern", "Barnsley's famous fern fractal"),
        ("bush", "Dense shrub with many branches"),
        ("flower-bush", "Flowering ornamental bush"),
        ("seaweed", "Underwater kelp/seaweed"),
        ("dragon", "Dragon curve fractal (mathematical)"),
        ("koch", "Koch snowflake fractal"),
        ("sierpinski", "Sierpinski triangle"),
        ("hilbert", "Hilbert space-filling curve"),
        ("penrose", "Penrose tiling pattern element"),
        ("spiral", "Phyllotactic spiral (sunflower pattern)"),
        ("coral", "Branching coral reef structure"),
        ("grass", "Tuft of grass blades"),
        ("vine", "Climbing vine with tendrils"),
        ("bonsai", "Miniature sculpted tree"),
    ];

    println!("\nAvailable Presets:\n");
    println!("{:<20} {}", "NAME", "DESCRIPTION");
    println!("{}", "-".repeat(60));

    for (name, desc) in presets {
        println!("{:<20} {}", name, desc);
    }

    println!("\nUsage: arbor grow <preset> [options]");
}

fn explain_symbols() {
    println!("\nL-System Symbol Reference:\n");
    println!("{:<10} {}", "SYMBOL", "MEANING");
    println!("{}", "-".repeat(50));
    println!("{:<10} {}", "F", "Move forward and draw a line");
    println!("{:<10} {}", "f", "Move forward without drawing");
    println!("{:<10} {}", "+", "Turn right by the angle");
    println!("{:<10} {}", "-", "Turn left by the angle");
    println!("{:<10} {}", "[", "Save current position and angle (push)");
    println!("{:<10} {}", "]", "Restore saved position and angle (pop)");
    println!("{:<10} {}", "|", "Turn around (180 degrees)");
    println!("{:<10} {}", "X, Y, A, B", "Variables for rule substitution");

    println!("\n\nExample L-Systems:\n");
    println!("Binary Tree:");
    println!("  Axiom: X");
    println!("  Rules: X -> F[+X][-X], F -> FF");
    println!("  Angle: 45 degrees");
    println!("  This creates a symmetric branching tree.\n");

    println!("Koch Snowflake:");
    println!("  Axiom: F++F++F");
    println!("  Rules: F -> F-F++F-F");
    println!("  Angle: 60 degrees");
    println!("  Creates the famous fractal snowflake.\n");

    println!("Custom Usage:");
    println!("  arbor custom --axiom \"X\" --rules \"X=F[+X][-X],F=FF\" --angle 45");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Grow {
            preset,
            iterations,
            output,
            width,
            height,
            seed,
            ascii,
            color,
        } => {
            let mut rng = match seed {
                Some(s) => StdRng::seed_from_u64(s),
                None => StdRng::from_entropy(),
            };

            let mut lsystem = get_preset(preset);

            if let Some(hex) = color {
                if let Some(c) = parse_color(&hex) {
                    lsystem.color = c;
                }
            }

            println!("Growing {}...", lsystem.name);
            println!("  Iterations: {}", iterations);
            println!("  Angle: {:.1} degrees", lsystem.angle * 180.0 / PI);

            let commands = lsystem.generate(iterations, &mut rng);
            println!("  String length: {} characters", commands.len());

            let segments = interpret(&lsystem, &commands, iterations);
            println!("  Segments: {}", segments.len());

            if ascii {
                println!("\nASCII Preview:\n");
                let ascii_art = render_ascii(&segments, 80, 40);
                println!("{}", ascii_art);
            }

            let img = render(&segments, width, height, lsystem.color, [255, 255, 255]);
            img.save(&output)?;
            println!("\nSaved to {}", output);
        }

        Commands::Animate {
            preset,
            iterations,
            output,
            size,
            seed,
            delay,
        } => {
            let mut rng = match seed {
                Some(s) => StdRng::seed_from_u64(s),
                None => StdRng::from_entropy(),
            };

            let lsystem = get_preset(preset);
            create_animation(&lsystem, iterations, size, &output, delay, &mut rng)?;
        }

        Commands::Custom {
            axiom,
            rules,
            angle,
            iterations,
            output,
            width,
            height,
        } => {
            let mut lsystem = LSystem::new("Custom", &axiom, angle);

            for rule in rules.split(',') {
                let parts: Vec<&str> = rule.split('=').collect();
                if parts.len() == 2 {
                    let from = parts[0].trim().chars().next().unwrap_or('X');
                    let to = parts[1].trim();
                    lsystem = lsystem.rule(from, to);
                }
            }

            let mut rng = StdRng::from_entropy();
            println!("Generating custom L-system...");

            let commands = lsystem.generate(iterations, &mut rng);
            println!("  String length: {} characters", commands.len());

            let segments = interpret(&lsystem, &commands, iterations);
            println!("  Segments: {}", segments.len());

            let img = render(&segments, width, height, lsystem.color, [255, 255, 255]);
            img.save(&output)?;
            println!("Saved to {}", output);
        }

        Commands::Species {
            seed,
            iterations,
            output,
            size,
        } => {
            let mut rng = match seed {
                Some(s) => StdRng::seed_from_u64(s),
                None => StdRng::from_entropy(),
            };

            let lsystem = generate_species(&mut rng);
            println!("Generated random species:");
            println!("  Axiom: {}", lsystem.axiom);
            println!("  Angle: {:.1} degrees", lsystem.angle * 180.0 / PI);
            println!("  Length factor: {:.2}", lsystem.length_factor);

            let commands = lsystem.generate(iterations, &mut rng);
            println!("  String length: {} characters", commands.len());

            let segments = interpret(&lsystem, &commands, iterations);
            println!("  Segments: {}", segments.len());

            let img = render(&segments, size, size, lsystem.color, [255, 255, 255]);
            img.save(&output)?;
            println!("Saved to {}", output);
        }

        Commands::List => {
            print_preset_list();
        }

        Commands::Explain => {
            explain_symbols();
        }
    }

    Ok(())
}
