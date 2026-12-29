extends SceneTree
var vp:SubViewport
func _initialize():call_deferred("run")
func tick(n:int=4):
 for i in n:
  await process_frame
  RenderingServer.force_draw(false)
func mouse(p:Vector2,button:int,down:bool):
 var e:=InputEventMouseButton.new()
 e.position=p;e.global_position=p;e.button_index=button;e.pressed=down
 e.button_mask=MOUSE_BUTTON_MASK_LEFT if down and button==MOUSE_BUTTON_LEFT else 0
 vp.push_input(e,true);await tick()
func click(p:Vector2):
 await mouse(p,MOUSE_BUTTON_LEFT,true);await mouse(p,MOUSE_BUTTON_LEFT,false)
func run():
 root.unfocusable=true;root.mode=Window.MODE_MINIMIZED
 vp=SubViewport.new();vp.size=Vector2i(1100,790);vp.own_world_3d=true;vp.render_target_update_mode=SubViewport.UPDATE_ALWAYS
 root.add_child(vp)
 var lab=load("res://Main.tscn").instantiate();vp.add_child(lab);await tick(12)
 var start:Vector3=lab.camera.position
 await mouse(Vector2(500,380),MOUSE_BUTTON_LEFT,true)
 var m:=InputEventMouseMotion.new();m.position=Vector2(570,411);m.global_position=m.position;m.relative=Vector2(70,31);m.button_mask=MOUSE_BUTTON_MASK_LEFT
 vp.push_input(m,true);await tick()
 await mouse(m.position,MOUSE_BUTTON_LEFT,false)
 assert(lab.camera.position.distance_to(start)>0.1)
 var d:float=lab.distance
 await mouse(Vector2(500,380),MOUSE_BUTTON_WHEEL_UP,true)
 assert(lab.distance<d)
 await click(lab.group_buttons[0].get_global_rect().get_center())
 assert(lab.chosen==0 and lab.stage==4)
 var scale:float=lab.group_scale
 var rect:Rect2=lab.stage_slider.get_global_rect()
 await click(Vector2(rect.position.x+8,rect.get_center().y))
 assert(lab.stage<4 and lab.group_scale==scale)
 await click(lab.play_button.get_global_rect().get_center())
 assert(lab.playing)
 await click(lab.play_button.get_global_rect().get_center())
 assert(not lab.playing)
 await click(lab.field_button.get_global_rect().get_center())
 assert(lab.field_on and lab.field.multimesh.instance_count==64 and not lab.crystal.visible)
 await click(lab.field_button.get_global_rect().get_center())
 assert(not lab.field_on and lab.crystal.visible)
 await click(lab.group_buttons[2].get_global_rect().get_center())
 assert(lab.chosen==2 and lab.play_button.disabled)
 await click(lab.group_buttons[10].get_global_rect().get_center())
 assert(lab.chosen==10 and lab.stage==4 and lab.stage_label.text=="Step 600")
 print("INTERACTION PASS native viewport orbit, zoom, group buttons, growth slider, play/pause and 64-instance toggle")
 quit()
