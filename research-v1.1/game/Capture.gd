extends SceneTree
func _initialize():call_deferred("run")
func tick(n:int=8):
 for i in n:
  await process_frame
  RenderingServer.force_draw(false)
func visible_pixels(im:Image)->int:
 var count:=0
 for y in range(120,670,8):
  for x in range(100,1000,8):
   var c:=im.get_pixel(x,y)
   if c.b>0.35 and c.g>0.24 and c.r>0.18:count+=1
 return count
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 var vp:=SubViewport.new()
 vp.size=Vector2i(1100,790);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS
 root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick(10)
 assert(lab.material.cull_mode==BaseMaterial3D.CULL_BACK)
 var seen:Dictionary={}
 var common_scale:float=lab.group_scale
 for g in lab.GROUPS.size():
  lab.select_group(g)
  assert(is_equal_approx(lab.group_scale,common_scale))
  for s in lab.names.size():
   lab.set_stage(s);seen[lab.names[s]]=true;lab.angle=0.15;lab.elevation=1.56 if g==1 else 0.86;lab.update_camera();await tick()
   var im:=vp.get_texture().get_image();assert(visible_pixels(im)>12)
   assert(im.save_png(OS.get_environment("SCSG_CAPTURE").path_join("%s.png"%lab.names[s]))==OK)
 assert(seen.size()==lab.manifest.size())
 lab.select_group(1);lab.set_stage(8)
 for k in 12:
  lab.angle=TAU*k/12.;lab.elevation=0.72;lab.update_camera();await tick()
  assert(visible_pixels(vp.get_texture().get_image())>30)
 lab.set_field(true);lab.angle=0.05;lab.elevation=1.50;lab.update_camera();await tick(12)
 assert(lab.field.get_child_count()==12)
 var mesh_ids:Dictionary={}
 for child in lab.field.get_children():mesh_ids[child.mesh.resource_path]=true
 assert(mesh_ids.size()==12)
 var im:=vp.get_texture().get_image();assert(visible_pixels(im)>150)
 assert(im.save_png(OS.get_environment("SCSG_CAPTURE").path_join("gallery-top.png"))==OK)
 lab.elevation=0.78;lab.angle=0.20;lab.update_camera();await tick()
 assert(vp.get_texture().get_image().save_png(OS.get_environment("SCSG_CAPTURE").path_join("gallery-angle.png"))==OK)
 print("CAPTURE PASS 14 exact assets, 12 orbit views, 12 distinct variant instances, common scale")
 quit()
