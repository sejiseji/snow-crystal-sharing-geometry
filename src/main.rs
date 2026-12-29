use scsg::*;
use std::{fs::File,io::{BufWriter,Write},time::Instant};
fn export(g:&Grid,x:&[Cell],name:&str,t:usize){
 let mut w=BufWriter::new(File::create(format!("results/{name}-{t:04}.csv")).unwrap());
 writeln!(w,"q,r,z,vapor,ice,solid").unwrap();
 for(P(a,b,c),s)in g.points().iter().zip(x){writeln!(w,"{a},{b},{c},{},{},{}",s.vapor,s.ice,i32::from(s.solid())).unwrap()}
}
fn env(name:&str,t:usize)->Profile{
 match name{
 "thin"=>profile(PLATE,0,Some(78)),
 "needle"=>profile(COLUMN,38,Some(120)),
 "low"=>profile(STAR,1,Some(52)),
 "high"=>profile(STAR,1,Some(90)),
 "history"=>if t<65{profile(COLUMN,38,Some(120))}else{profile(PLATE,0,Some(120))},
 "reverse"=>if t<115{profile(PLATE,0,Some(120))}else{profile(COLUMN,38,Some(120))},
 "local"=>profile(STAR,1,Some(72)),
 "closed"=>profile(STAR,1,None),
 "open"=>profile(STAR,1,Some(72)),
 "drain"=>profile(STAR,1,Some(0)),
 _=>unreachable!()
 }
}
fn locals(g:&Grid,name:&str,t:usize)->Overrides{
 let mut o=Overrides::new();
 if name=="local"&&(15..55).contains(&t){
  // asymmetric local material attachment and boundary supply, shared baseline remains valid.
  for (i,p) in g.points().iter().enumerate(){if p.0>=3&&p.0<=5&&p.1==0&&p.2==0{o.insert(i,profile(COLUMN,15,Some(30)));}}
  let (r,_)=g.bounds();o.insert(g.index_of(P(r,0,0)).unwrap(),profile(STAR,1,Some(5)));
 }
 o
}
fn run(name:&str,r:i32,z:i32,initial:i64,steps:usize,frames:&[usize]){
 let g=Grid::new(r,z).unwrap();let q=Quot::build(&g);
 let mut x=g.seed(initial*SCALE).unwrap();let mut out=x.clone();
 let initial_mass=mass(&x);
 let mut sparse=Delta::new(&g,&q,&x).unwrap();let mut auto=Engine::new(&g,&q,&x).unwrap();
 let mut surface=Surface::new(&g,&x.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();
 let mut ledger=Flow::default();let mut eval=0;let mut auto_eval=0;let mut maxdelta=0;let mut maxfront=0;let mut first_direct=None;
 for t in 0..steps{
  let p=env(name,t);let o=locals(&g,name,t);
  let f=reference(&g,&x,&mut out,p,&o).unwrap();std::mem::swap(&mut x,&mut out);
  let rep=sparse.step(p,&o).unwrap();let ar=auto.step(p,&o).unwrap();
  assert_eq!(f,rep.flow,"ledger mismatch {name} {t}");assert_eq!(f,ar.flow);
  assert_eq!(x,sparse.expand(),"sparse mismatch {name} {t}");assert_eq!(x,auto.expand(),"adaptive mismatch {name} {t}");
  ledger.add(f,1);assert_eq!(mass(&x),initial_mass+ledger.net());assert_eq!(sparse.mass(),mass(&x));
  eval+=rep.evaluated;auto_eval+=ar.evaluated;maxdelta=maxdelta.max(rep.exceptions);maxfront=maxfront.max(rep.frontier);
  if auto.mode()=="direct"&&first_direct.is_none(){first_direct=Some(t+1);}
  if frames.contains(&(t+1)){
   export(&g,&x,name,t+1);
   let patch=surface.advance_snapshot(&x).unwrap();assert!(surface.verify());
   let mut w=BufWriter::new(File::create(format!("results/{name}-{:04}.faces",t+1)).unwrap());
   for &(i,k) in surface.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}
   println!("SURFACE {name} t={} total={} added={} removed={} touched={} full={}",t+1,surface.faces().len(),patch.added.len(),patch.removed.len(),patch.touched,g.points().len());
  }
 }
 let occ:Vec<P>=g.points().iter().zip(&x).filter(|(_,s)|s.solid()).map(|(p,_)|*p).collect();
 let rad=occ.iter().map(|p|p.radius()).max().unwrap();let ht=occ.iter().map(|p|p.2.abs()).max().unwrap();
 println!("PASS {name} cells={} reps={} steps={steps} solid={} r={rad} z={ht} contact={} supplied={} released={} direct_evals={} delta_evals={eval} auto_evals={auto_eval} max_overrides={maxdelta} max_frontier={maxfront} switched={first_direct:?}",x.len(),q.representative_count(),occ.len(),rad==r||ht==z,ledger.supplied,ledger.released,x.len()*steps);
}
fn main(){
 for(name,r,z,v,n)in [("thin",34,5,78,360),("needle",12,35,120,160),("low",38,4,52,500),("high",38,4,90,350),("history",23,20,120,180),("reverse",23,20,120,180),("local",23,5,72,180),("closed",10,4,72,80),("open",10,4,72,80),("drain",10,4,72,80)]{
 let frames=if name=="thin"{vec![60,120,180,240,300,360]}else if name=="low"{vec![100,200,300,400,500]}else{vec![n]};
 run(name,r,z,v,n,&frames);
 }
 let g=Grid::new(7,4).unwrap();let q=Quot::build(&g);let mut f=g.seed(72*SCALE).unwrap();let mut out=f.clone();let mut d=Delta::new(&g,&q,&f).unwrap();
 // Tiny oracle export; fixed custom schedule recorded in oracle.py.
 let mut trace=BufWriter::new(File::create("results/oracle-trace.txt").unwrap());
 for t in 0..60{let p=if t<20{profile(COLUMN,18,Some(80))}else if t<40{profile(PLATE,0,Some(0))}else{profile(STAR,1,None)};let mut o=Overrides::new();if(12..36).contains(&t){o.insert(g.index_of(P(7,0,0)).unwrap(),profile(STAR,1,Some(115)));o.insert(g.index_of(P(3,0,0)).unwrap(),profile(COLUMN,30,None));}
 let a=reference(&g,&f,&mut out,p,&o).unwrap();std::mem::swap(&mut f,&mut out);assert_eq!(d.step(p,&o).unwrap().flow,a);assert_eq!(d.expand(),f);writeln!(trace,"{},{},{},{}",t+1,a.supplied,a.released,mass(&f)).unwrap();}
 export(&g,&f,"oracle",60);
 let surface=Surface::new(&g,&f.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();let mut w=BufWriter::new(File::create("results/oracle-0060.faces").unwrap());for &(i,k) in surface.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}
 let g=Grid::new(32,6).unwrap();let q=Quot::build(&g);let p=profile(STAR,1,Some(72));let o=Overrides::new();let x=g.seed(72*SCALE).unwrap();
 for local in [false,true]{
 let mut timings=vec![];for k in 0..9{
  let t=Instant::now();let mut direct=Engine::direct(&g,&x).unwrap();let prep_d=t.elapsed().as_secs_f64()*1000.;
  let t=Instant::now();let q2=Quot::build(&g);let mut d=Delta::new(&g,&q2,&x).unwrap();let prep_s=t.elapsed().as_secs_f64()*1000.;
  let t=Instant::now();let mut adaptive=Engine::new(&g,&q,&x).unwrap();let prep_a=t.elapsed().as_secs_f64()*1000.;
  let mut os=vec![o.clone();140];if local{for t in 15..95{for k in 3..12{os[t].insert(g.index_of(P(k,0,0)).unwrap(),profile(COLUMN,25,Some(30)));}if t>50{for i in (0..g.points().len()).step_by(4){os[t].insert(i,profile(BLOCK,9,Some(5)));}}}}
  let dd=|d:&mut Engine|{let t=Instant::now();for o in &os{d.step(p,o).unwrap();}t.elapsed().as_secs_f64()*1000.};
  let ss=|d:&mut Delta|{let t=Instant::now();for o in &os{d.step(p,o).unwrap();}t.elapsed().as_secs_f64()*1000.};
  let(a,b,c)=if k%2==0{(dd(&mut direct),ss(&mut d),dd(&mut adaptive))}else{let c=dd(&mut adaptive);let b=ss(&mut d);(dd(&mut direct),b,c)};
  assert_eq!(direct.expand(),d.expand());assert_eq!(direct.expand(),adaptive.expand());timings.push((a,b,c,prep_d,prep_s,prep_a));println!("timing local={local} {k} direct_ms={a:.3} shared_ms={b:.3} adaptive_ms={c:.3} setup_direct={prep_d:.3} setup_quotient_shared={prep_s:.3} setup_cached_adaptive={prep_a:.3} mode={}",adaptive.mode());
 }
 for j in 0..6{let mut a:Vec<f64>=timings.iter().map(|x|match j{0=>x.0,1=>x.1,2=>x.2,3=>x.3,4=>x.4,_=>x.5}).collect();a.sort_by(f64::total_cmp);print!("median_{j}={:.3} ",a[4]);}println!("local={local}");
 }
}
