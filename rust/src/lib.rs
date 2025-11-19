use godot::prelude::*;
struct GodotRustThreadingMeshIssue;

#[gdextension]
unsafe impl ExtensionLibrary for GodotRustThreadingMeshIssue {}

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct CubeGenerator {
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for CubeGenerator {
    fn init(base: Base<Node3D>) -> Self {
        Self { base }
    }

    fn ready(&mut self) {
        godot_print!("CubeGenerator is ready!");
    }
}

#[godot_api]
impl CubeGenerator {}
