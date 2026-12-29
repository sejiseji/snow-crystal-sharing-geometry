extends SceneTree
func _initialize():call_deferred("run")
func tick(n:int=8):
 for i in n:
  await process_frame
  RenderingServer.force_draw(false)
func visible_pixels(im:Image)->int:
 var count:=0
 # Exclude UI; sample central region, check object colors distinct from navy background.
 for y in range(120,670,8):
  for x in range(100,1000,8):
   var c:=im.get_pixel(x,y)
   if c.b>0.35 and c.g>0.24 and c.r>0.18:count+=1
 return count
func run():
 root.unfocusable=true
 root.mode=Window.MODE_MINIMIZED
 var vp:=SubViewport.new()
 vp.size=Vector2i(1100,790)
 vp.own_world_3d=true
 vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS
 root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate()
 vp.add_child(lab)
 await tick(12)
 assert(lab.material.cull_mode==BaseMaterial3D.CULL_BACK)
 var seen:Dictionary={}
 for g in lab.GROUPS.size():
  lab.select_group(g)
  var factor:float=lab.group_scale
  var center:Vector3=lab.group_center
  for s in lab.names.size():
   lab.set_stage(s)
   assert(lab.crystal.mesh!=null and lab.group_scale==factor and lab.group_center==center)
   assert(lab.manifest.has(lab.names[s]))
   seen[lab.names[s]]=true
   lab.angle=0.2
   lab.elevation=0.68
   lab.update_camera()
   await tick()
   var im:=vp.get_texture().get_image()
   assert(not im.is_empty() and visible_pixels(im)>20)
   if im.save_png(OS.get_environment("SCSG_CAPTURE").path_join("group%d-stage%d.png"%[g,s]))!=OK:quit(3);return
 # Full 360° culling-on orbit with actual model drawn at all 12 angles.
 assert(seen.size()==lab.manifest.size())
 for g in [0,1,2,4,9,10]:
  lab.select_group(g)
  for k in 12:
   lab.angle=TAU*k/12.0
   lab.elevation=0.45 if k%2==0 else 0.95
   lab.update_camera();await tick()
   assert(visible_pixels(vp.get_texture().get_image())>30)
  lab.elevation=1.56;lab.angle=0.15;lab.update_camera();await tick()
  assert(vp.get_texture().get_image().save_png(OS.get_environment("SCSG_CAPTURE").path_join("group%d-top.png"%g))==OK)
 lab.select_group(0);lab.set_stage(1);lab.set_field(true)
 lab.elevation=0.95;lab.update_camera();await tick(12)
 assert(lab.field.multimesh.instance_count==64 and lab.field.multimesh.mesh==lab.crystal.mesh)
 assert(visible_pixels(vp.get_texture().get_image())>100)
 assert(vp.get_texture().get_image().save_png(OS.get_environment("SCSG_CAPTURE").path_join("instances.png"))==OK)
 print("CAPTURE PASS all accepted assets, 72 culling-on orbit views, fixed scale per growth sequence, 64 shared-mesh instances")
 quit()
