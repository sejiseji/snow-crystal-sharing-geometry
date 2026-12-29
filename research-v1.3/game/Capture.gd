extends SceneTree
func _initialize():call_deferred("run")
func tick(n:int=10):
 for i in n:
  await process_frame;RenderingServer.force_draw(false)
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 var vp:=SubViewport.new();vp.size=Vector2i(1280,800);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS;root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick(12)
 for c in 4:
  lab.select(c,1)
  var scale:Vector3=lab.left.scale
  for s in 2:
   lab.select(c,s);assert(lab.left.scale.is_equal_approx(scale) and lab.right.scale.is_equal_approx(scale))
   for top in [true,false]:
    lab.elevation=1.56 if top else 0.8;lab.update_camera();await tick()
    var im:=vp.get_texture().get_image();assert(not im.is_empty())
    var count:=0
    for y in range(150,700,12):
     for x in range(70,1210,12):
      var p:=im.get_pixel(x,y)
      if p.g>0.35 and p.b>0.3:count+=1
    assert(count>30)
    assert(im.save_png(OS.get_environment("ECS_CAPTURE").path_join("%s-%d-%s.png"%[lab.CASES[c],s,"top" if top else "angle"]))==OK)
 print("CAPTURE PASS 16 native comparisons at common mid/final scale")
 quit()
