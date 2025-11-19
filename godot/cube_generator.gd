extends CubeGenerator

func gdscript_generate_cube():
	var x = randi() % 10 - 5
	var y = randi() % 10 - 5
	var z = randi() % 10 - 5

	var mesh = generate_cube_mesh(1.0)
	
	var mesh_instance = MeshInstance3D.new()
	mesh_instance.mesh = mesh
	
	var static_body = StaticBody3D.new()
	static_body.position = Vector3(x, y, z)
	static_body.add_child(mesh_instance)
	
	var collision_shape = CollisionShape3D.new()
	static_body.add_child(collision_shape)
	
	var shape = mesh.create_trimesh_shape()
	collision_shape.shape = shape
	
	call_deferred("add_child", static_body)
