use scsg::{*,lod::*};
use std::{fs::{self,File},io::{BufWriter,Write},time::Instant};
fn main(){
 let g=Grid::new(38,4).unwrap();
 for name in ["fern","multi"]{
 let mut x=vec![false;g.points().len()];for row in fs::read_to_string(format!("fixtures/{name}.csv")).unwrap().lines(){let p:Vec<i32>=row.split(',').map(|s|s.parse().unwrap()).collect();let i=g.index_of(P(p[0],p[1],p[2])).unwrap();assert!(!x[i]);x[i]=true}
 let mut l=Lod::new(&g,&x).unwrap();let mut last=x.clone();
 for k in [0,1,2,4,8]{let t=Instant::now();let c=l.simplify(k).unwrap();let elapsed=t.elapsed().as_secs_f64()*1e3;let y=l.current();assert!(y.iter().zip(&last).all(|(a,b)|!*a||*b));last=y.to_vec();
 let file=format!("{name}-{k:04}");
 let mut w=BufWriter::new(File::create(format!("results/{file}.csv")).unwrap());writeln!(w,"q,r,z,vapor,ice,solid").unwrap();for (P(a,b,c),&occupied) in g.points().iter().zip(y){writeln!(w,"{a},{b},{c},0,{},{}",if occupied{THRESHOLD}else{0},i32::from(occupied)).unwrap();}
 let s=Surface::new(&g,y).unwrap();let mut w=BufWriter::new(File::create(format!("results/{file}.faces")).unwrap());for &(i,k) in s.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}
 println!("{file} solid={} faces={} certificate={c:?} construction_ms={elapsed:.3}",y.iter().filter(|&&s|s).count(),s.faces().len());
 }
 l.restore();assert_eq!(l.current(),x);println!("PASS restore {name}");
 }
}
