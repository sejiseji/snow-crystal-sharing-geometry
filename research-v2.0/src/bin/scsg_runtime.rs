//! Local batch-to-live-mesh bridge. Bounded presets, no network, no system changes.
use scsg::{*,reversible::*,adaptive::*,dynamic_bank::*,lod::*,game_mesh::*};
use std::io::{BufWriter,Write};
fn export_mesh(w:&mut impl Write,m:&DrawMesh)->std::io::Result<()> {
 write!(w,"{{\"cells\":{},\"vertices\":[",m.cells)?;
 for(i,v)in m.vertices.iter().enumerate(){if i>0{write!(w,",")?}write!(w,"[{},{},{}]",v[0],v[1],v[2])?}
 write!(w,"],\"occupancy\":[")?;
 for(i,p)in m.occupancy.iter().enumerate(){if i>0{write!(w,",")?}write!(w,"[{},{},{}]",p.0,p.1,p.2)?}
 write!(w,"],\"triangles\":[")?;
 for(i,v)in m.triangles.iter().enumerate(){if i>0{write!(w,",")?}write!(w,"[{},{},{},{}]",v[0],v[1],v[2],v[3])?}
 write!(w,"]}}")
}
fn snapshot(g:&Grid,x:&[Cell],w:&mut impl Write,t:usize,phase:&str,mode:&str,f:Flow,first:bool)->Result<(),Box<dyn std::error::Error>> {
 let occ:Vec<_>=x.iter().map(|c|c.solid()).collect();let full=DrawMesh::build(g,&occ).map_err(|e|format!("full mesh at {t}: {e}"))?;
 let(mut bound,mut coarse)=(0,full.clone());
 if occ.iter().any(|&b|b){let mut lod=Lod::new(g,&occ)?;let c=lod.simplify(2)?;bound=c.max_graph_distance;coarse=DrawMesh::build(g,lod.current()).map_err(|e|format!("coarse mesh at {t}: {e}"))?;lod.restore();assert_eq!(lod.current(),occ);}
 if !first{write!(w,",")?}
 write!(w,"{{\"tick\":{t},\"phase\":\"{phase}\",\"mode\":\"{mode}\",\"supplied\":{},\"released\":{},\"lod_bound\":{bound},\"full\":",f.supplied,f.released)?;
 export_mesh(w,&full)?;write!(w,",\"coarse\":")?;export_mesh(w,&coarse)?;write!(w,"}}")?;
 Ok(())
}
fn single(w:&mut impl Write)->Result<(),Box<dyn std::error::Error>>{
 let g=Grid::new(38,4)?;let q=Quot::build(&g);let mut x=g.seed(53*SCALE)?;let mut y=x.clone();let mut a=Adaptive::new(&q,&x)?;
 let frames=[120,240,360,480,490,500,520,560,600,640];let mut count=0;
 for t in 0..640{
 let(p,label)=if t<480{(Phase::Grow(profile([0,38,1,0,0,0,0],0,Some(53))),"Grow")}else if t<520{(Phase::Thaw{rate:SCALE/8,reservoir:Some(0)},"Thaw")}else{(Phase::Grow(profile(PLATE,0,Some(74))),"Regrow")};
 let f=step(&g,&x,&mut y,p)?;let r=a.step(p)?;assert_eq!(r.flow,f);assert_eq!(a.expand(),y);std::mem::swap(&mut x,&mut y);
 if frames.contains(&(t+1)){snapshot(&g,&x,w,t+1,label,match r.mode{Mode::Direct=>"Direct",Mode::Delta=>"Delta",Mode::Orbit=>"Orbit"},f,count==0)?;count+=1;}
 }println!("PASS single {count} frames exact direct comparison");Ok(())
}
fn multi(w:&mut impl Write)->Result<(),Box<dyn std::error::Error>>{
 let g=Grid::new(38,4)?;let seeds=[P(-16,0,0),P(16,0,0),P(0,-16,0),P(0,16,0)];
 let ids=vec![vec![0,1],vec![2,3],vec![0,1,2,3]];let mut b=Bank::new(&g,53*SCALE,&seeds,&ids)?;
 let mut refs:Vec<_>=(0..ids.len()).map(|i|b.state(i).unwrap().to_vec()).collect();let frames=[50,100,150,160,180,200,220];let mut count=0;
 for t in 0..220{
 let(p,label)=if t<150{(Phase::Grow(profile([0,38,1,0,0,0,0],0,Some(68))),"Grow")}else if t<160{(Phase::Thaw{rate:SCALE/8,reservoir:Some(0)},"Thaw")}else{(Phase::Grow(profile(PLATE,0,Some(80))),"Regrow")};
 let r=b.step(p)?;for(i,x)in refs.iter_mut().enumerate(){let mut y=x.clone();assert_eq!(step(&g,x,&mut y,p)?,r.flows[i]);assert_eq!(&y,b.state(i).unwrap());*x=y}
 if frames.contains(&(t+1)){snapshot(&g,refs.last().unwrap(),w,t+1,label,"DMCS",*r.flows.last().unwrap(),count==0)?;count+=1}
 }println!("PASS multi {count} frames exact direct comparison");Ok(())
}
fn layered(w:&mut impl Write)->Result<Vec<usize>,Box<dyn std::error::Error>>{
 let g=Grid::new(23,20)?;let q=Quot::build(&g);let mut x=g.seed(120*SCALE)?;let mut y=x.clone();let mut a=Adaptive::new(&q,&x)?;
 let frames=[40,100,115,150,180,190,210];let mut count=0;let mut rejected=vec![];
 for t in 0..210{
 let(p,label)=if t<115{(Phase::Grow(profile(PLATE,0,Some(120))),"Facet growth")}else if t<180{(Phase::Grow(profile(COLUMN,38,Some(120))),"Axial growth")}else if t<190{(Phase::Thaw{rate:SCALE/8,reservoir:Some(0)},"Thaw")}else{(Phase::Grow(profile(COLUMN,20,Some(90))),"Regrow")};
 let f=step(&g,&x,&mut y,p)?;let r=a.step(p)?;assert_eq!(r.flow,f);assert_eq!(a.expand(),y);std::mem::swap(&mut x,&mut y);
 if frames.contains(&(t+1)){
 let occ:Vec<_>=x.iter().map(|c|c.solid()).collect();
 let checked=(||->Result<(),&'static str>{DrawMesh::build(&g,&occ)?;let mut l=Lod::new(&g,&occ)?;l.simplify(2)?;DrawMesh::build(&g,l.current())?;Ok(())})();
 if let Err(err)=checked{println!("REJECT layered step {}: {}",t+1,err);rejected.push(t+1);continue}
 snapshot(&g,&x,w,t+1,label,match r.mode{Mode::Direct=>"Direct",Mode::Delta=>"Delta",Mode::Orbit=>"Orbit"},f,count==0)?;count+=1;}

 }if count<3{return Err("too few valid layered snapshots".into())}println!("PASS layered {count} frames exact direct comparison");Ok(rejected)
}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=std::env::args().collect();
 if args.len()!=3||!["single","multi","layered"].contains(&args[1].as_str()){return Err("usage: scsg_runtime single|multi|layered output.json".into())}
 // Write to a sibling temporary file, then rename only after successful validation.
 let dest=std::path::PathBuf::from(&args[2]);let tmp=dest.with_extension("scsg-tmp");
 if tmp==dest{return Err("invalid output path".into())}
 let file=std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
 let mut w=BufWriter::new(file);
 let result=(||->Result<(),Box<dyn std::error::Error>>{
 write!(w,"{{\"version\":2,\"preset\":\"{}\",\"frames\":[",args[1])?;
 let rejected=match args[1].as_str(){"single"=>{single(&mut w)?;vec![]},"multi"=>{multi(&mut w)?;vec![]},_=>layered(&mut w)?};
 write!(w,"],\"rejected_ticks\":{:?}}}\n",rejected)?;w.flush()?;Ok(())})();
 drop(w);if let Err(e)=result{let _=std::fs::remove_file(&tmp);return Err(e)}
 std::fs::rename(tmp,dest)?;Ok(())
}
