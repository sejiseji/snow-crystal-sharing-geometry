// Exploratory finite-model parameter sweep; not a temperature/supersaturation calibration.
use scsg::*;use std::{fs::File,io::{Write,BufWriter}};
fn main(){
 let g=Grid::new(40,3).unwrap();let q=Quot::build(&g);
 for (name,vapor,mid,inner,steps) in [("fern-a",55,0,0,420),("fern-b",55,1,0,420),("fern-c",55,3,0,420),("fern-d",45,1,0,600),("fern-e",70,1,0,320),("fern-f",55,1,1,420)]{
  let p=profile([0,38,mid,inner,inner,inner,inner],0,Some(vapor));let mut a=g.seed(vapor*SCALE).unwrap();let m=mass(&a);let mut b=a.clone();let mut d=Delta::new(&g,&q,&a).unwrap();let o=Overrides::new();let mut flow=Flow::default();
  for t in 0..steps{let f=reference(&g,&a,&mut b,p,&o).unwrap();std::mem::swap(&mut a,&mut b);assert_eq!(f,d.step(p,&o).unwrap().flow);assert_eq!(a,d.expand());flow.add(f,1);assert_eq!(mass(&a),m+flow.net());if name=="fern-d"&&(t+1)%120==0&&(t+1)<steps{export(&g,&a,name,t+1);}}
  let occ:Vec<_>=g.points().iter().zip(&a).filter_map(|(p,c)|c.solid().then_some(*p)).collect();let r=occ.iter().map(|p|p.radius()).max().unwrap();let z=occ.iter().map(|p|p.2.abs()).max().unwrap();
  let fill=occ.len()as f64/(1+3*r*(r+1))as f64;
  println!("{name} v={vapor} p2={mid} p3+={inner} steps={steps} n={} r={r} z={z} fill={fill:.3} boundary={}",occ.len(),r==40||z==3);
  export(&g,&a,name,steps);
 }
}
fn export(g:&Grid,a:&[Cell],name:&str,steps:usize){
 let mut w=BufWriter::new(File::create(format!("results/{name}-{steps:04}.csv")).unwrap());writeln!(w,"q,r,z,vapor,ice,solid").unwrap();
 for (P(x,y,z),c) in g.points().iter().zip(a){writeln!(w,"{x},{y},{z},{},{},{}",c.vapor,c.ice,i32::from(c.solid())).unwrap();}
 let s=Surface::new(g,&a.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();let mut w=BufWriter::new(File::create(format!("results/{name}-{steps:04}.faces")).unwrap());for &(i,k)in s.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}
}
