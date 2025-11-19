use godot::{
    classes::{
        ArrayMesh, CollisionShape3D, Input, MeshInstance3D, StaticBody3D, WorkerThreadPool,
        mesh::{ArrayType, PrimitiveType},
    },
    prelude::*,
};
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

    fn process(&mut self, _delta: f64) {
        let input = Input::singleton();
        // pressing the 1 key will do everything on the main thread
        if input.is_action_just_pressed("one") {
            godot_print!("Generating cube mesh on main thread...");
            self.generate_cube();
        }
        // pressing the 2 key will do everything on the godot threads
        if input.is_action_just_pressed("two") {
            godot_print!("Generating cube mesh on godot thread via rust...");
            WorkerThreadPool::singleton().add_task(&Callable::from_object_method(
                &self.to_gd(),
                "generate_cube",
            ));
        }

        if input.is_action_just_pressed("three") {
            godot_print!("Generating cube mesh on godot thread via GDScript method...");
            WorkerThreadPool::singleton().add_task(&Callable::from_object_method(
                &self.to_gd(),
                "gdscript_generate_cube",
            ));
        }
    }
}

#[godot_api]
impl CubeGenerator {
    #[func(virtual)]
    pub fn gdscript_generate_cube(&mut self) {
        godot_error!("Not implemented!");
    }

    #[func]
    pub fn generate_cube(&mut self) {
        let x = rand::random::<f32>() * 10.0 - 5.0;
        let y = rand::random::<f32>() * 10.0 - 5.0;
        let z = rand::random::<f32>() * 10.0 - 5.0;

        let mut static_body = StaticBody3D::new_alloc();
        static_body.set_position(Vector3::new(x, y, z));

        let mesh = self.generate_cube_mesh(1.0);

        let mut mesh_instance = MeshInstance3D::new_alloc();
        mesh_instance.set_mesh(&mesh);
        static_body.add_child(&mesh_instance);

        let mut collision_shape = CollisionShape3D::new_alloc();
        static_body.add_child(&collision_shape);

        // If you comment out these two lines, the freezing issue goes away
        let shape = mesh.create_trimesh_shape().unwrap();
        collision_shape.set_shape(&shape);

        let add_child_callable = Callable::from_object_method(&self.to_gd(), "add_child");
        add_child_callable.call_deferred(&[static_body.to_variant()]);
    }

    #[func]
    pub fn generate_cube_mesh(&self, size: f32) -> Gd<ArrayMesh> {
        let vertices = vec![
            Vector3::new(-size / 2.0, size / 2.0, -size / 2.0),
            Vector3::new(size / 2.0, size / 2.0, -size / 2.0),
            Vector3::new(size / 2.0, -size / 2.0, -size / 2.0),
            Vector3::new(-size / 2.0, -size / 2.0, -size / 2.0),
            Vector3::new(-size / 2.0, size / 2.0, size / 2.0),
            Vector3::new(size / 2.0, size / 2.0, size / 2.0),
            Vector3::new(size / 2.0, -size / 2.0, size / 2.0),
            Vector3::new(-size / 2.0, -size / 2.0, size / 2.0),
        ];

        let indices = vec![
            1, 0, 3, 1, 3, 2, // Back face
            4, 5, 6, 4, 6, 7, // Front face
            0, 4, 7, 0, 7, 3, // Left face
            5, 1, 2, 5, 2, 6, // Right face
            0, 1, 5, 0, 5, 4, // Top face
            3, 7, 6, 3, 6, 2, // Bottom face
        ];

        let mut arrays = VariantArray::new();
        arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        arrays.set(
            ArrayType::VERTEX.ord() as usize,
            &Variant::from(PackedVector3Array::from(vertices)),
        );
        arrays.set(
            ArrayType::INDEX.ord() as usize,
            &Variant::from(PackedInt32Array::from(indices)),
        );

        let mut array_mesh = ArrayMesh::new_gd();
        array_mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &arrays);
        array_mesh
    }
}
