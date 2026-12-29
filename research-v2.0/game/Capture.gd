extends SceneTree
func _initialize():call_deferred("run")
func tick(n:int=8):
 for i in n:
  await process_frame;RenderingServer.force_draw(false)
func save(vp:SubViewport,name:String):
 await tick()
 var im:=vp.get_texture().get_image();assert(not im.is_empty())
 var visible:=0
 for y in range(130,650,3):
  for x in range(80,1200,3):
   var p:=im.get_pixel(x,y)
   if p.r>.35 and p.g>.35 and p.b>.35:visible+=1
 assert(visible>20)
 assert(im.save_png(OS.get_environment("SCSG_CAPTURE").path_join(name+".png"))==OK)
func verify_payload(name:String):
 var expected=JSON.parse_string(OS.get_environment("SCSG_HASHES"))
 assert(expected is Dictionary)
 assert(FileAccess.get_sha256("user://scsg-"+name+".json")==expected[name])
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 var vp:=SubViewport.new();vp.size=Vector2i(1280,800);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS;root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick()
 assert(lab.frames.size()==10 and lab.error.text.is_empty());verify_payload("single")
 for i in [3,5,9]:
  lab.seek.value=i;await tick(2);assert(lab.index==i)
  await save(vp,"single-"+str(int(lab.frames[i].tick)))
 lab.seek.value=3
 var old_mesh:Mesh=lab.nodes[0].mesh
 var old_color:Color=lab.mats[0].albedo_color
 lab.shift_button.pressed.emit();assert(lab.nodes[0].mesh==old_mesh and lab.mats[0].albedo_color!=old_color)
 await save(vp,"color-phase")
 lab.lod_button.pressed.emit();assert(lab.coarse and lab.nodes[0].mesh!=old_mesh)
 await save(vp,"lod")
 lab.lod_button.pressed.emit();assert(lab.nodes[0].mesh==old_mesh)
 lab.instance_button.pressed.emit();assert(lab.count==4)
 for j in 4:assert(lab.nodes[j].visible and lab.nodes[j].mesh==old_mesh)
 await save(vp,"four-instances")
 lab.instance_button.pressed.emit();assert(lab.count==16)
 for j in 16:assert(lab.nodes[j].mesh==old_mesh)
 await save(vp,"sixteen-instances")
 lab.instance_button.pressed.emit();assert(lab.count==1)
 lab.play_button.pressed.emit();assert(lab.playing);var i:int=lab.index
 await create_timer(.70).timeout;assert(lab.index!=i)
 lab.play_button.pressed.emit();assert(not lab.playing)
 lab.multi_button.pressed.emit();assert(lab.frames.size()==7 and lab.preset=="multi");verify_payload("multi")
 lab.seek.value=2;await save(vp,"multi-growth")
 lab.seek.value=6;lab.view_button.pressed.emit();await save(vp,"multi-angle")
 lab.layered_button.pressed.emit();assert(lab.frames.size()==6 and lab.preset=="layered" and "190" in lab.error.text);verify_payload("layered")
 lab.seek.value=4;await save(vp,"layered-angle")
 lab.seek.value=5;await save(vp,"layered-regrowth")
 # failure retains previous state and mesh
 var prior:Mesh=lab.nodes[0].mesh;var old_preset:String=lab.preset
 var exe:=OS.get_environment("SCSG_RUNTIME");OS.set_environment("SCSG_RUNTIME","/nonexistent-scsg-runtime")
 lab.single_button.pressed.emit();assert(lab.preset==old_preset and lab.nodes[0].mesh==prior and not lab.error.text.is_empty())
 OS.set_environment("SCSG_RUNTIME",exe)
 print("PASS controls, generated Rust data, cached mesh identity, phase, LOD, instances, playback, preset switching and refusal")
 quit()
