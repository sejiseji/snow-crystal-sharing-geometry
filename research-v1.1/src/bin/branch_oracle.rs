use scsg::{*,branch::*};use std::{fs::File,io::{BufWriter,Write}};
fn main(){
 let g=Grid::new(4,2).unwrap();let q=Quot::build(&g);let x=g.seed(52*SCALE).unwrap();let mut b=BranchBank::new(&g,&q,&x,4,100_000).unwrap();
 let mut w=BufWriter::new(File::create("results/oracle-states.csv").unwrap());writeln!(w,"time,path,q,r,z,vapor,ice").unwrap();
 let mut l=BufWriter::new(File::create("results/oracle-ledger.csv").unwrap());writeln!(l,"time,path,supplied,released").unwrap();
 for t in 0..40{
  let cs:Vec<_>=(0..4).map(|i|{let p=if t<10{profile([0,38,1,0,0,0,0],0,Some(52))}else{match i{0=>profile(STAR,1,Some(70)),1=>profile(COLUMN,38,Some(45)),2=>profile(PLATE,0,None),_=>profile(BLOCK,15,Some(0))}};let mut o=Overrides::new();
   if t>=12&&t<30&&i==2{o.insert(g.index_of(P(4,0,0)).unwrap(),profile(STAR,1,Some(120)));o.insert(g.index_of(P(2,0,0)).unwrap(),profile(COLUMN,15,None));}Contract::new(p,o).unwrap()
  }).collect();
  b.step(&cs).unwrap();for i in 0..4{let x=b.expand(i).unwrap();for(P(q,r,z),c)in g.points().iter().zip(x){writeln!(w,"{},{i},{q},{r},{z},{},{}",t+1,c.vapor,c.ice).unwrap();}let f=b.ledger(i).unwrap();writeln!(l,"{},{i},{},{}",t+1,f.supplied,f.released).unwrap();}
 }
}
