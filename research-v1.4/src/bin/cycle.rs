use scsg::{*,reversible::*};
use std::{fs::File,io::{BufWriter,Write},time::Instant};
fn phase(t:usize,scale:usize)->Phase{
 if t<scale {Phase::Grow(profile([0,38,1,0,0,0,0],0,Some(53)))}
 else if t<scale+scale/12 {Phase::Thaw{rate:SCALE/8,reservoir:Some(0)}}
 else {Phase::Grow(profile([0,38,9,3,3,3,3],0,Some(74)))}
}
fn run(radius:i32,layers:i32,scale:usize,oracle:bool){
 let g=Grid::new(radius,layers).unwrap();let q=Quot::build(&g);
 let mut x=g.seed(53*SCALE).unwrap();let mut y=x.clone();let mut shared=Shared::new(&q,&x).unwrap();let mut mesh=Surface::new(&g,&x.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();
 let mut trace=BufWriter::new(File::create(if oracle{"results/oracle.csv"}else{"results/trace.csv"}).unwrap());
 writeln!(trace,"t,q,r,z,vapor,ice,supplied,released").unwrap();
 let total=mass(&x);let mut ledger=Flow::default();let mut dt=0.;let mut st=0.;let mut prev=7;
 for t in 0..scale+scale/12+scale/2{
  let p=phase(t,scale);let start=Instant::now();let f=step(&g,&x,&mut y,p).unwrap();dt+=start.elapsed().as_secs_f64();let start=Instant::now();let rep=shared.step(p).unwrap();st+=start.elapsed().as_secs_f64();
  assert_eq!(rep.flow,f);assert_eq!(shared.expand(),y);ledger.add(f,1);assert_eq!(mass(&y),total+ledger.net());std::mem::swap(&mut x,&mut y);
  let delta=mesh.replace_snapshot(&x).unwrap();assert!(mesh.verify());
  if oracle {for(P(a,b,c),s)in g.points().iter().zip(&x){writeln!(trace,"{},{a},{b},{c},{},{},{},{}",t+1,s.vapor,s.ice,f.supplied,f.released).unwrap();}}
  let n=x.iter().filter(|c|c.solid()).count();if !oracle{writeln!(trace,"{},0,0,0,{},{},{},{}",t+1,n,delta.added.len(),f.supplied,f.released).unwrap();}
  if matches!(p,Phase::Thaw{..}){assert!(n<=prev)}prev=n;
  if !oracle && [scale,scale+scale/48,scale+scale/24,scale+scale/12,scale+scale/12+scale/4,scale+scale/12+scale/2].contains(&(t+1)){
   let name=format!("cycle-{:04}",t+1);
   let mut w=BufWriter::new(File::create(format!("results/{name}.csv")).unwrap());writeln!(w,"q,r,z,vapor,ice,solid").unwrap();for(P(a,b,c),s)in g.points().iter().zip(&x){writeln!(w,"{a},{b},{c},{},{},{}",s.vapor,s.ice,i32::from(s.solid())).unwrap();}
   let mut w=BufWriter::new(File::create(format!("results/{name}.faces")).unwrap());for &(i,k) in mesh.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}
   println!("snapshot {name} cells={n} faces={} patch_added={} patch_removed={}",mesh.faces().len(),delta.added.len(),delta.removed.len());
  }
 }
 println!("PASS radius={radius}, oracle={oracle}, cells={} reps={} direct_step_ms={:.3} shared_step_ms={:.3}, supply={} release={}",g.points().len(),q.representative_count(),dt*1000.,st*1000.,ledger.supplied,ledger.released);
}
fn main(){run(5,2,72,true);run(38,4,480,false)}
