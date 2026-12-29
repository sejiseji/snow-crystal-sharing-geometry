extends Node3D
const GROUPS := [
 ["Thin plate", ["thin-0060","thin-0120","thin-0180","thin-0240","thin-0300"]],
 ["Layered branch", ["low-0100","low-0200","low-0300","low-0400","low-0500"]],
 ["Column", ["needle-0160"]],
 ["Local change", ["local-0180"]],
 ["Plate to column", ["reverse-0180"]],
 ["Closed", ["closed-0080"]],
 ["Supply", ["open-0080"]],
 ["Drain", ["drain-0080"]],
 ["Small oracle", ["oracle-0060"]],
 ["Fern styles", ["fern-a-0420","fern-b-0420","fern-c-0420","fern-d-0600","fern-e-0320","fern-f-0420"]],
 ["Fern growth", ["fern-d-0120","fern-d-0240","fern-d-0360","fern-d-0480","fern-d-0600"]],
]
var crystal:MeshInstance3D
var camera:Camera3D
var material:StandardMaterial3D
var field:MultiMeshInstance3D
var manifest:Dictionary={}
var status:Label
var stage_label:Label
var stage_slider:HSlider
var play_button:Button
var field_button:Button
var group_buttons:Array[Button]=[]
var angle:=0.15
var elevation:=0.92
var distance:=10.8
var chosen:=10
var stage:=0
var dragging:=false
var playing:=false
var elapsed:=0.0
var group_scale:=1.0
var group_center:=Vector3.ZERO
var field_on:=false
var names:Array=[]
func _ready():
 var rows=JSON.parse_string(FileAccess.get_file_as_string("res://mesh-report.json"))
 assert(rows is Array)
 for row in rows:
  assert(row.accepted)
  manifest[row.name]=row
 for group in GROUPS:
  for name in group[1]:
   assert(manifest.has(name) and ResourceLoader.exists("res://models/%s.obj"%name))
 var we:=WorldEnvironment.new()
 var env:=Environment.new()
 env.background_mode=Environment.BG_COLOR
 env.background_color=Color("#121d2d")
 env.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
 env.ambient_light_color=Color("#c2dafa")
 env.ambient_light_energy=0.68
 we.environment=env
 add_child(we)
 var key:=DirectionalLight3D.new()
 key.rotation_degrees=Vector3(-55,-30,0)
 key.light_color=Color("#cbe9ff")
 key.light_energy=1.1
 add_child(key)
 var fill:=DirectionalLight3D.new()
 fill.rotation_degrees=Vector3(-22,145,0)
 fill.light_color=Color("#87baff")
 fill.light_energy=0.45
 add_child(fill)
 crystal=MeshInstance3D.new()
 add_child(crystal)
 material=StandardMaterial3D.new()
 material.albedo_color=Color("#b3d8ed")
 material.metallic=0.18
 material.roughness=0.38
 material.cull_mode=BaseMaterial3D.CULL_BACK
 crystal.material_override=material
 field=MultiMeshInstance3D.new()
 field.material_override=material
 field.visible=false
 add_child(field)
 camera=Camera3D.new()
 add_child(camera)
 camera.fov=45
 camera.current=true
 var layer:=CanvasLayer.new()
 add_child(layer)
 var anchor:=Control.new()
 layer.add_child(anchor)
 anchor.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
 anchor.mouse_filter=Control.MOUSE_FILTER_IGNORE
 var title:=Label.new()
 title.text="Snow Crystal Sharing Geometry  •  v1.0"
 title.position=Vector2(30,22)
 title.add_theme_font_size_override("font_size",25)
 anchor.add_child(title)
 status=Label.new()
 status.position=Vector2(32,59)
 status.add_theme_font_size_override("font_size",16)
 status.modulate=Color("#adc7dd")
 anchor.add_child(status)
 var bar:=HBoxContainer.new()
 anchor.add_child(bar)
 bar.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
 bar.offset_left=30;bar.offset_right=-30;bar.offset_top=-94;bar.offset_bottom=-56
 for i in GROUPS.size():
  var b:=Button.new()
  b.text=GROUPS[i][0]
  b.toggle_mode=true
  b.pressed.connect(func():select_group(i))
  bar.add_child(b)
  group_buttons.append(b)
 var controls:=HBoxContainer.new()
 anchor.add_child(controls)
 controls.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE)
 controls.offset_left=30;controls.offset_right=-30;controls.offset_top=-47;controls.offset_bottom=-12
 play_button=Button.new()
 play_button.text="Play growth"
 play_button.pressed.connect(toggle_play)
 controls.add_child(play_button)
 stage_label=Label.new()
 stage_label.custom_minimum_size.x=110
 controls.add_child(stage_label)
 stage_slider=HSlider.new()
 stage_slider.min_value=0
 stage_slider.step=1
 stage_slider.custom_minimum_size.x=245
 stage_slider.size_flags_horizontal=Control.SIZE_EXPAND_FILL
 stage_slider.value_changed.connect(func(v):playing=false;play_button.text="Play growth";set_stage(int(v)))
 controls.add_child(stage_slider)
 var top:=Button.new()
 top.text="Top / Angle"
 top.pressed.connect(func():elevation=0.6 if elevation>1.4 else 1.56;update_camera())
 controls.add_child(top)
 field_button=Button.new()
 field_button.text="64 instances"
 field_button.toggle_mode=true
 field_button.pressed.connect(func():set_field(field_button.button_pressed))
 controls.add_child(field_button)
 var help:=Label.new()
 help.text="Drag to orbit · wheel to zoom"
 help.modulate=Color("#adc7dd")
 controls.add_child(help)
 select_group(chosen)
func select_group(i:int):
 assert(i>=0 and i<GROUPS.size())
 chosen=i
 playing=false
 play_button.text="Play growth"
 for j in group_buttons.size():group_buttons[j].set_pressed_no_signal(j==i)
 names=GROUPS[i][1]
 var final_mesh:=load("res://models/%s.obj"%names.back()) as Mesh
 assert(final_mesh!=null)
 var box:=final_mesh.get_aabb()
 if chosen==9:
  for name in names:
   var variant:=load("res://models/%s.obj"%name) as Mesh
   box=box.merge(variant.get_aabb())
 group_scale=5.8/maxf(maxf(box.size.x,box.size.z),box.size.y)
 group_center=box.get_center()
 stage_slider.max_value=names.size()-1
 stage_slider.editable=names.size()>1
 play_button.disabled=names.size()<2 or chosen==9
 set_stage(names.size()-1)
 update_camera()
func set_stage(i:int):
 assert(i>=0 and i<names.size())
 stage=i
 var name:String=names[i]
 var m:=load("res://models/%s.obj"%name) as Mesh
 assert(m!=null)
 crystal.mesh=m
 crystal.scale=Vector3.ONE*group_scale
 crystal.position=-group_center*group_scale
 stage_slider.set_value_no_signal(i)
 stage_label.text="Style %s"%name.get_slice("-",1).to_upper() if chosen==9 else "Step %d"%int(name.get_slice("-",2 if chosen==10 else 1))
 var row:Dictionary=manifest[name]
 status.text="%s  |  %d cells · %d triangles   |   Finite model, not calibrated ice physics"%[GROUPS[chosen][0],row.solid,row.triangles]
 if field_on:update_field()
func toggle_play():
 if names.size()<2 or chosen==9:return
 playing=not playing
 elapsed=0.0
 if playing and stage==names.size()-1:set_stage(0)
 play_button.text="Pause" if playing else "Play growth"
func _process(delta):
 if playing:
  elapsed+=delta
  if elapsed>=0.7:
   elapsed=0.0
   if stage<names.size()-1:set_stage(stage+1)
   else:playing=false;play_button.text="Play growth"
func update_field():
 var mm:=MultiMesh.new()
 mm.transform_format=MultiMesh.TRANSFORM_3D
 mm.mesh=crystal.mesh
 mm.instance_count=64
 for i in 64:
  var a:=float(i)*0.618
  var basis:=Basis(Vector3.UP,a).scaled(Vector3.ONE*group_scale*0.115)
  var position:=Vector3((i%8-3.5)*0.98,0,(i/8-3.5)*0.98)-basis*group_center
  mm.set_instance_transform(i,Transform3D(basis,position))
 field.multimesh=mm
 status.text+="  |  64 shared-mesh instances"
func set_field(on:bool):
 field_on=on
 field_button.set_pressed_no_signal(on)
 crystal.visible=not on
 field.visible=on
 distance=15.8 if on else 10.8
 set_stage(stage)
 update_camera()
func update_camera():
 if camera==null:return
 camera.position=Vector3(cos(elevation)*sin(angle),sin(elevation),cos(elevation)*cos(angle))*distance
 camera.look_at(Vector3.ZERO,Vector3.UP)
func _unhandled_input(event):
 if event is InputEventMouseButton:
  if event.button_index==MOUSE_BUTTON_LEFT:dragging=event.pressed
  elif event.pressed and event.button_index==MOUSE_BUTTON_WHEEL_UP:distance=maxf(3.0,distance*.92);update_camera()
  elif event.pressed and event.button_index==MOUSE_BUTTON_WHEEL_DOWN:distance=minf(25.0,distance/.92);update_camera()
 elif event is InputEventMouseMotion and dragging:
  angle-=event.relative.x*.009
  elevation=clampf(elevation+event.relative.y*.009,.1,1.56)
  update_camera()
