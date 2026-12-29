extends Node3D
const SHAPES:=["fern","branch"]
const MODES:=["base","lattice","epoch","phase1"]
const PALETTE:=[Color(0.32,0.72,0.88),Color(0.97,0.76,0.41),Color(0.66,0.49,0.88)]
const LABELS:=["Original","Neighbor 3-color","Growth epochs","Shared phase +1"]
var shape:=0
var mode:=1
var crystal:MeshInstance3D
var camera:Camera3D
var base_material:StandardMaterial3D
var status:Label
var ui:CanvasLayer
var shape_buttons:Array[Button]=[]
var mode_buttons:Array[Button]=[]
var angle:=0.13
var elevation:=1.40
var distance:=10.0
var dragging:=false
func _ready():
 var w:=WorldEnvironment.new();var e:=Environment.new()
 e.background_mode=Environment.BG_COLOR;e.background_color=Color("#141e2d")
 e.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR;e.ambient_light_color=Color("#e4ecff");e.ambient_light_energy=0.76
 w.environment=e;add_child(w)
 var key:=DirectionalLight3D.new();key.rotation_degrees=Vector3(-55,-28,0);key.light_energy=1.05;add_child(key)
 var fill:=DirectionalLight3D.new();fill.rotation_degrees=Vector3(-25,145,0);fill.light_color=Color("#b9d7ff");fill.light_energy=0.42;add_child(fill)
 crystal=MeshInstance3D.new();add_child(crystal)
 base_material=StandardMaterial3D.new();base_material.albedo_color=Color("#b3d8ed");base_material.roughness=0.65;base_material.metallic=0.0;base_material.metallic_specular=0.1;base_material.cull_mode=BaseMaterial3D.CULL_BACK
 camera=Camera3D.new();camera.fov=45;camera.current=true;add_child(camera)
 ui=CanvasLayer.new();add_child(ui)
 var root:=Control.new();ui.add_child(root);root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT);root.mouse_filter=Control.MOUSE_FILTER_IGNORE
 var title:=Label.new();title.position=Vector2(28,20);title.text="Snow Crystal Sharing Geometry × Color Sharing Geometry";title.add_theme_font_size_override("font_size",24);root.add_child(title)
 status=Label.new();status.position=Vector2(30,57);status.modulate=Color("#aac3db");status.add_theme_font_size_override("font_size",16);root.add_child(status)
 var bar:=HBoxContainer.new();root.add_child(bar);bar.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE);bar.offset_left=30;bar.offset_right=-30;bar.offset_top=-56;bar.offset_bottom=-14
 for i in SHAPES.size():
  var b:=Button.new();b.text=SHAPES[i].capitalize();b.toggle_mode=true;b.pressed.connect(func():select(i,mode));bar.add_child(b);shape_buttons.append(b)
 for i in MODES.size():
  var b:=Button.new();b.text=LABELS[i];b.toggle_mode=true;b.pressed.connect(func():select(shape,i));bar.add_child(b);mode_buttons.append(b)
 var b:=Button.new();b.text="Top / Angle";b.pressed.connect(func():elevation=0.58 if elevation>1.1 else 1.50;update_camera());bar.add_child(b)
 select(shape,mode);update_camera()
func select(s:int,m:int):
 shape=s;mode=m
 for i in shape_buttons.size():shape_buttons[i].set_pressed_no_signal(i==s)
 for i in mode_buttons.size():mode_buttons[i].set_pressed_no_signal(i==m)
 var mesh:=load("res://models/%s-%s.obj"%[SHAPES[s],"lattice" if m==3 else MODES[m]]) as Mesh
 assert(mesh!=null)
 crystal.mesh=mesh
 for k in mesh.get_surface_count():crystal.set_surface_override_material(k,null)
 crystal.material_override=base_material if m==0 else null
 var colors:Dictionary={}
 for k in mesh.get_surface_count():
  if m!=0:
   var mat:=mesh.surface_get_material(k) as StandardMaterial3D
   assert(mat!=null)
   mat.cull_mode=BaseMaterial3D.CULL_BACK
   mat.roughness=0.65
   mat.metallic=0.0
   mat.metallic_specular=0.1
   colors[mat.albedo_color]=true
   if m==3:
    var label:=-1
    for i in PALETTE.size():
     if mat.albedo_color.is_equal_approx(PALETTE[i]):label=i
    assert(label>=0)
    var phased:=mat.duplicate() as StandardMaterial3D
    phased.albedo_color=PALETTE[(label+1)%3]
    crystal.set_surface_override_material(k,phased)
 if m!=0:assert(mesh.get_surface_count()==3 and colors.size()==3)
 var box:=mesh.get_aabb();var a:=5.8/maxf(maxf(box.size.x,box.size.z),box.size.y)
 crystal.scale=Vector3.ONE*a;crystal.position=-box.get_center()*a
 status.text="%s · %s  |  identical geometry · %d material surfaces"%[SHAPES[s].capitalize(),LABELS[m],mesh.get_surface_count()]
 print("MODEL ",SHAPES[s]," ",MODES[m]," surfaces=",mesh.get_surface_count()," colors=",colors.keys())
func update_camera():
 camera.position=Vector3(cos(elevation)*sin(angle),sin(elevation),cos(elevation)*cos(angle))*distance;camera.look_at(Vector3.ZERO,Vector3.UP)
func _unhandled_input(event):
 if event is InputEventMouseButton:
  if event.button_index==MOUSE_BUTTON_LEFT:dragging=event.pressed
  elif event.pressed and event.button_index==MOUSE_BUTTON_WHEEL_UP:distance=maxf(4,distance*.92);update_camera()
  elif event.pressed and event.button_index==MOUSE_BUTTON_WHEEL_DOWN:distance=minf(24,distance/.92);update_camera()
 elif event is InputEventMouseMotion and dragging:
  angle-=event.relative.x*.009;elevation=clampf(elevation+event.relative.y*.009,.1,1.56);update_camera()
