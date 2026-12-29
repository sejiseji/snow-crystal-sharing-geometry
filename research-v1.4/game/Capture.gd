extends SceneTree
func _initialize():call_deferred("run")
func tick(n:int=10):
 for i in n:
  await process_frame;RenderingServer.force_draw(false)
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 var vp:=SubViewport.new();vp.size=Vector2i(1280,800);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS;root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick(12)
 var scale:Vector3=lab.object.scale
 for i in 5:
  lab.choose(i);assert(lab.object.scale.is_equal_approx(scale))
  for top in [true,false]:
   lab.angle=1.54 if top else .8;lab.update_camera();await tick()
   var im:=vp.get_texture().get_image();assert(not im.is_empty())
   var bright=0
   for y in range(100,700):
    for x in range(100,1180):
     var p:=im.get_pixel(x,y)
     if p.b>.4 and p.g>.35:bright+=1
   assert(bright>20)
   assert(im.save_png(OS.get_environment("SCSG_CAPTURE").path_join("%04d-%s.png"%[lab.FRAMES[i],"top" if top else "angle"]))==OK)
 print("PASS five native snapshots in two views at fixed scale")
 quit()
