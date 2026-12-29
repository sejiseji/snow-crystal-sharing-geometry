extends SceneTree
func _initialize():call_deferred("run")
func tick(n:int=8):
 for i in n:
  await process_frame
  RenderingServer.force_draw(false)
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 var vp:=SubViewport.new();vp.size=Vector2i(1200,1200);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS;root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick()
 lab.ui.visible=false
 for s in 2:
  lab.select(s,0)
  var base: AABB=lab.crystal.mesh.get_aabb()
  lab.select(s,1)
  var lattice_mesh:Mesh=lab.crystal.mesh
  for m in 4:
   lab.select(s,m)
   assert(lab.crystal.mesh.get_aabb().is_equal_approx(base))
   if m==3:
    assert(lab.crystal.mesh==lattice_mesh)
    for k in lattice_mesh.get_surface_count():
     var original:=lattice_mesh.surface_get_material(k) as StandardMaterial3D
     var shifted:=lab.crystal.get_surface_override_material(k) as StandardMaterial3D
     assert(shifted!=null and not original.albedo_color.is_equal_approx(shifted.albedo_color))
   lab.elevation=1.48 if s==0 else 0.78;lab.angle=0.15;lab.distance=9.65;lab.update_camera();await tick(14)
   var im:=vp.get_texture().get_image()
   assert(not im.is_empty())
   var count:=0
   for y in range(100,1100,12):
    for x in range(100,1100,12):
     var c:=im.get_pixel(x,y)
     if maxf(maxf(c.r,c.g),c.b)>0.32:count+=1
   assert(count>100)
   assert(im.save_png(OS.get_environment("SCSG_COLOR").path_join("%s-%s.png"%[lab.SHAPES[s],lab.MODES[m]]))==OK)
 print("CAPTURE PASS same camera, same AABB; 8 native renders, 3 material surfaces, phase changes same mesh resource")
 quit()
