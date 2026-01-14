use crate::vec3::Vec3;
use std::io::{self, Write};

pub fn write_ppm_to_stdout(width: u32, height: u32, pixels: &[Vec3]) {
    let mut out = io::BufWriter::new(io::stdout());

    // Header (must be exactly these three lines)
    writeln!(out, "P3").unwrap();
    writeln!(out, "{} {}", width, height).unwrap();
    writeln!(out, "255").unwrap();

    // Body: one pixel per line: R G B
    for c in pixels {
        let r = to_u8(c.x);
        let g = to_u8(c.y);
        let b = to_u8(c.z);
        writeln!(out, "{} {} {}", r, g, b).unwrap();
    }
}

fn to_u8(x: f64) -> u8 {
    // Clamp + gamma (simple gamma=2.0 correction is optional; keep deterministic & simple)
    let v = x.clamp(0.0, 1.0);
    let scaled = (v * 255.0 + 0.5).floor();
    scaled.clamp(0.0, 255.0) as u8
}
