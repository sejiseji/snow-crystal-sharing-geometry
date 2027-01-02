//! Full finite-state trace for an independently written Python oracle.
use std::io::{self,BufWriter,Write};
use scsg::{Cell, Grid, P, SCALE, MAX_VAPOR, THRESHOLD, Quot};
use scsg::reversible::{self, Phase};
use scsg::adaptive::Adaptive;
use scsg_subgroups::{fixture,orbit_indices,phase_at,Plans,State,Symmetry};
fn diff(c:Cell)->Cell{if c.solid(){Cell{vapor:0,ice:if c.ice==THRESHOLD{THRESHOLD+1}else{THRESHOLD}}}else{Cell{vapor:(c.vapor+101)%(MAX_VAPOR+1),ice:c.ice}}}
fn print_phase(out:&mut impl Write,t:usize,p:Phase)->io::Result<()>{
 match p{
  Phase::Grow(x)=>writeln!(out,"P {t} G {} {} {} {} {} {} {} {} {}",x.prism[0],x.prism[1],x.prism[2],x.prism[3],x.prism[4],x.prism[5],x.prism[6],x.basal,x.reservoir.map_or(-1,|x|x)),
  Phase::Thaw{rate,reservoir}=>writeln!(out,"P {t} T {rate} {}",reservoir.map_or(-1,|x|x)),
 }
}
fn run(out:&mut impl Write,label:&str,radius:i32,layers:i32,initial:Symmetry,seed:u64,staged:Option<Symmetry>)->io::Result<()>{
 let g=Grid::new(radius,layers).unwrap();let plans=Plans::new(&g).unwrap();let quotient=Quot::build(&g);
 let base=if staged.is_some(){g.seed(67*SCALE).unwrap()}else{fixture(&g,initial,seed)};
 let mut x=base.clone();let mut y=x.clone();let mut s=State::new(&plans,&x).unwrap();assert_eq!(s.mode(),initial);
 let mut acs=Adaptive::new(&quotient,&x).unwrap();
 writeln!(out,"CASE {label} {radius} {layers} {initial:?}")?;
 for (p,c) in g.points().iter().zip(&x){writeln!(out,"I {} {} {} {} {}",p.0,p.1,p.2,c.vapor,c.ice)?;}
 for t in 0..64{
  if let Some(sym)=staged{
   let mut edits=vec![];let p=P(radius-1,0,0);
   if t==3||t==45{let a=if t==3{sym}else if sym==Symmetry::C3{Symmetry::C2}else{Symmetry::C3};
    edits=orbit_indices(&g,p,a).unwrap().into_iter().map(|i|(i,diff(x[i]))).collect();
   }else if t==8||t==50{
    let a=g.index_of(P(radius-1,0,0)).unwrap();edits=vec![(a,diff(x[a]))];
   }else if t==36{
    edits=x.iter().enumerate().filter_map(|(i,&c)|(c!=base[i]).then_some((i,base[i]))).collect();
   }
   if !edits.is_empty(){
    let m=scsg::mass(&x);let r=s.edit_many(&edits).unwrap();let mut ad=0;
    writeln!(out,"E {t} {} {:?} {:?} {} {} {}",edits.len(),r.before,r.after,r.mass_delta,r.inspected,r.written)?;
    for (i,c) in edits{writeln!(out,"D {i} {} {}",c.vapor,c.ice)?;x[i]=c;ad+=acs.edit(i,c).unwrap()}
    assert_eq!(r.mass_delta,scsg::mass(&x)-m);assert_eq!(ad,r.mass_delta);assert_eq!(s.expand(),x);
   }
   if t==36{let (a,b)=s.recertify();assert_eq!(b,Symmetry::C6);writeln!(out,"R {t} {a:?} {b:?}")?;}
  }
  let p=phase_at(t);print_phase(out,t,p)?;
  let m=scsg::mass(&x);let f=reversible::step(&g,&x,&mut y,p).unwrap();
  let r=s.step(p).unwrap();let r2=acs.step(p).unwrap();
  assert_eq!(r.flow,f);assert_eq!(r2.flow,f);assert_eq!(s.expand(),y);assert_eq!(acs.expand(),y);assert_eq!(scsg::mass(&y),m+f.net());
  writeln!(out,"S {t} {:?} {} {} {} {} {:?}",r.mode,r.evaluated,f.supplied,f.released,s.mass(),r2.mode)?;
  for c in &y{writeln!(out,"X {} {}",c.vapor,c.ice)?;}
  std::mem::swap(&mut x,&mut y);
 }
 writeln!(out,"END")?;Ok(())
}
fn main()->io::Result<()>{
 let mut out=BufWriter::new(io::stdout().lock());
 for (k,(r,l)) in [(3,0),(4,1),(5,2)].into_iter().enumerate(){
    for s in Symmetry::ALL{run(&mut out,&format!("dense_{k}_{s:?}"),r,l,s,20270103+(17*k)as u64,None)?;}
 }
 run(&mut out,"edited_c3",4,1,Symmetry::C6,4,Some(Symmetry::C3))?;
 run(&mut out,"edited_c2",5,2,Symmetry::C6,5,Some(Symmetry::C2))?;
 Ok(())
}
