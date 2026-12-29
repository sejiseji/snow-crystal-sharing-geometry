extends Node3D
const FRAMES=[480,490,500,520,640]
const LABELS=["Growth · 1,345 cells","Thaw · 565 cells","Thaw · 193 cells","Thaw · 19 cells","Regrowth · 3,199 cells"]
var object:MeshInstance3D
var camera:Camera3D
var status:Label
var models:Array[Mesh]=[]
var selected:=0
var angle:=1.54
func _ready():
 var env:=WorldEnvironment.new();var e:=Environment.new();e.background_mode=Environment.BG_COLOR;e.background_color=Color("#142030");e.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR;e.ambient_light_color=Color("#dceeff");e.ambient_light_energy=.78;env.environment=e;add_child(env)
 var l:=DirectionalLight3D.new();l.rotation_degrees=Vector3(-55,-28,0);l.light_energy=1.05;add_child(l)
 l=DirectionalLight3D.new();l.rotation_degrees=Vector3(-30,145,0);l.light_energy=.32;add_child(l)
 object=MeshInstance3D.new();add_child(object)
 var mat:=StandardMaterial3D.new();mat.albedo_color=Color("#b7ddf3");mat.roughness=.47;mat.metallic=.04;mat.cull_mode=BaseMaterial3D.CULL_BACK;object.material_override=mat
 for t in FRAMES:
  var m:=load("res://models/cycle-%04d.obj"%t) as Mesh
  assert(m!=null);models.append(m)
 var box:=models[0].get_aabb()
 for m in models:box=box.merge(m.get_aabb())
 var factor:=7.3/maxf(box.size.x,box.size.z)
 object.scale=Vector3.ONE*factor;object.position=-box.get_center()*factor
 camera=Camera3D.new();camera.current=true;camera.fov=42;add_child(camera);update_camera()
 var layer:=CanvasLayer.new();add_child(layer)
 status=Label.new();status.position=Vector2(26,22);status.add_theme_font_size_override("font_size",22);layer.add_child(status)
 var row:=HBoxContainer.new();row.position=Vector2(26,740);layer.add_child(row)
 for i in FRAMES.size():
  var b:=Button.new();b.text=LABELS[i];b.pressed.connect(func():choose(i));row.add_child(b)
 var b:=Button.new();b.text="Top / angle";b.pressed.connect(func():angle=.8 if angle>1.4 else 1.54;update_camera());row.add_child(b)
 choose(0)
func choose(i:int):
 selected=i;object.mesh=models[i];status.text="SCSG • "+LABELS[i]+"  |  step "+str(FRAMES[i])
func update_camera():
 camera.position=Vector3(0,sin(angle),cos(angle))*13;camera.look_at(Vector3.ZERO,Vector3.UP)
