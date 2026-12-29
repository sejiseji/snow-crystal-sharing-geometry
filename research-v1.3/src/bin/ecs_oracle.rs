use scsg::{*,composition::*};use std::{fs::File,io::{Write,BufWriter}};
fn main(){
 let g=Grid::new(7,2).unwrap();let p=profile([0,38,1,0,0,0,0],1,Some(55));let v=55*SCALE;
 let a=SingleCache::build(&g,P(-3,0,0),v,p,60).unwrap();let b=SingleCache::build(&g,P(3,0,0),v,p,60).unwrap();let mut c=Composition::new(&g,&a,&b).unwrap();
 let mut rows=BufWriter::new(File::create("results/oracle-states.csv").unwrap());writeln!(rows,"time,world,q,r,z,vapor,ice").unwrap();
 let mut trace=BufWriter::new(File::create("results/oracle-ledger.csv").unwrap());writeln!(trace,"time,world,supplied,released,mass").unwrap();
 for t in 1..=60{
  let c_rep=c.step().unwrap();let values=[a.expand(t).unwrap(),b.expand(t).unwrap(),c.state().to_vec()];
  for (i,x)in values.into_iter().enumerate(){let f=match i{0=>a.flow(t).unwrap(),1=>b.flow(t).unwrap(),_=>c_rep.flow};
   writeln!(trace,"{t},{i},{},{},{}",f.supplied,f.released,mass(&x)).unwrap();
   for(P(q,r,z),s)in g.points().iter().zip(x){writeln!(rows,"{t},{i},{q},{r},{z},{},{}",s.vapor,s.ice).unwrap();}
  }
 }
}
