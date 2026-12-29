extends Node3D
const Factory=preload("res://CrystalMesh.gd")
const COLORS=[Color("#70b8cf"),Color("#a794c8"),Color("#d9bb86")]
var mats:Array[StandardMaterial3D]=[]
var nodes:Array[MeshInstance3D]=[]
var frames:Array=[]
var cache:Dictionary={}
var preset:="single"
var index:=0
var coarse:=false
var color_mode:=true
var palette_phase:=0
var count:=1
var playing:=false
var elapsed:=0.0
var status:Label
var error:Label
var seek:HSlider
var camera:Camera3D
var elevation:=1.54
var global_box:AABB
var play_button:Button
var color_button:Button
var lod_button:Button
var instance_button:Button
var single_button:Button
var multi_button:Button
var layered_button:Button
var prev_button:Button
var next_button:Button
var shift_button:Button
var view_button:Button
func _ready():
 var we:=WorldEnvironment.new();var e:=Environment.new();e.background_mode=Environment.BG_COLOR;e.background_color=Color("#121d2a");e.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR;e.ambient_light_color=Color("#e1efff");e.ambient_light_energy=.72;we.environment=e;add_child(we)
 var dl:=DirectionalLight3D.new();dl.rotation_degrees=Vector3(-50,-28,0);dl.light_energy=1.05;add_child(dl)
 dl=DirectionalLight3D.new();dl.rotation_degrees=Vector3(-30,145,0);dl.light_energy=.3;add_child(dl)
 for i in 3:
  var m:=StandardMaterial3D.new();m.roughness=.5;m.metallic=.02;m.cull_mode=BaseMaterial3D.CULL_BACK;mats.append(m)
 update_colors()
 for i in 16:
  var n:=MeshInstance3D.new();add_child(n);n.visible=false;nodes.append(n)
 camera=Camera3D.new();camera.current=true;camera.fov=42;add_child(camera);update_camera()
 var canvas:=CanvasLayer.new();add_child(canvas)
 var title:=Label.new();title.text="Snow Crystal Sharing Geometry 2.0";title.position=Vector2(24,16);title.add_theme_font_size_override("font_size",24);canvas.add_child(title)
 status=Label.new();status.position=Vector2(24,54);status.add_theme_font_size_override("font_size",18);status.modulate=Color("#bad1e4");canvas.add_child(status)
 error=Label.new();error.position=Vector2(24,87);error.modulate=Color("#ffbd9d");canvas.add_child(error)
 var row:=HBoxContainer.new();row.position=Vector2(24,700);canvas.add_child(row)
 single_button=button(row,"Single crystal",func():generate("single"))
 multi_button=button(row,"Shared vapor ×4",func():generate("multi"))
 layered_button=button(row,"Layered",func():generate("layered"))
 prev_button=button(row,"Previous",func():show_frame(index-1))
 next_button=button(row,"Next",func():show_frame(index+1))
 play_button=button(row,"Play",toggle_play)
 lod_button=button(row,"LOD: full",toggle_lod)
 color_button=button(row,"Color: 3",toggle_color)
 shift_button=button(row,"Phase +1",shift_phase)
 instance_button=button(row,"Instances: 1",cycle_instances)
 view_button=button(row,"Top / angle",func():elevation=.80 if elevation>1.4 else 1.54;update_camera())
 seek=HSlider.new();seek.position=Vector2(24,750);seek.size=Vector2(1225,26);seek.min_value=0;seek.step=1;seek.value_changed.connect(func(v):show_frame(int(v)));canvas.add_child(seek)
 generate("single")
func button(row:HBoxContainer,label:String,action:Callable)->Button:
 var b:=Button.new();b.text=label;b.pressed.connect(action);row.add_child(b);return b
func generate(name:String):
 playing=false;play_button.text="Play"
 var exe:=OS.get_environment("SCSG_RUNTIME")
 if exe.is_empty():exe=ProjectSettings.globalize_path("res://../target/release/scsg_runtime"+(".exe" if OS.get_name()=="Windows" else ""))
 var out:=ProjectSettings.globalize_path("user://scsg-"+name+".json")
 var output:Array=[]
 var start=Time.get_ticks_msec()
 var rc:=OS.execute(exe,PackedStringArray([name,out]),output,true,false)
 if rc!=0:
  error.text="Rust generation refused / unavailable. Build cargo --release first. Code "+str(rc)
  push_warning(error.text+str(output));return
 var parsed=JSON.parse_string(FileAccess.get_file_as_string(out))
 if not parsed is Dictionary or parsed.get("version")!=2 or parsed.get("preset")!=name or not parsed.get("frames") is Array or parsed.frames.is_empty():
  error.text="Invalid runtime output.";return
 preset=name;frames=parsed.frames;cache.clear();index=0;error.text=""
 if not parsed.get("rejected_ticks",[]).is_empty():error.text="Mesh refused at step(s) "+str(parsed.rejected_ticks)+" — excluded from playback"
 var first:=true
 for f in frames:
  for v in f.full.vertices:
   var p:=Vector3(v[0]*.5,v[2]*.225,-v[1]*sqrt(3.0)/6.0)
   if first:global_box=AABB(p,Vector3.ZERO);first=false
   else:global_box=global_box.expand(p)
 seek.max_value=frames.size()-1
 show_frame(0)
 print("RUNTIME PASS ",name," frames=",frames.size()," generate_ms=",Time.get_ticks_msec()-start)
func show_frame(i:int):
 if frames.is_empty():return
 index=clampi(i,0,frames.size()-1);seek.set_value_no_signal(index)
 var data:Dictionary=frames[index]
 var key:="coarse" if coarse else "full"
 var k:=str(index)+":"+key
 if not cache.has(k):cache[k]=Factory.create(data[key],mats)
 var mesh:ArrayMesh=cache[k]
 var side:=int(ceil(sqrt(float(count))))
 var factor:=7.8/maxf(1,maxf(global_box.size.y,maxf(global_box.size.x,global_box.size.z)))/float(side)
 var gap:=8.2/float(side)
 for j in nodes.size():
  var n:=nodes[j];n.mesh=mesh if j<count else null;n.visible=j<count
  if j<count:
   n.scale=Vector3.ONE*factor
   n.position=Vector3((j%side-(side-1)*.5)*gap,0,(int(j/side)-(side-1)*.5)*gap)-global_box.get_center()*factor
 status.text="%s · step %d · %s · %s   |   %d cells · %d triangles · LOD bound %d · %d shared instances"%[preset.capitalize(),data.tick,data.phase,data.mode,data[key].cells,data[key].triangles.size(),data.lod_bound if coarse else 0,count]
func toggle_play():
 playing=not playing;play_button.text="Pause" if playing else "Play";elapsed=0
func toggle_lod():
 coarse=not coarse;lod_button.text="LOD: coarse" if coarse else "LOD: full";show_frame(index)
func toggle_color():
 color_mode=not color_mode;color_button.text="Color: 3" if color_mode else "Color: ice";update_colors()
func shift_phase():
 palette_phase=(palette_phase+1)%3;update_colors()
func update_colors():
 for i in 3:mats[i].albedo_color=COLORS[(i+palette_phase)%3] if color_mode else Color("#c5e8fa")
func cycle_instances():
 count=4 if count==1 else 16 if count==4 else 1
 instance_button.text="Instances: "+str(count);show_frame(index)
func update_camera():
 camera.position=Vector3(0,sin(elevation),cos(elevation))*15.5;camera.look_at(Vector3.ZERO,Vector3.UP)
func _process(dt):
 if playing and not frames.is_empty():
  elapsed+=dt
  if elapsed>.55:
   elapsed=0;show_frame((index+1)%frames.size())
