use scsg::{Cell,Grid,P,SCALE,MAX_VAPOR,THRESHOLD,Flow,Quot};
use scsg::reversible;
use scsg_subgroups::{fixture,phase_at,Plans,State as Subgroup,Symmetry};
use scsg_equitable::{Topology,State};
use std::time::Instant;
fn ms(t:Instant)->f64{t.elapsed().as_secs_f64()*1000.}
fn reflection(g:&Grid,x:&[Cell],kind:u8)->Vec<Cell>{
 g.points().iter().map(|&p|{
 let mut q=p;if kind&1!=0{q=q.min(P(p.1,p.0,p.2));}if kind&2!=0{q=q.min(P(q.0,q.1,-q.2));}
 x[g.index_of(q).unwrap()]
 }).collect()
}
fn compare(g:&Grid,x:&[Cell],steps:usize,edits:bool)->usize{
 let top=Topology::new(g);let mut a=State::new(&top,x).unwrap();let(mut b,mut c)=(x.to_vec(),x.to_vec());let n=b.len();
 for t in 0..steps{
  if edits&&t%7==0{
   let i=(t*73+1)%n;let value=Cell{vapor:(t as i64*299+33)%(MAX_VAPOR+1),ice:0};
   let old=scsg::mass(&b);b[i]=value;assert_eq!(a.edit_many(&[(i,value)]).unwrap(),scsg::mass(&b)-old);assert_eq!(a.expand(),b);
   assert!(a.edit_many(&[(i,value),(i,value)]).is_err());assert_eq!(a.expand(),b);
   assert!(a.edit_many(&[(n,value)]).is_err());assert_eq!(a.expand(),b);
  }
  let p=phase_at(t);let old=scsg::mass(&b);let f=reversible::step(g,&b,&mut c,p).unwrap();assert_eq!(a.step(p).unwrap(),f);assert_eq!(a.expand(),c);assert_eq!(a.mass(),old+f.net());std::mem::swap(&mut b,&mut c);
 }
 n*steps*2
}
fn main(){
 let mut comparisons=0;let mut cases=0;
 for r in 1..=5{for z in [0,1,3]{let g=Grid::new(r,z).unwrap();for sym in Symmetry::ALL{
  let x=fixture(&g,sym,11);for k in 0..4{let y=reflection(&g,&x,k);comparisons+=compare(&g,&y,24,true);cases+=1;}
 }}}
 println!("checks,{cases},{comparisons}");
 // Actual typed distinctions: same total number of solid neighbors, different axes, different growth.
 let g=Grid::new(3,2).unwrap();let mut x=vec![Cell{vapor:80*SCALE,ice:0};g.points().len()];
 for p in [P(-1,0,0),P(2,0,1)]{x[g.index_of(p).unwrap()]=Cell{vapor:0,ice:THRESHOLD};}
 let mut y=x.clone();reversible::step(&g,&x,&mut y,scsg::reversible::Phase::Grow(scsg::profile(scsg::PLATE,1,None))).unwrap();
 assert_ne!(y[g.index_of(P(0,0,0)).unwrap()],y[g.index_of(P(2,0,0)).unwrap()]);
 let g=Grid::new(32,6).unwrap();let n=g.points().len();let top=Topology::new(&g);let plans=Plans::new(&g).unwrap();let _q=Quot::build(&g);
 let x=fixture(&g,Symmetry::C1,17);
 let mut cases=vec![];
 for (name,k) in [("dense_C1",0),("dense_mirror",1),("dense_z",2),("dense_mirror_z",3)]{cases.push((name,reflection(&g,&x,k),96));}
 cases.push(("dense_C6",fixture(&g,Symmetry::C6,17),96));cases.push(("uniform_seed",g.seed(67*SCALE).unwrap(),96));
 let mut sparse=g.seed(67*SCALE).unwrap();sparse[g.index_of(P(17,0,0)).unwrap()].vapor+=101;cases.push(("sparse_edit",sparse,12));
 println!("name,repeat,method,cells,steps,classes,rounds,inspections,setup_ms,hot_ms,payload_bytes,top_bytes");
 for(name,x,steps)in cases {
  for k in 0..6{let mut results=Vec::new();
   for j in 0..3{let method=(j+k)%3;let now=Instant::now();
    let (end,flow,classes,rounds,inspections,setup,hot,bytes,tbytes)=match method{
     0=>{let(mut a,mut b)=(x.clone(),x.clone());let setup=ms(now);let start=Instant::now();let mut flow=Flow::default();for t in 0..steps{flow.add(reversible::step(&g,&a,&mut b,phase_at(t)).unwrap(),1);std::mem::swap(&mut a,&mut b);}let hot=ms(start);(a,flow,n,0,0,setup,hot,n*32,0)},
     1=>{let mut a=Subgroup::new(&plans,&x).unwrap();let setup=ms(now);let start=Instant::now();let mut flow=Flow::default();for t in 0..steps{flow.add(a.step(phase_at(t)).unwrap().flow,1);}let hot=ms(start);(a.expand(),flow,a.represented_cells(),0,0,setup,hot,a.state_payload_bytes(),plans.topology_payload_bytes())},
     _=>{let mut a=State::new(&top,&x).unwrap();let setup=ms(now);let start=Instant::now();let mut flow=Flow::default();for t in 0..steps{flow.add(a.step(phase_at(t)).unwrap(),1);}let hot=ms(start);(a.expand(),flow,a.count(),a.rounds,a.inspections,setup,hot,a.bytes(),top.bytes())}
    };
    println!("{name},{k},{method},{n},{steps},{classes},{rounds},{inspections},{setup},{hot},{bytes},{tbytes}");
    results.push((end,flow));
   }
   assert_eq!(results[0],results[1]);assert_eq!(results[1],results[2]);
  }
  // independently compare every frame, not just final and cumulative ledger
  comparisons+=compare(&g,&x,steps,false);
 }
 println!("checks_total,{comparisons}");
 let start=Instant::now();for _ in 0..7{std::hint::black_box(Topology::new(&g));}println!("topology_mean_ms,{}",ms(start)/7.);
}
