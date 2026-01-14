mod camera;
mod cli;
mod material;
mod objects;
mod ppm;
mod ray;
mod scene;
mod vec3;

use clap::Parser;
use cli::Args;

fn main() {
    let args = Args::parse();

    let (scene, camera) = scene::build_scene(
        args.scene,
        args.width,
        args.height,
        args.reflect,
        args.texture,
    );

    let image = scene::render(&scene, &camera, args.width, args.height, args.depth, args.reflect);

    ppm::write_ppm_to_stdout(args.width, args.height, &image);
}
