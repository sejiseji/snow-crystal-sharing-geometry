use scsg::{*,reversible::*,dynamic_bank::*};
use std::{fs::File,io::{BufWriter,Write},time::Instant};
fn phase(t:usize,small:bool)->Phase{
 if small{if t<30{Phase::Grow(profile([0,38,1,0,0,0,0],0,Some(68)))}else if t<40{Phase::Thaw{rate:SCALE/8,reservoir:Some(0)}}else{Phase::Grow(profile(PLATE,0,Some(85)))}}
 else{if t<150{Phase::Grow(profile([0,38,1,0,0,0,0],0,Some(68)))}else if t<160{Phase::Thaw{rate:SCALE/8,reservoir:Some(0)}}else{Phase::Grow(profile(PLATE,0,Some(80)))}}
}
fn run(small:bool){
 let (g,seeds,steps)=if small{(Grid::new(9,2).unwrap(),vec![P(-5,0,0),P(0,0,0),P(5,0,0)],60)}else{(Grid::new(38,4).unwrap(),vec![P(-16,0,0),P(16,0,0),P(0,-16,0),P(0,16,0)],220)};
 let ids:Vec<Vec<usize>>=(1..(1usize<<seeds.len())).map(|m|(0..seeds.len()).filter(|i|m&(1<<i)!=0).collect()).collect();
 let ts=Instant::now();let mut bank=Bank::new(&g,53*SCALE,&seeds,&ids).unwrap();let setup=ts.elapsed().as_secs_f64();
 let mut refs:Vec<_>=(0..ids.len()).map(|i|bank.state(i).unwrap().to_vec()).collect();
 let mut trace=BufWriter::new(File::create(if small{"results/oracle.csv"}else{"results/trace.csv"}).unwrap());
 writeln!(trace,"t,q,r,z,vapor,ice,supplied,released").unwrap();let mut full=0;let mut base=0;let mut corr=0;let mut dt=0.;let mut st=0.;
 for t in 0..steps{let p=phase(t,small);let now=Instant::now();let r=bank.step(p).unwrap();st+=now.elapsed().as_secs_f64();base+=r.independent_evals;corr+=r.correction_evals;full+=r.full_evals;
 for (i,x) in refs.iter_mut().enumerate(){let mut y=x.clone();let now=Instant::now();let f=step(&g,x,&mut y,p).unwrap();dt+=now.elapsed().as_secs_f64();assert_eq!(r.flows[i],f);assert_eq!(&y,bank.state(i).unwrap());*x=y}
 let x=refs.last().unwrap();let f=r.flows.last().unwrap();
 if small {for(P(a,b,c),s)in g.points().iter().zip(x){writeln!(trace,"{},{a},{b},{c},{},{},{},{}",t+1,s.vapor,s.ice,f.supplied,f.released).unwrap();}}
 else {let n=x.iter().filter(|c|c.solid()).count();writeln!(trace,"{},0,0,0,{n},{},{},{}",t+1,r.correction_evals,f.supplied,f.released).unwrap();
 if [100,150,160,220].contains(&(t+1)){
 let name=format!("multi-{:04}",t+1);let mut w=BufWriter::new(File::create(format!("results/{name}.csv")).unwrap());writeln!(w,"q,r,z,vapor,ice,solid").unwrap();for(P(a,b,c),s)in g.points().iter().zip(x){writeln!(w,"{a},{b},{c},{},{},{}",s.vapor,s.ice,i32::from(s.solid())).unwrap();}
 let s=Surface::new(&g,&x.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();let mut w=BufWriter::new(File::create(format!("results/{name}.faces")).unwrap());for &(i,k) in s.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}println!("{name}: solid={n}, correction={}",r.correction_evals)
 }}
 }
 println!("PASS small={small} cells={} scenarios={} steps={steps} all_states={} full_evals={full} base_evals={base} correction_evals={corr} setup_ms={:.3} direct_step_ms={:.3} bank_step_ms={:.3}",g.points().len(),ids.len(),g.points().len()*ids.len()*steps,setup*1000.,dt*1000.,st*1000.);
}
fn main(){run(true);run(false)}
