extends SceneTree
var vp:SubViewport
func _initialize():call_deferred("run")
func tick(n:int=4):
 for i in n:await process_frame;RenderingServer.force_draw(false)
func click(p:Vector2):
 for v in [true,false]:
  var e:=InputEventMouseButton.new();e.position=p;e.global_position=p;e.button_index=MOUSE_BUTTON_LEFT;e.pressed=v;e.button_mask=MOUSE_BUTTON_MASK_LEFT if v else 0;vp.push_input(e,true);await tick()
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 vp=SubViewport.new();vp.size=Vector2i(1280,800);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS;root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick(12)
 await click(lab.buttons[1].get_global_rect().get_center());assert(lab.chosen==1)
 var scale:Vector3=lab.left.scale
 await click(lab.stage_button.get_global_rect().get_center());assert(lab.stage==0 and lab.left.scale==scale and lab.right.scale==scale)
 var e:float=lab.elevation
 await click(lab.top_button.get_global_rect().get_center());assert(lab.elevation!=e)
 print("INTERACTION PASS scenario, time, view controls; identical comparison scale")
 quit()
