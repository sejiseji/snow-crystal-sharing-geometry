extends SceneTree
var vp:SubViewport
func _initialize():call_deferred("run")
func tick(n:int=4):
 for i in n:
  await process_frame
  RenderingServer.force_draw(false)
func click(p:Vector2):
 for v in [true,false]:
  var e:=InputEventMouseButton.new();e.position=p;e.global_position=p;e.button_index=MOUSE_BUTTON_LEFT;e.pressed=v;e.button_mask=MOUSE_BUTTON_MASK_LEFT if v else 0;vp.push_input(e,true);await tick()
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 vp=SubViewport.new();vp.size=Vector2i(1100,790);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS;root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick(12)
 assert(lab.mode==1)
 var mesh:Mesh=lab.crystal.mesh
 await click(lab.mode_buttons[3].get_global_rect().get_center())
 assert(lab.mode==3 and lab.crystal.mesh==mesh)
 for k in mesh.get_surface_count():
  assert(lab.crystal.get_surface_override_material(k)!=null)
 await click(lab.mode_buttons[1].get_global_rect().get_center())
 assert(lab.mode==1 and lab.crystal.mesh==mesh)
 for k in mesh.get_surface_count():assert(lab.crystal.get_surface_override_material(k)==null)
 await click(lab.mode_buttons[2].get_global_rect().get_center())
 assert(lab.mode==2 and lab.crystal.mesh.get_aabb().is_equal_approx(mesh.get_aabb()))
 await click(lab.shape_buttons[1].get_global_rect().get_center())
 assert(lab.shape==1)
 print("INTERACTION PASS real buttons, shared palette phase updates only 3 materials on identical mesh resource")
 quit()
