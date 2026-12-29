//! Snow Crystal Sharing Geometry — finite integer model, not a physical calibration.
use std::collections::{HashMap,BTreeMap};
pub const SCALE:i64=256;
pub const MAX_VAPOR:i64=512*SCALE;
pub const THRESHOLD:i64=220*SCALE;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)]
pub struct P(pub i32,pub i32,pub i32);
impl P{
 pub fn rot(self)->Self{Self(-self.1,self.0+self.1,self.2)}
 pub fn radius(self)->i32{self.0.abs().max(self.1.abs()).max((self.0+self.1).abs())}
 pub fn ns(self)->[P;8]{let P(q,r,z)=self;[P(q+1,r,z),P(q,r+1,z),P(q-1,r+1,z),P(q-1,r,z),P(q,r-1,z),P(q+1,r-1,z),P(q,r,z+1),P(q,r,z-1)]}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Cell{pub vapor:i64,pub ice:i64}
impl Cell{
 pub fn solid(self)->bool{self.ice>=THRESHOLD}
 pub fn mass(self)->i64{self.vapor+self.ice}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Profile{pub prism:[i64;7],pub basal:i64,pub reservoir:Option<i64>}
impl Profile{
 pub fn valid(self)->bool{self.prism[0]==0&&self.prism.iter().all(|r|(0..=64*SCALE).contains(r))&&(0..=64*SCALE).contains(&self.basal)&&self.reservoir.map_or(true,|r|(0..=MAX_VAPOR).contains(&r))}
}
pub const fn profile(p:[i64;7],b:i64,reservoir:Option<i64>)->Profile{
 Profile{prism:[p[0].saturating_mul(SCALE),p[1].saturating_mul(SCALE),p[2].saturating_mul(SCALE),p[3].saturating_mul(SCALE),p[4].saturating_mul(SCALE),p[5].saturating_mul(SCALE),p[6].saturating_mul(SCALE)],basal:b.saturating_mul(SCALE),reservoir:match reservoir{Some(v)=>Some(v.saturating_mul(SCALE)),None=>None}}
}
pub const PLATE:[i64;7]=[0,38,9,3,3,3,3];
pub const COLUMN:[i64;7]=[0,1,1,1,1,1,1];
pub const BLOCK:[i64;7]=[0,15,15,15,15,15,15];
pub const STAR:[i64;7]=[0,38,9,3,3,3,3];
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Flow{pub supplied:i64,pub released:i64}
impl Flow{
 pub fn net(self)->i64{self.supplied-self.released}
 pub fn add(&mut self,f:Flow,n:i64){self.supplied+=f.supplied*n;self.released+=f.released*n;}
}
pub struct Grid{points:Vec<P>,index:HashMap<P,usize>,adj:Vec<[Option<usize>;8]>,radius:i32,layers:i32}
impl Grid{
 pub fn points(&self)->&[P]{&self.points}
 pub fn index_of(&self,p:P)->Option<usize>{self.index.get(&p).copied()}
 pub fn bounds(&self)->(i32,i32){(self.radius,self.layers)}
 pub fn new(radius:i32,layers:i32)->Result<Self,&'static str>{
  if !(1..=64).contains(&radius)||!(0..=40).contains(&layers){return Err("grid outside bounded domain")}
  let count=(1+3*radius as usize*(radius as usize+1))*(2*layers as usize+1);
  if count>500_000{return Err("grid cell budget exceeded")}
  let mut points=Vec::with_capacity(count);for z in -layers..=layers{for q in -radius..=radius{for r in -radius..=radius{let p=P(q,r,z);if p.radius()<=radius{points.push(p);}}}}
  let index:HashMap<_,_>=points.iter().copied().enumerate().map(|(i,p)|(p,i)).collect();
  let adj=points.iter().map(|p|p.ns().map(|n|index.get(&n).copied())).collect();
  Ok(Self{points,index,adj,radius,layers})
 }
 pub fn seed(&self,vapor:i64)->Result<Vec<Cell>,&'static str>{
  if !(0..=MAX_VAPOR).contains(&vapor){return Err("invalid vapor")}
  Ok(self.points.iter().map(|p|if p.2==0&&p.radius()<=1{Cell{vapor:0,ice:400*SCALE}}else{Cell{vapor,ice:0}}).collect())
 }
}
/// Missing neighbors either reflect (None reservoir) or exchange with a fixed reservoir.
/// Each local exchange produces a separate signed boundary ledger, before freezing.
fn transition(center:Cell,ns:[Option<Cell>;8],p:Profile)->(Cell,Flow){
 if center.solid(){return(center,Flow::default())}
 let(mut flux,mut h,mut v)=(0,0,0);
 let mut boundary=Flow::default();
 for(k,n)in ns.into_iter().enumerate(){
  match n{
   Some(n) if n.solid()=>if k<6{h+=1}else{v+=1},
   Some(n)=>flux+=(n.vapor-center.vapor)/16,
   None=>if let Some(r)=p.reservoir{let f=(r-center.vapor)/16;flux+=f;if f>=0{boundary.supplied+=f}else{boundary.released-=f}}
  }
 }
 let vapor=center.vapor+flux;
 debug_assert!((0..=MAX_VAPOR).contains(&vapor));
 let a=vapor.min(p.prism[h]+p.basal*v);
 let c=if center.ice+a>=THRESHOLD{Cell{ice:center.ice+vapor,vapor:0}}else{Cell{ice:center.ice+a,vapor:vapor-a}};
 (c,boundary)
}
pub fn mass(x:&[Cell])->i64{x.iter().map(|c|c.mass()).sum()}
pub struct Quot<'g>{grid:&'g Grid,class:Vec<usize>,reps:Vec<usize>,sizes:Vec<usize>,adj:Vec<[Option<usize>;8]>}
impl<'g> Quot<'g>{
 pub fn representative_count(&self)->usize{self.reps.len()}
 pub fn build(g:&'g Grid)->Self{
  let canon=|p:P|(0..6).scan(p,|q,_|{let r=*q;*q=q.rot();Some(r)}).min().unwrap();
  let mut classes=BTreeMap::new();let mut class=vec![];let mut reps=vec![];let mut sizes=vec![];
  for p in &g.points{let k=canon(*p);let len=classes.len();let id=*classes.entry(k).or_insert_with(||{reps.push(g.index[&k]);sizes.push(0usize);len});class.push(id);sizes[id]+=1;}
  let adj:Vec<[Option<usize>;8]>=reps.iter().map(|&i|g.adj[i].map(|j|j.map(|j|class[j]))).collect();
  fn sig(ns:&[Option<usize>;8])->([Option<usize>;6],[Option<usize>;2]){let mut h:[_;6]=ns[..6].try_into().unwrap();let mut v:[_;2]=ns[6..].try_into().unwrap();h.sort();v.sort();(h,v)}
  for(i,ns)in g.adj.iter().enumerate(){assert_eq!(sig(&ns.map(|j|j.map(|j|class[j]))),sig(&adj[class[i]]));}
  Self{grid:g,class,reps,sizes,adj}
 }
 fn pack(&self,x:&[Cell])->Option<Vec<Cell>>{
  if x.len()!=self.class.len(){return None}
  let a:Vec<_>=self.reps.iter().map(|&r|x[r]).collect();self.class.iter().enumerate().all(|(i,&c)|x[i]==a[c]).then_some(a)
 }
 fn mass(&self,a:&[Cell])->i64{a.iter().zip(&self.sizes).map(|(c,&n)|c.mass()*n as i64).sum()}
 fn step(&self,x:&[Cell],out:&mut[Cell],flows:&mut[Flow],p:Profile)->Flow{
  let mut net=Flow::default();for(i,ns)in self.adj.iter().enumerate(){let(c,f)=transition(x[i],ns.map(|n|n.map(|j|x[j])),p);out[i]=c;flows[i]=f;net.add(f,self.sizes[i]as i64);}net
 }
}
pub type Overrides=BTreeMap<usize,Profile>;
pub fn validate(g:&Grid,p:Profile,overrides:&Overrides)->Result<(),&'static str>{
 if !p.valid()||overrides.iter().any(|(&i,&p)|i>=g.points.len()||!p.valid()){return Err("invalid environment")} Ok(())
}
fn valid_state(x:&[Cell],n:usize)->bool{x.len()==n&&x.iter().all(|c| (0..=MAX_VAPOR).contains(&c.vapor)&&(0..=THRESHOLD+MAX_VAPOR).contains(&c.ice)&&(!c.solid()||c.vapor==0))}
fn full_step(g:&Grid,x:&[Cell],out:&mut[Cell],p:Profile,overrides:&Overrides)->Flow{
 let mut flow=Flow::default();
 for(i,ns)in g.adj.iter().enumerate(){let(c,f)=transition(x[i],ns.map(|n|n.map(|j|x[j])),overrides.get(&i).copied().unwrap_or(p));out[i]=c;flow.add(f,1);}flow
}
// Sparse state/parameter differences with exactly recovered boundary fluxes.
const ABSENT:u32=u32::MAX;
pub struct Delta<'a>{
 g:&'a Grid,q:&'a Quot<'a>,base:Vec<Cell>,next_base:Vec<Cell>,flows:Vec<Flow>,
 patch:Vec<(usize,Cell)>,exceptions:Vec<(usize,Cell)>,slot:Vec<u32>,marked:Vec<bool>,frontier:Vec<usize>,
}
#[derive(Clone,Copy,Debug)]
pub struct Report{pub flow:Flow,pub evaluated:usize,pub frontier:usize,pub exceptions:usize}
impl<'a> Delta<'a>{
 pub fn new(g:&'a Grid,q:&'a Quot<'a>,x:&[Cell])->Result<Self,&'static str>{
  if !std::ptr::eq(g,q.grid){return Err("foreign quotient")}
  if !valid_state(x,g.points.len()){return Err("invalid state")}
  let base=q.pack(x).ok_or("initial state not invariant")?;let n=g.points.len();
  Ok(Self{g,q,next_base:base.clone(),flows:vec![Flow::default();base.len()],base,patch:vec![],exceptions:vec![],slot:vec![ABSENT;n],marked:vec![false;n],frontier:vec![]})
 }
 fn get(&self,i:usize)->Cell{let s=self.slot[i];if s==ABSENT{self.base[self.q.class[i]]}else{self.exceptions[s as usize].1}}
 pub fn expand(&self)->Vec<Cell>{(0..self.g.points.len()).map(|i|self.get(i)).collect()}
 pub fn mass(&self)->i64{self.q.mass(&self.base)+self.exceptions.iter().map(|&(i,c)|c.mass()-self.base[self.q.class[i]].mass()).sum::<i64>()}
 pub fn step(&mut self,p:Profile,overrides:&Overrides)->Result<Report,&'static str>{
  validate(self.g,p,overrides)?;
  self.frontier.clear();
  let mut add=|i:usize|{if !self.marked[i]{self.marked[i]=true;self.frontier.push(i);}};
  for &(i,_) in &self.exceptions{add(i);for j in self.g.adj[i].into_iter().flatten(){add(j)}}
  for (&i,&local) in overrides{if local!=p{add(i)}}
  let mut flow=self.q.step(&self.base,&mut self.next_base,&mut self.flows,p);
  self.patch.clear();
  for &i in &self.frontier{
   let(c,f)=transition(self.get(i),self.g.adj[i].map(|n|n.map(|j|self.get(j))),overrides.get(&i).copied().unwrap_or(p));
   let cidx=self.q.class[i];
   // Even if output states equal, their reservoir exchanges may differ.
   flow.add(self.flows[cidx],-1);flow.add(f,1);
   if c!=self.next_base[cidx]{self.patch.push((i,c))}
   self.marked[i]=false;
  }
  for &(i,_) in &self.exceptions{self.slot[i]=ABSENT;}
  for(k,&(i,_))in self.patch.iter().enumerate(){self.slot[i]=k as u32;}
  std::mem::swap(&mut self.exceptions,&mut self.patch);std::mem::swap(&mut self.base,&mut self.next_base);
  assert!(flow.supplied>=0&&flow.released>=0);
  Ok(Report{flow,evaluated:self.base.len()+self.frontier.len(),frontier:self.frontier.len(),exceptions:self.exceptions.len()})
 }
}
/// Safe one-way dense fallback. Full state is restored, not approximated.
enum Backend<'a>{Shared(Delta<'a>),Direct{g:&'a Grid,now:Vec<Cell>,next:Vec<Cell>}}
pub struct Engine<'a>{inner:Backend<'a>}
impl<'a> Engine<'a>{
 pub fn new(g:&'a Grid,q:&'a Quot<'a>,x:&[Cell])->Result<Self,&'static str>{
  if !std::ptr::eq(g,q.grid){return Err("foreign quotient")}
  if !valid_state(x,g.points.len()){return Err("invalid state")}
  Ok(Self{inner:match Delta::new(g,q,x){Ok(d)=>Backend::Shared(d),Err(_)=>Backend::Direct{g,now:x.to_vec(),next:x.to_vec()}}})
 }
 pub fn direct(g:&'a Grid,x:&[Cell])->Result<Self,&'static str>{if !valid_state(x,g.points.len()){return Err("invalid state")}Ok(Self{inner:Backend::Direct{g,now:x.to_vec(),next:x.to_vec()}})}
 pub fn mode(&self)->&'static str{match &self.inner{Backend::Shared(_)=>"shared",Backend::Direct{..}=>"direct"}}
 pub fn expand(&self)->Vec<Cell>{match &self.inner{Backend::Shared(d)=>d.expand(),Backend::Direct{now,..}=>now.clone()}}
 pub fn step(&mut self,p:Profile,o:&Overrides)->Result<Report,&'static str>{
  // Threshold governs costs, not correctness. Strongly conservative: if exceptions
  // alone + baseline >= half domain, stop sparse maintenance; dense overrides too.
  if let Backend::Shared(d)=&self.inner{
   validate(d.g,p,o)?;
   // Conservative count bound: dependencies at most 9 per deviation. This is
   // deliberately a policy heuristic, not a measured optimum.
   if d.base.len()+d.exceptions.len().saturating_mul(9)+o.len()>=d.g.points.len()/2{
    let now=d.expand();self.inner=Backend::Direct{g:d.g,next:now.clone(),now};
   }
  }
  match &mut self.inner{
   Backend::Shared(d)=>d.step(p,o),
   Backend::Direct{g,now,next}=>{validate(g,p,o)?;let flow=full_step(g,now,next,p,o);std::mem::swap(now,next);Ok(Report{flow,evaluated:now.len(),frontier:0,exceptions:0})}
  }
 }
}

/// Checked independent full-grid execution entrypoint.
pub fn reference(g:&Grid,x:&[Cell],out:&mut[Cell],p:Profile,o:&Overrides)->Result<Flow,&'static str>{
 validate(g,p,o)?;
 if !valid_state(x,g.points.len())||out.len()!=x.len(){return Err("invalid state or output size")}
 Ok(full_step(g,x,out,p,o))
}

#[cfg(test)]
mod tests{
 use super::*;
 fn grid()->Grid{Grid::new(6,3).unwrap()}
 fn p(r:Option<i64>)->Profile{profile(STAR,1,r)}
 fn next_rand(x:&mut u64)->usize{*x=x.wrapping_mul(6364136223846793005).wrapping_add(1);(*x>>32)as usize}
 #[test]fn rotate_six(){let g=grid();for &x in &g.points{assert_eq!((0..6).fold(x,|p,_|p.rot()),x);let mut a=x.ns().map(P::rot);let mut b=x.rot().ns();a.sort();b.sort();assert_eq!(a,b)}}
 #[test]fn orbit_count(){let g=grid();let q=Quot::build(&g);assert_eq!(q.reps.len(),7+(g.points.len()-7)/6);assert_eq!(q.sizes.iter().sum::<usize>(),g.points.len())}
 #[test]fn invalid_bounds(){assert!(Grid::new(0,0).is_err());assert!(Grid::new(64,40).is_err());assert!(grid().seed(-1).is_err());assert!(grid().seed(MAX_VAPOR+1).is_err())}
 #[test]fn profile_overflow_rejected(){assert!(!profile([0,i64::MAX,0,0,0,0,0],0,None).valid());assert!(!profile(STAR,i64::MIN,Some(i64::MAX)).valid());}
 #[test]fn invalid_state(){let g=grid();let q=Quot::build(&g);let mut x=g.seed(0).unwrap();x[0].vapor=-1;assert!(Engine::new(&g,&q,&x).is_err());assert!(Engine::direct(&g,&x).is_err());}
 #[test]fn foreign_quotient(){let g=grid();let h=grid();let q=Quot::build(&g);assert!(Engine::new(&h,&q,&h.seed(0).unwrap()).is_err())}
 #[test]fn no_contact_no_attachment(){let c=Cell{vapor:200*SCALE,ice:0};let(n,f)=transition(c,[None;8],p(None));assert_eq!(n,c);assert_eq!(f,Flow::default())}
 #[test]fn boundary_supply_and_drain(){let c=Cell{vapor:16*SCALE,ice:0};let(n,f)=transition(c,[None;8],p(Some(32)));assert_eq!(f.supplied,8*SCALE);assert_eq!(f.released,0);assert_eq!(n.mass(),c.mass()+f.net());let(n,f)=transition(c,[None;8],p(Some(0)));assert_eq!(f.released,8*SCALE);assert_eq!(n.mass(),c.mass()+f.net())}
 #[test]fn solid_no_exchange(){let c=Cell{vapor:0,ice:THRESHOLD};assert_eq!(transition(c,[None;8],p(Some(512))),(c,Flow::default()))}
 #[test]fn freeze_mass(){let c=Cell{vapor:50*SCALE,ice:THRESHOLD-SCALE};let mut ns=[None;8];ns[0]=Some(Cell{vapor:0,ice:THRESHOLD});let(n,f)=transition(c,ns,p(None));assert!(n.solid());assert_eq!(n.vapor,0);assert_eq!(n.mass(),c.mass()+f.net())}
 #[test]fn flux_antisymmetry(){for i in -10000..10000i64{assert_eq!(i/16,-((-i)/16))}}
 #[test]fn bounded_local_random(){let mut rng=7;for _ in 0..120000{
 let c=Cell{vapor:(next_rand(&mut rng)%(MAX_VAPOR as usize+1))as i64,ice:(next_rand(&mut rng)%THRESHOLD as usize)as i64};let ns=std::array::from_fn(|_|match next_rand(&mut rng)%3{0=>None,1=>Some(Cell{vapor:0,ice:THRESHOLD}),_=>Some(Cell{vapor:(next_rand(&mut rng)%(MAX_VAPOR as usize+1))as i64,ice:0})});let p=p(Some((next_rand(&mut rng)%513) as i64));
 let(n,f)=transition(c,ns,p);assert!(valid_state(&[n],1));assert!(f.supplied>=0&&f.released>=0);assert!(n.ice>=c.ice)
 }}
 #[test]fn random_env_full_sparse_and_auto(){
 let mut rng=42;for k in 0..36{let g=Grid::new(4+(k%3)as i32,2+(k%2)as i32).unwrap();let q=Quot::build(&g);let mut f=g.seed((35+(k%5)*20)*SCALE).unwrap();let mut out=f.clone();let mut s=Delta::new(&g,&q,&f).unwrap();let mut a=Engine::new(&g,&q,&f).unwrap();let m0=mass(&f);let mut ledger=Flow::default();
 for t in 0..65{let p=match next_rand(&mut rng)%4{0=>profile(COLUMN,38,None),1=>profile(PLATE,0,Some(0)),2=>profile(STAR,1,Some(90)),_=>profile(BLOCK,15,Some(180))};let mut o=Overrides::new();for _ in 0..(t%8){let j=next_rand(&mut rng)%f.len();o.insert(j,profile(COLUMN,2,Some((next_rand(&mut rng)%513)as i64)));}
 let m=reference(&g,&f,&mut out,p,&o).unwrap();std::mem::swap(&mut f,&mut out);let sr=s.step(p,&o).unwrap();let ar=a.step(p,&o).unwrap();assert_eq!(sr.flow,m);assert_eq!(ar.flow,m);assert_eq!(s.expand(),f);assert_eq!(a.expand(),f);assert_eq!(s.mass(),mass(&f));ledger.add(m,1);assert_eq!(mass(&f),m0+ledger.net());assert!(valid_state(&f,f.len()));assert!(sr.exceptions<=sr.frontier);
 }}}
 #[test]fn dense_switch(){let g=grid();let q=Quot::build(&g);let x=g.seed(90*SCALE).unwrap();let mut a=Engine::new(&g,&q,&x).unwrap();let o=(0..x.len()).map(|i|(i,profile(COLUMN,15,Some(10)))).collect();let mut y=x.clone();let f=reference(&g,&x,&mut y,p(None),&o).unwrap();assert_eq!(a.step(p(None),&o).unwrap().flow,f);assert_eq!(a.mode(),"direct");assert_eq!(a.expand(),y)}
 #[test]fn asym_initial_direct(){let g=grid();let q=Quot::build(&g);let mut x=g.seed(80*SCALE).unwrap();x[g.index[&P(4,0,0)]].vapor+=1;assert!(Delta::new(&g,&q,&x).is_err());let a=Engine::new(&g,&q,&x).unwrap();assert_eq!(a.mode(),"direct");assert_eq!(a.expand(),x)}
 #[test]fn invalid_environment_atomic(){let g=grid();let q=Quot::build(&g);let x=g.seed(80*SCALE).unwrap();let mut a=Engine::new(&g,&q,&x).unwrap();let mut o=Overrides::new();o.insert(x.len(),p(None));assert!(a.step(p(None),&o).is_err());assert_eq!(a.expand(),x);assert_eq!(a.mode(),"shared");o.clear();let bad=p(Some(513));assert!(a.step(bad,&o).is_err());assert_eq!(a.expand(),x)}
 #[test]fn override_outside_dependency_no_effect(){let g=grid();let mut a=g.seed(80*SCALE).unwrap();let mut b=a.clone();let i=g.index[&P(5,0,0)];b[i].vapor+=16;let mut na=a.clone();let mut nb=b.clone();reference(&g,&a,&mut na,p(None),&Overrides::new()).unwrap();reference(&g,&b,&mut nb,p(None),&Overrides::new()).unwrap();for j in 0..a.len(){if j!=i&&!g.adj[i].contains(&Some(j)){assert_eq!(na[j],nb[j])}}a.clear()}
 #[test]fn ledger_when_equal_state(){// Simultaneous unequal exchange and neighbor difference can cancel in state.
 let c=Cell{vapor:160,ice:0};let mut ns=[Some(Cell{vapor:160,ice:0});8];ns[0]=None;
 let (a,af)=transition(c,ns,p(Some(0)));ns[1]=Some(Cell{vapor:0,ice:0});let (b,bf)=transition(c,ns,Profile{reservoir:None,..p(None)});assert_eq!(a,b);assert_ne!(af,bf);
 }
 #[test]fn fixed_point_rounding_bound(){
 // Three-cell reflecting diffusion, no ice, compare with real-valued explicit Euler.
 // Each update is a convex combination; per-edge truncation error <1 fixed-point unit.
 let(mut f,mut r)=([4096i64,0,0],[4096.0f64,0.,0.]);
 for t in 1..=160{let mut n=f;let mut s=r;for i in 0usize..3{for j in 0usize..3{if i.abs_diff(j)==1{n[i]+=(f[j]-f[i])/16;s[i]+=(r[j]-r[i])/16.;}}}f=n;r=s;for i in 0..3{assert!((f[i]as f64-r[i]).abs()<=2.0*t as f64+1e-9);}assert_eq!(f.iter().sum::<i64>(),4096);}
 }
}

// Surface Delta Mesh Sharing (SDMS). Face IDs are (occupied cell, side 0..7).
// The actual mesh is built from this stable list, welding integer corner IDs.
use std::collections::BTreeSet;
pub struct Surface<'a>{g:&'a Grid,solid:Vec<bool>,faces:BTreeSet<(usize,u8)>}
#[derive(Debug,PartialEq,Eq)]
pub struct SurfacePatch{pub added:Vec<(usize,u8)>,pub removed:Vec<(usize,u8)>,pub touched:usize}
impl<'a> Surface<'a>{
 pub fn new(g:&'a Grid,occupied:&[bool])->Result<Self,&'static str>{
  if occupied.len()!=g.points.len(){return Err("occupancy size mismatch")}
  let mut s=Self{g,solid:occupied.to_vec(),faces:BTreeSet::new()};s.faces=s.full_faces();Ok(s)
 }
 fn full_faces(&self)->BTreeSet<(usize,u8)>{
  let mut f=BTreeSet::new();for(i,&solid)in self.solid.iter().enumerate(){if solid{for(k,n)in self.g.adj[i].iter().enumerate(){if n.map_or(true,|j|!self.solid[j]){f.insert((i,k as u8));}}}}f
 }
 pub fn faces(&self)->&BTreeSet<(usize,u8)>{&self.faces}
 pub fn verify(&self)->bool{self.faces==self.full_faces()}
 /// Atomically reject invalid IDs and duplicates/previously solid cells. A
 /// sim step is monotone, so removal is unsupported; use a fresh rebuild for melt.
 pub fn advance(&mut self,add:&[usize])->Result<SurfacePatch,&'static str>{
  let unique:BTreeSet<_>=add.iter().copied().collect();
  if unique.len()!=add.len()||unique.iter().any(|&i|i>=self.solid.len()||self.solid[i]){return Err("invalid monotone additions")}
  let mut frontier=BTreeSet::new();for &i in &unique{self.solid[i]=true;frontier.insert(i);for j in self.g.adj[i].into_iter().flatten(){frontier.insert(j);}}
  let mut patch=SurfacePatch{added:vec![],removed:vec![],touched:frontier.len()};
  for &i in &frontier{
   for(k,j)in self.g.adj[i].iter().enumerate(){
    let id=(i,k as u8);let exists=self.solid[i]&&j.map_or(true,|j|!self.solid[j]);
    if exists{if self.faces.insert(id){patch.added.push(id)}}else if self.faces.remove(&id){patch.removed.push(id)}
   }
  }
  Ok(patch)
 }
 pub fn advance_snapshot(&mut self,x:&[Cell])->Result<SurfacePatch,&'static str>{
  if !valid_state(x,self.solid.len()){return Err("invalid cell snapshot")}
  if x.iter().zip(&self.solid).any(|(c,&s)|s&&!c.solid()){return Err("nonmonotone snapshot")}
  let add:Vec<_>=x.iter().zip(&self.solid).enumerate().filter_map(|(i,(c,&s))|(c.solid()&&!s).then_some(i)).collect();
  self.advance(&add)
 }
}
#[cfg(test)]
mod surface_tests{
 use super::*;
 #[test]fn six_shared_faces_removed(){let g=Grid::new(4,2).unwrap();let mut x=vec![false;g.points.len()];let i=g.index[&P(0,0,0)];let j=g.index[&P(1,0,0)];x[i]=true;let mut s=Surface::new(&g,&x).unwrap();assert_eq!(s.faces().len(),8);let p=s.advance(&[j]).unwrap();assert_eq!(p.removed.len(),1);assert_eq!(p.added.len(),7);assert_eq!(s.faces().len(),14);assert!(s.verify());}
 #[test]fn invalid_additions_atomic(){let g=Grid::new(4,2).unwrap();let x=vec![false;g.points.len()];let mut s=Surface::new(&g,&x).unwrap();assert!(s.advance(&[0,g.points.len()]).is_err());assert!(s.advance(&[0,0]).is_err());assert!(s.faces().is_empty());s.advance(&[0]).unwrap();let f=s.faces().clone();assert!(s.advance(&[0]).is_err());assert_eq!(*s.faces(),f)}
 #[test]fn randomized_surface_updates(){let g=Grid::new(7,3).unwrap();let n=g.points.len();let mut s=Surface::new(&g,&vec![false;n]).unwrap();let mut old=BTreeSet::new();let mut ids:Vec<_>=(0..n).collect();let mut rng=3u64;for i in(1..n).rev(){rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);let j=(rng>>32)as usize%(i+1);ids.swap(i,j);}
 for chunk in ids.chunks(11){let p=s.advance(chunk).unwrap();assert!(s.verify());assert!(p.touched<=chunk.len()*9);for x in p.removed{assert!(old.remove(&x))}for x in p.added{assert!(old.insert(x))}assert_eq!(&old,s.faces());}}
 #[test]fn monotone_rejection(){let g=Grid::new(3,2).unwrap();let mut x=g.seed(50*SCALE).unwrap();let mut s=Surface::new(&g,&x.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();let i=g.index[&P(0,0,0)];x[i]=Cell{ice:0,vapor:0};assert!(s.advance_snapshot(&x).is_err());assert!(s.verify());}
}
pub mod composition;
pub mod reversible;
pub mod dynamic_bank;
pub mod lod;
pub mod adaptive;
pub mod game_mesh;
