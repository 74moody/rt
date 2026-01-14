#!/bin/sh

set -e

echo "=============================="
echo " RT PROJECT AUDIT SCRIPT"
echo "=============================="
echo

echo "[1/9] Building project..."
cargo build
echo "OK"
echo

echo "[2/9] Rendering Scene 1 (Sphere)..."
cargo run --quiet -- --scene 1 > scene1_sphere.ppm
echo "OK -> scene1_sphere.ppm"
echo

echo "[3/9] Rendering Scene 2 (Plane + Cube, lower brightness)..."
cargo run --quiet -- --scene 2 > scene2_cube_plane.ppm
echo "OK -> scene2_cube_plane.ppm"
echo

echo "[4/9] Rendering Scene 3 (All objects)..."
cargo run --quiet -- --scene 3 > scene3_all_objects.ppm
echo "OK -> scene3_all_objects.ppm"
echo

echo "[5/9] Rendering Scene 4 (All objects, different camera)..."
cargo run --quiet -- --scene 4 > scene4_camera.ppm
echo "OK -> scene4_camera.ppm"
echo

echo "[6/9] Checking PPM headers..."
for f in scene*.ppm; do
    echo "Header of $f:"
    head -n 3 "$f"
    echo
done

echo "[7/9] Testing resolution flexibility (400x300)..."
cargo run --quiet -- --scene 3 --width 400 --height 300 > small_400x300.ppm
echo "OK -> small_400x300.ppm"
echo

echo "[8/9] (Optional) Reflection bonus test..."
cargo run --quiet -- --scene 3 --reflect > reflect.ppm || echo "Reflection flag not supported (OK if not claimed)"
echo

echo "[9/9] Audit script finished."
echo
echo "You can now manually view images, e.g.:"
echo "  display scene1_sphere.ppm"
echo "  display scene3_all_objects.ppm"
echo
echo "=============================="
echo " AUDIT COMPLETE"
echo "=============================="
