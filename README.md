# RT — Ray Tracer

![RT](/images/rt-readme.png)

A basic ray tracer written in **Rust** that renders 3D scenes into **P3 PPM** images using the **ray tracing** technique.

The program outputs the rendered image to **stdout**, which allows easy redirection to a `.ppm` file.

This project satisfies the RT audit requirements by providing:
- Multiple geometric objects
- Camera movement
- Lighting with shadows
- Configurable resolution
- Four predefined scenes for evaluation

---

## ✨ Features

- Ray tracing rendering (no rasterization)
- Supported objects:
  - Sphere
  - Cube
  - Cylinder
  - Flat plane
- Lighting:
  - Ambient lighting
  - Diffuse (Lambert) lighting
  - Shadows (shadow rays)
- Optional reflection (bonus)
- Texture support:
  - Solid color
  - Checker texture
- Camera movement
- Configurable image resolution
- Outputs **P3 PPM** images

---

## 🗂 Project Structure

```
src/
 ├── cli.rs        # Command-line argument parsing
 ├── scene.rs      # Scene definitions and shading logic
 ├── objects.rs    # Geometric objects and ray intersections
 ├── material.rs   # Materials and textures
 ├── ray.rs        # Ray structure and reflection logic
 ├── camera.rs     # Camera and view setup
 ├── vec3.rs       # 3D vector math
 └── main.rs       # Program entry point
```

---

## 🛠 Build

Compile the project:

```sh
cargo build
```

---

## ▶️ Run (basic)

Render the default scene and redirect output to a PPM file:

```sh
cargo run --quiet > output.ppm
```

View the image using:

```sh
display output.ppm
```

(or `eog`, `feh`, `gimp`, etc.)

---

## 🎬 Scenes (Audit Requirement)

Scenes are selected using a numeric identifier via the `--scene` option.

| Scene | Description |
|------:|------------|
| 1 | Sphere only |
| 2 | Flat plane + cube (lower brightness) |
| 3 | One of each object (sphere, cube, cylinder, plane) |
| 4 | Same as scene 3, but rendered from a different camera position |

Example:

```sh
cargo run --quiet -- --scene 1 > scene1.ppm
```

---

## 📐 Resolution

The output resolution can be changed using command-line options:

```sh
cargo run --quiet -- --scene 3 --width 400 --height 300 > small.ppm
```

---

## 💡 Lighting Model

The ray tracer uses a simple lighting model:

- Ambient lighting: constant base illumination
- Diffuse lighting: Lambertian shading (`N · L`)
- Shadows: shadow rays are cast toward the light source
- Reflection (bonus): recursive ray reflection with depth limiting

Material properties control how objects react to light.

---

## 📄 Output Format

Images are written in **P3 PPM** format:

```
P3
WIDTH HEIGHT
255
R G B
...
```

Each pixel is represented by its RGB values.

---

## 🧪 Audit Helper Script

An `audit.sh` script is provided to automatically:
- Build the project
- Render all required scenes
- Generate `.ppm` files for inspection

Run:

```sh
./audit.sh
```

---

## ✅ Audit Notes

- All four required scenes are provided
- Camera movement is demonstrated in scene 4
- Shadows are visible in all scenes
- Resolution is configurable
- Output conforms to PPM specifications

---

## 📜 License

Educational project.
