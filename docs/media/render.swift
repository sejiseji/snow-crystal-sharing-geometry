import Foundation
import CoreGraphics
import CoreText
import ImageIO

// Original vector annotations over cropped, unaltered published Godot captures.
// Run from repository root: swift docs/media/render.swift
let root=URL(fileURLWithPath:FileManager.default.currentDirectoryPath)
let out=root.appendingPathComponent("docs/media")
let W=1800,H=1240
let space=CGColorSpace(name:CGColorSpace.sRGB)!
let bg=CGColor(srgbRed:0.071,green:0.108,blue:0.162,alpha:1)
let card=CGColor(srgbRed:0.098,green:0.15,blue:0.217,alpha:1)
let line=CGColor(srgbRed:0.25,green:0.37,blue:0.48,alpha:1)
let white=CGColor(srgbRed:0.94,green:0.97,blue:1,alpha:1)
let muted=CGColor(srgbRed:0.68,green:0.78,blue:0.87,alpha:1)
let cyan=CGColor(srgbRed:0.48,green:0.86,blue:0.97,alpha:1)
let gold=CGColor(srgbRed:1,green:0.79,blue:0.40,alpha:1)
let pink=CGColor(srgbRed:0.99,green:0.59,blue:0.83,alpha:1)
var ctx:CGContext!
var lang="en"
func T(_ en:String,_ ja:String)->String{lang=="ja" ? ja:en}
func R(_ x:Double,_ y:Double,_ w:Double,_ h:Double)->CGRect{CGRect(x:x,y:Double(H)-y-h,width:w,height:h)}
func fill(_ c:CGColor,_ x:Double,_ y:Double,_ w:Double,_ h:Double){ctx.setFillColor(c);ctx.fill(R(x,y,w,h))}
func box(_ x:Double,_ y:Double,_ w:Double,_ h:Double){fill(card,x,y,w,h)}
func rule(_ x:Double,_ y:Double,_ w:Double){fill(line,x,y,w,2)}
func text(_ s:String,_ x:Double,_ y:Double,_ size:Double=34,_ color:CGColor=white,_ bold:Bool=false,_ maxW:Double=1600){
 var z=size
 while true {
  let f=CTFontCreateWithName((lang=="ja" ? (bold ? "HiraginoSans-W6":"HiraginoSans-W3"):(bold ? "HelveticaNeue-Medium":"HelveticaNeue")) as CFString,z,nil)
  let a=CFAttributedStringCreate(nil,s as CFString,[kCTFontAttributeName:f,kCTForegroundColorAttributeName:color] as CFDictionary)!
  let l=CTLineCreateWithAttributedString(a)
  let wd=CTLineGetTypographicBounds(l,nil,nil,nil)
  if wd<=maxW || z<=26 { precondition(wd<=maxW+1,"Overflow "+lang+": "+s);ctx.textPosition=CGPoint(x:x,y:Double(H)-y);CTLineDraw(l,ctx);return }
  z-=1
 }
}
func lines(_ s:[String],_ x:Double,_ y:Double,_ gap:Double=43,_ size:Double=32,_ color:CGColor=white,_ maxW:Double=1600){
 for (i,l) in s.enumerated(){text(l,x,y+Double(i)*gap,size,color,false,maxW)}
}
func header(_ page:Int,_ en:String,_ ja:String,_ suben:String,_ subja:String){
 ctx=CGContext(data:nil,width:W,height:H,bitsPerComponent:8,bytesPerRow:W*4,space:space,bitmapInfo:CGImageAlphaInfo.premultipliedLast.rawValue)!
 fill(bg,0,0,Double(W),Double(H))
 text(T("Snow Crystal Sharing Geometry (SCSG)","雪結晶共有幾何（SCSG）"),50,50,32,cyan,true,1550)
 text(String(format:"%02d / 05",page),1610,50,29,muted,false,140)
 text(T(en,ja),50,121,58,white,true,1700)
 text(T(suben,subja),50,172,34,muted,false,1700)
 rule(50,194,1700)
}
func footer(_ en:String,_ ja:String){
 rule(50,1165,1700)
 text(T(en,ja),50,1210,30,muted,false,1700)
}
func save(_ n:String){
 let p=out.appendingPathComponent(n+"-"+lang+".png")
 let d=CGImageDestinationCreateWithURL(p as CFURL,"public.png" as CFString,1,nil)!
 CGImageDestinationAddImage(d,ctx.makeImage()!,nil);precondition(CGImageDestinationFinalize(d))
}
func image(_ path:String,_ crop:CGRect?,_ x:Double,_ y:Double,_ w:Double,_ h:Double){
 let u=root.appendingPathComponent(path)
 let s=CGImageSourceCreateWithURL(u as CFURL,nil)!
 let im=CGImageSourceCreateImageAtIndex(s,0,nil)!
 let a=crop == nil ? im:im.cropping(to:crop!)!
 let scale=min(w/Double(a.width),h/Double(a.height))
 let ww=Double(a.width)*scale,hh=Double(a.height)*scale
 ctx.interpolationQuality = .high
 ctx.draw(a,in:R(x+(w-ww)/2,y+(h-hh)/2,ww,hh))
}
func arrow(_ x:Double,_ y:Double,_ x2:Double,_ y2:Double,_ c:CGColor=cyan){
 ctx.setStrokeColor(c);ctx.setFillColor(c);ctx.setLineWidth(4)
 ctx.move(to:CGPoint(x:x,y:Double(H)-y));ctx.addLine(to:CGPoint(x:x2,y:Double(H)-y2));ctx.strokePath()
 let a=atan2(y2-y,x2-x),l=17.0
 ctx.move(to:CGPoint(x:x2,y:Double(H)-y2));ctx.addLine(to:CGPoint(x:x2-l*cos(a-0.55),y:Double(H)-(y2-l*sin(a-0.55))));ctx.addLine(to:CGPoint(x:x2-l*cos(a+0.55),y:Double(H)-(y2-l*sin(a+0.55))));ctx.closePath();ctx.fillPath()
}
func hex(_ x:Double,_ y:Double,_ radius:Double,_ c:CGColor){
 ctx.setFillColor(c)
 for i in 0..<6 {let a=Double(i)*Double.pi/3+Double.pi/6;let p=CGPoint(x:x+cos(a)*radius,y:Double(H)-y-sin(a)*radius);if i==0{ctx.move(to:p)}else{ctx.addLine(to:p)}}
 ctx.closePath();ctx.fillPath()
}
func hexGrid(_ cx:Double,_ cy:Double,_ step:Double,_ mode:Int){
 for q in -2...2 {for r in -2...2 where abs(q+r)<=2 {
  let xx=cx+step*(Double(q)+Double(r)*0.5), yy=cy-step*sqrt(3)*Double(r)/2
  let members=[(2,0),(0,2),(-2,2),(-2,0),(0,-2),(2,-2)]
  let isMember=members.contains{$0.0==q && $0.1==r}
  let isRep=q==2 && r==0
  let c = (q==0 && r==0) ? muted : (isRep ? gold:((isMember && mode==0) ? cyan:line))
  hex(xx,yy,step*0.54,c)
 }}
}
func chip(_ x:Double,_ y:Double,_ w:Double,_ title:String,_ subtitle:String,_ value:String){
 box(x,y,w,157);text(title,x+20,y+45,34,cyan,true,w-40);text(subtitle,x+20,y+88,30,white,true,w-40);text(value,x+20,y+132,28,muted,false,w-40)
}
for l in ["en","ja"] {
 lang=l
 // 01. Framework
 header(1,"From a finite lattice to game meshes","有限格子からゲーム用結晶へ","v1.0–v2.0 · related contracts, not a physical law","v1.0〜v2.0の定義体系。自然界の物理法則そのものではない")
 image("docs/images/fern-variants.png",CGRect(x:180,y:150,width:1140,height:710),50,218,950,450)
 text(T("v1.0 · Actual Godot renders, common scale","v1.0・Godot実描画（同一縮尺）"),70,682,30,cyan,true,920)
 box(1020,220,730,461)
 text(T("State per cell","セルごとの状態"),1050,270,35,cyan,true,670)
 text(T("Hexagonal prism: (q, r, z)","六角柱格子：(q, r, z)"),1050,320,35,white,true,670)
 lines([T("State (v, i): vapor, ice","状態 (v, i)：蒸気・氷"),T("Eight neighbors; synchronous local update","8近傍、旧状態から同期更新"),T("Shared growth / reservoir contracts","共通成長条件と境界供給槽の契約"),T("Mass = prior + supply − release","質量＝前状態＋供給−排出"),T("Extract occupied-cell exposed faces","占有セルの外表面をメッシュ化")],1050,370,54,32,white,670)
 let entries:[(String,String,String)]=[
  ("v1.0",T("Rotational / local sharing","回転・差分・環境"),T("Six core operations → 02","6つの基礎演算 → 02")),
  ("v1.1  GHBS",T("Growth history","成長履歴分岐"),T("Branch and rejoin","共通状態で分岐・再合流")),
  ("v1.2  TCCS",T("Triadic coloring","三色結晶共有"),T("Decode per layer","層ごとの色復号")),
  ("v1.3  ECS",T("Environmental composition","環境合成"),T("Pair interaction","二結晶の相互作用")),
  ("v1.4  GTCS",T("Growth–thaw","成長融解"),T("Bidirectional surface delta","双方向の表面差分")),
  ("v1.5  DMCS",T("Dynamic multi-crystal","動的多結晶合成"),T("Shared time-varying field","時変の共通環境")),
  ("v1.6  BLCS",T("Bounded leaf sharing","距離上限付き葉枝"),T("Bounded occupancy LOD","占有集合の距離制限")),
  ("v1.7 ACS / v2.0",T("Adaptive / Godot integration","適応型共有／Godot統合"),T("Exact switch + mesh controls","厳密切替と操作"))]
 for (i,e) in entries.enumerated(){chip(50+Double(i%4)*430,715+Double(i/4)*180,410,e.0,e.1,e.2)}
 footer("Finite integer model · prior ice-growth research remains distinct · physical calibration not demonstrated","有限整数モデル。既存の結晶成長研究とは区別し、物理的な実測校正は未実施。")
 save("01-framework")
 // 02. Rotation and local contracts
 header(2,"Compute one orbit, restore six cells","1つの軌道を計算し、6セルを復元","SCSG v1.0 · exact sharing only if state and update contracts are rotation-invariant","SCSG v1.0・状態と更新契約が回転不変の場合のみ厳密共有")
 box(50,223,1100,420)
 text(T("Conceptual lattice slice (z fixed)","概念図：固定層 z の格子"),80,270,33,cyan,true,1000)
 hexGrid(282,440,64,0);hexGrid(895,440,64,0)
 hex(590,440,45,gold)
 arrow(446,440,535,440);arrow(640,440,727,440)
 text(T("Equivalent orbit","同じ軌道"),145,620,30,white,true,280)
 text(T("Representative","代表"),500,620,30,gold,true,230)
 text(T("Decode exactly","厳密復号"),790,620,30,white,true,290)
 box(1170,223,580,420)
 text(T("60° rotation","60°回転"),1200,270,36,cyan,true,520)
 lines(["R(q,r,z) = (−r,q+r,z)","R⁶ = id",T("Orbit size: 6 or 1 on axis","軌道の大きさ：6／回転軸上1"),T("Update and neighborhood agree","局所更新・近傍署名が一致"),T("Otherwise: exact correction or direct","不一致：厳密な差分補正または直接法")],1200,325,62,32,white,520)
 let contracts:[(String,String,String)]=[
  ("LDCS",T("Local-Delta Crystal Sharing","局所差分結晶共有"),T("Recompute the closed neighborhood of differences.","差分セルとその近傍のみ再計算。")),
  ("FCCS",T("Facet-Conditioned Crystal Sharing","成長面条件付き結晶共有"),T("Keep the order of horizontal / vertical growth.","水平・垂直方向の成長条件の順序を保持。")),
  ("RBLS",T("Reservoir-Balanced Lattice Sharing","境界収支付き格子共有"),T("Weight supply and release by orbit multiplicity.","軌道多重度を用い供給・排出を別々に保持。")),
  ("EDCS",T("Environment-Delta Crystal Sharing","環境差分結晶共有"),T("Correct local environment and state differences.","局所環境と状態の差分領域を補正。")),
  ("SDMS",T("Surface Delta Mesh Sharing","表面差分メッシュ共有"),T("Update changed cells / adjacent faces (growth only).","変更セルと隣接セルの外表面を更新（単調成長）。"))]
 for (i,e) in contracts.enumerated(){
  let yy=680+Double(i)*94
  text(e.0,60,yy+35,34,cyan,true,140)
  text(e.1,200,yy+35,32,white,true,700)
  text(e.2,925,yy+35,31,muted,false,810)
  rule(60,yy+57,1670)
 }
 footer("The diagram is illustrative. Exact reconstruction of the model is not a guarantee of real snow physics.","概念図。有限モデルの厳密復元と自然雪の物理精度は別。")
 save("02-exact-sharing")
 // 03. Growth histories, color, environmental composition.
 header(3,"Share history, color and surroundings","履歴・色・周囲環境を共有する","v1.1–v1.3 · three distinct contracts, three distinct kinds of reuse","v1.1〜v1.3・異なる3種類の契約と再利用")
 image("research-v1.1/results/captures/gallery-top.png",CGRect(x:230,y:166,width:630,height:460),50,215,720,280)
 text(T("GHBS · Actual Godot, same scale","GHBS・Godot実描画（同一縮尺）"),70,510,26,cyan,false,700)
 text(T("v1.1 · Growth History Branch Sharing (GHBS)","v1.1・成長履歴分岐共有（GHBS）"),800,255,37,white,true,950)
 lines([T("First 240 steps shared; then 12 conditions diverge.","最初の240ステップを共有し、12条件へ分岐。"),T("Rejoin only when full state + future contract agree.","全状態と次の契約が一致するときだけ再合流。"),T("Keep each history’s supply / release totals.","履歴ごとの供給・排出累積は個別保持。"),T("256 paths: 20,480 → 2,630 transitions*","256経路：演算回数20,480 → 2,630*")],800,308,53,32,muted,930)
 rule(50,522,1700)
 image("research-v1.2-color/results/captures/fern-lattice.png",CGRect(x:140,y:160,width:930,height:850),75,535,325,260)
 image("research-v1.2-color/results/captures/fern-epoch.png",CGRect(x:140,y:160,width:930,height:850),420,535,325,260)
 text(T("Adjacent colors","隣接三色"),105,818,28,cyan,true,285);text(T("Growth epochs","成長時期"),460,818,28,cyan,true,285)
 text(T("v1.2 · Triadic Crystal Color Sharing (TCCS)","v1.2・三色結晶共有（TCCS）"),800,566,37,white,true,950)
 lines(["c = (q − r + z) mod 3",T("Each of the eight neighbors differs from the center.","中心セルと各隣接セルは異色（8方向）。"),T("60° rotation: c′ = (2z − c) mod 3","60°回転：c′ = (2z − c) mod 3"),T("Decode per layer; geometry is unchanged.","層ごとに復号。幾何形状は不変。"),T("Epoch color ≠ adjacency color; separate modes.","時期の色分けは隣接三色とは別契約。")],800,615,45,32,muted,930)
 rule(50,832,1700)
 image("research-v1.3/results/captures/close-1-top.png",CGRect(x:255,y:260,width:770,height:280),50,844,720,246)
 text(T("597 cells, independent","597セル・独立"),70,1113,27,gold,true,325)
 text(T("497 cells, coupled","497セル・共通場"),445,1113,27,pink,true,310)
 text(T("Cyan: common · gold: independent only · pink: coupled only","水色：共通・金：独立のみ・桃：共通場のみ"),70,1146,26,muted,false,700)
 text(T("v1.3 · Environmental Composition Sharing (ECS)","v1.3・環境合成共有（ECS）"),800,875,37,white,true,950)
 lines([T("Reuse separate trajectories; correct overlap exactly.","独立履歴を再利用し、干渉領域だけ厳密補正。"),T("Common vapor changes growth, not just shape union.","共通蒸気場により成長が変化。単純な形状和ではない。"),T("Equal visible shape may conceal vapor differences.","見た目が一致しても内部蒸気が異なる場合がある。"),T("Dense interaction can make direct evaluation faster.","干渉が密なら直接評価が速い場合もある。")],800,928,49,31,muted,930)
 footer("* Separate GHBS workload, not the 12 pictured crystals. All three rows: actual Godot renders, cropped.","* GHBS演算回数は図の12結晶とは別負荷。各行の結晶はGodot実描画をトリミング。")
 save("03-history-color-environment")
 // 04. Growth / thaw & occupancy reduction
 header(4,"Grow, thaw, regrow — or simplify views","成長・融解・再成長と、表示用の縮約","v1.4–v1.6 · changing the model and changing the view are different operations","v1.4〜v1.6・状態を変える演算と表示を変える演算は別")
 text(T("v1.4 GTCS · Growth–Thaw Crystal Sharing","v1.4 GTCS・成長融解結晶共有"),50,245,37,cyan,true,1700)
 let growth:[(String,String,String)]=[
  ("0480",T("Growth · 1,345 cells","成長・1,345セル"),T("Tick 480","480時刻")),
  ("0500",T("Thaw · 193 cells","融解・193セル"),T("Tick 500","500時刻")),
  ("0640",T("Regrowth · 3,199 cells","再成長・3,199セル"),T("Tick 640","640時刻"))]
 for(i,e) in growth.enumerated(){
  let x=50+Double(i)*565
  image("research-v1.4/results/captures/"+e.0+"-top.png",CGRect(x:270,y:105,width:740,height:590),x,270,540,270)
  text(e.1,x+15,587,33,white,true,520);text(e.2,x+15,625,28,muted,false,520)
 }
 arrow(582,420,627,420);arrow(1142,420,1190,420)
 text(T("Ice → vapor is a finite transfer, not liquid-phase physics or time reversal.","氷 → 蒸気は有限状態の転送。液相物理や時間逆転ではない。"),50,676,34,muted,false,1700)
 rule(50,705,1700)
 text(T("v1.5 DMCS · Dynamic Multi-Crystal Composition Sharing","v1.5 DMCS・動的多結晶合成共有"),50,751,36,cyan,true,1700)
 text(T("A common time-dependent contract, up to 8 seeds and 64 fixed subsets; exact correction.","時変の共通契約、最大8種・64の固定部分集合。干渉領域を厳密補正。"),50,798,32,white,false,1700)
 rule(50,818,1700)
 text(T("v1.6 BLCS · Bounded Leaf Crystal Sharing","v1.6 BLCS・距離上限付き葉枝共有"),50,860,36,cyan,true,1700)
 image("research-v1.6/results/captures/0000-top.png",CGRect(x:335,y:130,width:610,height:540),50,879,350,235)
 image("research-v1.6/results/captures/0008-top.png",CGRect(x:335,y:130,width:610,height:540),412,879,350,235)
 text(T("Full · 20,060 triangles","元形状・20,060三角形"),65,1141,26,white,true,330)
 text(T("LOD 8 · 15,260","LOD 8・15,260"),430,1141,26,cyan,true,330)
 lines([T("Remove eligible graph leaves; keep components.","次数1の葉枝を条件付きで削除し、連結成分を保持。"),T("8 rounds: triangles −23.9%; occupancy distance ≤ 8.","8回削除で三角形23.9%減、占有集合距離上限8。"),T("Restore exactly from retained original + history.","元データと履歴から厳密復元。"),T("Not a surface or perceptual error bound.","外表面や見た目の誤差保証ではない。")],800,912,58,32,muted,930)
 footer("Actual Godot captures cropped to show geometry; individual framing is not a scale measurement.","Godot実描画を切り出し。個々の画角は縮尺の測定値ではない。")
 save("04-growth-thaw-lod")
 // 05. Exact selection and actual integration
 header(5,"Choose the computation, reuse the mesh","計算方式を選び、メッシュを再利用する","v1.7 ACS · v2.0 Godot integration research release","v1.7 適応型結晶共有・v2.0 Godot実用統合研究版")
 text(T("Adaptive mode selection · concept","計算方式の選択・概念図"),50,245,37,cyan,true,1700)
 let modes:[(String,String,String)]=[
  (T("Direct","直接法"),T("Full state","全状態"),T("Dense or invalid sharing","差分密／共有不成立")),
  (T("Rotational quotient","回転軌道"),T("Representative state","軌道代表状態"),T("Exact symmetry","厳密な対称性")),
  (T("Sparse residual","疎差分"),T("Representative + exceptions","代表＋例外セル"),T("Sparse correction","疎な差分の補正"))]
 for(i,e) in modes.enumerated(){let x=50+Double(i)*580;box(x,270,540,166);text(e.0,x+23,315,37,white,true,500);text(e.1,x+23,366,32,cyan,true,500);text(e.2,x+23,410,30,muted,false,500)}
 for x in [596.0,1176.0]{arrow(x,321,x+36,321);arrow(x+36,392,x,392)}
 text(T("Exact switching: r + 4f (r: representatives, f: correction region) + rebuild cost; no timing guarantee.","厳密切替：r＋4f（r：代表数、f：差分閉近傍数）＋再構築費。秒数・最適性の保証なし。"),50,484,33,muted,false,1700)
 text(T("10,405,980 direct-state comparisons · all identical · 112.9 → 49.5 ms in one compute-only test","直接法との10,405,980セル状態照合で一致・一計測112.9 → 49.5ms（計算部分のみ）"),50,530,32,white,true,1700)
 rule(50,556,1700)
 text(T("v2.0 · Rust batch generation → validated Godot ArrayMesh","v2.0・Rust一括生成 → 検査済みGodot ArrayMesh"),50,607,37,cyan,true,1700)
 image("research-v2.0/results/captures/layered-angle.png",CGRect(x:250,y:130,width:780,height:550),50,635,780,420)
 image("research-v2.0/results/captures/sixteen-instances.png",CGRect(x:330,y:105,width:620,height:585),890,635,820,420)
 text(T("Layered crystal · actual Godot","層状結晶・Godot実描画"),75,1080,32,white,true,740)
 text(T("16 copies · one shared mesh reference","16個配置・同一メッシュ参照"),920,1080,32,white,true,790)
 text(T("81 Lean theorems · 49 Rust tests · 46 mesh outputs. Nonmanifold tick 190 rejected.","Lean 81定理・Rust 49テスト・46メッシュ。非多様体となる190時刻は拒否。"),50,1130,32,cyan,true,1700)
 footer("Batch generation and discrete playback; native Mac tested only. No calibrated physics or FPS guarantees.","一括生成・離散再生。Mac実機のみ検査。実物理校正・FPS保証なし。")
 save("05-adaptive-godot")
}
