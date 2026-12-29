extends SceneTree
func _initialize():
 var dir:=OS.get_environment("ECS_RESULTS")
 for name in ["far","close"]:
  var image:=Image.load_from_file(dir.path_join("%s-vapor-residual.svg"%name))
  if image==null or image.is_empty():quit(2);return
  if image.save_png(dir.path_join("captures/%s-vapor-residual.png"%name))!=OK:quit(3);return
 print("PASS exact-data vapor plot rasterization")
 quit()
