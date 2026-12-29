extends RefCounted
## Instantiate only Rust-validated local output. Mesh cache/materials are external to physics.
static func create(data:Dictionary,materials:Array[StandardMaterial3D])->ArrayMesh:
 var mesh:=ArrayMesh.new()
 var positions:=PackedVector3Array()
 for v in data.vertices:positions.append(Vector3(v[0]*.5,v[2]*.225,-v[1]*sqrt(3.0)/6.0))
 for label in 3:
  var vv:=PackedVector3Array();var nn:=PackedVector3Array()
  for tri in data.triangles:
   if int(tri[3])!=label:continue
   var a:Vector3=positions[int(tri[0])];var b:Vector3=positions[int(tri[1])];var c:Vector3=positions[int(tri[2])]
   var norm:Vector3=(b-a).cross(c-a).normalized()
   # Godot front faces are clockwise; exported integer triangles are CCW outward.
   vv.append(a);vv.append(c);vv.append(b);nn.append(norm);nn.append(norm);nn.append(norm)
  if vv.is_empty():continue
  var arr:=[];arr.resize(Mesh.ARRAY_MAX);arr[Mesh.ARRAY_VERTEX]=vv;arr[Mesh.ARRAY_NORMAL]=nn
  mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES,arr);mesh.surface_set_material(mesh.get_surface_count()-1,materials[label])
 return mesh
