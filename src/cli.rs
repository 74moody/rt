use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "rt",
    about = "Basic ray tracer that outputs P3 PPM to stdout",
    long_about = "Run e.g.:\n  cargo run -- --scene 1 > out.ppm\n\nUse --width/--height to speed up rendering while testing."
)]
pub struct Args {
    /// Which audit scene to render: 1..4
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=4))]
    pub scene: u32,

    /// Output width in pixels
    #[arg(long, default_value_t = 800)]
    pub width: u32,

    /// Output height in pixels
    #[arg(long, default_value_t = 600)]
    pub height: u32,

    /// Enable reflection (bonus). Also requires --depth > 0 to be visible.
    #[arg(long, default_value_t = false)]
    pub reflect: bool,

    /// Max recursion depth for reflection rays (bonus)
    #[arg(long, default_value_t = 2)]
    pub depth: u32,

    /// Enable checkerboard texture on the plane (bonus)
    #[arg(long, default_value_t = false)]
    pub texture: bool,
}
