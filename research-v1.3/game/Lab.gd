extends Node3D
const CASES:=["far","medium","close","closed"]
const TIMES:=[[120,240],[180,360],[150,300],[120,240]]
var stage:=1
var chosen:=2
var records:Dictionary={}
var left:MeshInstance3D
var right:MeshInstance3D
var camera:Camera3D
var status:Label
var left_label:Label
var right_label:Label
var elevation:=1.56
var angle:=0.0
var distance:=16.0
var buttons:Array[Button]=[]
var stage_button:Button
var top_button:Button
func _ready():
 var rows=JSON.parse_string(FileAccess.get_file_as_string("res://comparison.json"))
 for r in rows:records["%s-%04d"%[r.case,r.time]]=r
 var we:=WorldEnvironment.new();var e:=Environment.new()
 e.background_mode=Environment.BG_COLOR;e.background_color=Color("#141e2d");e.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR;e.ambient_light_color=Color("#dceeff");e.ambient_light_energy=0.75;we.environment=e;add_child(we)
 var light:=DirectionalLight3D.new();light.rotation_degrees=Vector3(-55,-28,0);light.light_energy=1.05;add_child(light)
 var fill:=DirectionalLight3D.new();fill.rotation_degrees=Vector3(-25,145,0);fill.light_energy=0.32;add_child(fill)
 left=MeshInstance3D.new();right=MeshInstance3D.new();add_child(left);add_child(right)
 camera=Camera3D.new();camera.current=true;camera.fov=45;add_child(camera)
 var layer:=CanvasLayer.new();add_child(layer);var root:=Control.new();layer.add_child(root);root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT);root.mouse_filter=Control.MOUSE_FILTER_IGNORE
 var title:=Label.new();title.position=Vector2(30,21);title.text="Snow Crystal Sharing Geometry • Environmental Composition";title.add_theme_font_size_override("font_size",24);root.add_child(title)
 status=Label.new();status.position=Vector2(32,56);status.modulate=Color("#b4cce1");status.add_theme_font_size_override("font_size",16);root.add_child(status)
 left_label=Label.new();left_label.position=Vector2(75,100);left_label.add_theme_font_size_override("font_size",21);root.add_child(left_label)
 right_label=Label.new();right_label.position=Vector2(700,100);right_label.add_theme_font_size_override("font_size",21);root.add_child(right_label)
 var bar:=HBoxContainer.new();root.add_child(bar);bar.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE);bar.offset_left=30;bar.offset_right=-30;bar.offset_top=-52;bar.offset_bottom=-13
 for i in CASES.size():
  var b:=Button.new();b.text=CASES[i].capitalize();b.toggle_mode=true;b.pressed.connect(func():select(i,stage));bar.add_child(b);buttons.append(b)
 stage_button=Button.new();stage_button.text="Mid / Final";stage_button.pressed.connect(func():select(chosen,1-stage));bar.add_child(stage_button)
 top_button=Button.new();top_button.text="Top / Angle";top_button.pressed.connect(func():elevation=0.75 if elevation>1.4 else 1.56;update_camera());bar.add_child(top_button)
 var l:=Label.new();l.text="Blue: shared cells";l.modulate=Color("#9cdeff");bar.add_child(l)
 l=Label.new();l.text="  Gold: isolated only";l.modulate=Color("#ffbf63");bar.add_child(l)
 l=Label.new();l.text="  Pink: coupled only";l.modulate=Color("#ff97db");bar.add_child(l)
 select(chosen,stage);update_camera()
func select(c:int,t:int):
 chosen=c;stage=t
 for i in buttons.size():buttons[i].set_pressed_no_signal(i==c)
 var name:String=CASES[c];var time:int=TIMES[c][t];var rec:Dictionary=records["%s-%04d"%[name,time]]
 left.mesh=load("res://models/%s-independent-%04d-compare.obj"%[name,time]) as Mesh
 right.mesh=load("res://models/%s-actual-%04d-compare.obj"%[name,time]) as Mesh
 assert(left.mesh!=null and right.mesh!=null)
 for m in [left.mesh,right.mesh]:
  for k in m.get_surface_count():
   var mat:=m.surface_get_material(k) as StandardMaterial3D
   assert(mat!=null);mat.cull_mode=BaseMaterial3D.CULL_BACK;mat.roughness=0.62;mat.metallic=0;mat.metallic_specular=0.12
 # Scale is fixed across both sides AND mid/final of this scenario.
 var fa:=load("res://models/%s-actual-%04d-compare.obj"%[name,TIMES[c][1]]) as Mesh
 var fi:=load("res://models/%s-independent-%04d-compare.obj"%[name,TIMES[c][1]]) as Mesh
 var box:=fi.get_aabb().merge(fa.get_aabb())
 var factor:=5.35/maxf(maxf(box.size.x,box.size.z),box.size.y)
 var center:=box.get_center()
 left.scale=Vector3.ONE*factor;right.scale=Vector3.ONE*factor
 left.position=Vector3(-3.3,0,0)-center*factor;right.position=Vector3(3.3,0,0)-center*factor
 left_label.text="Independent union · %d cells"%rec.independent
 right_label.text="Shared vapor field · %d cells"%rec.actual
 status.text="%s  •  Step %d   |   Common %d · isolated-only %d · coupled-only %d"%[name.capitalize(),time,rec.common,rec.lost,rec.gained]
 print("MODEL ",name," t=",time," actual=",rec.actual," independent=",rec.independent," scale=",factor)
func update_camera():
 camera.position=Vector3(cos(elevation)*sin(angle),sin(elevation),cos(elevation)*cos(angle))*distance;camera.look_at(Vector3.ZERO,Vector3.UP)
