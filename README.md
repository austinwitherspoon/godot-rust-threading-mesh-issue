# Recreating an issue I had with mesh.create_trimesh_shape()
For some reason when using godot-rust, trying to do certain actions like `mesh.create_trimesh_shape()` from a thread will result in godot completely freezing. This doesn't happen on the main thread, and doesn't happen in GDScript.

To see the issue, first build the rust extension:
```bash
cd rust
cargo build
```

and then open the godot project and hit play on the main scene.

Pressing the 1 key on your keyboard will spawn a cube in the scene on the main thread. This works fine.
Pressing the 2 key will do the same thing from a thread via rust code. This will cause godot to completely freeze.
Pressing the 3 key will do the same thing from GDScript, which works fine.

The actual function being called is `rust\src\lib.rs:generate_cube()` in rust and `godot\cube_generator.gd:gdscript_generate_cube` in gdscript.