use scsg::{*,reversible::*,adaptive::*};
use std::{fs::File,io::{BufWriter,Write},time::Instant};
fn run(small:bool){
 let (rad,z,steps)=if small{(8,2,64)}else{(38,4,260)};
 let g=Grid::new(rad,z).unwrap();let q=Quot::build(&g);
 let mut x=g.seed(53*SCALE).unwrap();let mut y=x.clone();let mut a=Adaptive::new(&q,&x).unwrap();let mut counts=[0;3];let mut eval=0;let mut dt=0.;let mut at=0.;
 let mut trace=BufWriter::new(File::create(if small{"results/oracle.csv"}else{"results/trace.csv"}).unwrap());
 writeln!(trace,"t,q,r,z,vapor,ice,supplied,released").unwrap();
 for t in 0..steps{
 let thin=small&&t==8||!small&&t==80;let dense=small&&t==16||!small&&t==120;let reset=small&&t==40||!small&&t==184;
 if thin{let i=g.index_of(P(rad-2,0,0)).unwrap();x[i].vapor=(x[i].vapor+1).min(MAX_VAPOR);a.edit(i,x[i]).unwrap();}
 if dense{for(i,c)in x.iter_mut().enumerate(){if !c.solid(){c.vapor=(i%512)as i64*SCALE;a.edit(i,*c).unwrap();}}}
 if reset{let fresh=g.seed(53*SCALE).unwrap();for(i,c)in fresh.into_iter().enumerate(){a.edit(i,c).unwrap();x[i]=c}}
 let p=if t%12>=10{Phase::Thaw{rate:SCALE/8,reservoir:Some(0)}}else{Phase::Grow(profile([0,38,1,0,0,0,0],0,Some(53)))};
 let start=Instant::now();let f=step(&g,&x,&mut y,p).unwrap();dt+=start.elapsed().as_secs_f64();let start=Instant::now();let r=a.step(p).unwrap();at+=start.elapsed().as_secs_f64();
 assert_eq!(r.flow,f);assert_eq!(a.expand(),y);std::mem::swap(&mut x,&mut y);eval+=r.evaluations;let mode=match r.mode{Mode::Direct=>0,Mode::Orbit=>1,Mode::Delta=>2};counts[mode]+=1;
 if small{for(P(a,b,c),s)in g.points().iter().zip(&x){writeln!(trace,"{},{a},{b},{c},{},{},{},{}",t+1,s.vapor,s.ice,f.supplied,f.released).unwrap();}}
 else{writeln!(trace,"{},{mode},{},{},{},{},{},{}",t+1,r.evaluations,r.frontier,x.iter().filter(|c|c.solid()).count(),mass(&x),f.supplied,f.released).unwrap();
 if [80,120,183,260].contains(&(t+1)){
 let name=format!("adaptive-{:04}",t+1);let mut w=BufWriter::new(File::create(format!("results/{name}.csv")).unwrap());writeln!(w,"q,r,z,vapor,ice,solid").unwrap();for(P(a,b,c),s)in g.points().iter().zip(&x){writeln!(w,"{a},{b},{c},{},{},{}",s.vapor,s.ice,i32::from(s.solid())).unwrap();}
 let surface=Surface::new(&g,&x.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();let mut w=BufWriter::new(File::create(format!("results/{name}.faces")).unwrap());for &(i,k) in surface.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}println!("snapshot {name} mode={:?} cells={}",r.mode,x.iter().filter(|c|c.solid()).count());
 }}
 }
 assert!(counts.iter().all(|&c|c>0));println!("PASS small={small} cells={} steps={steps} modes direct/orbit/delta={counts:?} direct_evals={} adaptive_evals={eval} checked_direct_step_ms={:.3} adaptive_step_ms={:.3}",g.points().len(),g.points().len()*steps,dt*1000.,at*1000.)
}
fn main(){run(true);run(false)}
