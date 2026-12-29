//! Growth History Branch Sharing (GHBS). Exact same-layer state interning and
//! transition reuse. Per-history conservation ledgers remain private to paths.
use super::*;
use std::{sync::Arc,collections::HashMap};
const MAX_PATHS:usize=512;
const MAX_CLOCK:usize=4096;

#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct Contract{common:Profile,overrides:Overrides}
impl Contract{
 pub fn new(common:Profile,overrides:Overrides)->Result<Self,&'static str>{
  if !common.valid()||overrides.values().any(|p|!p.valid()){return Err("invalid profile")}
  // Check grid bounds before removing redundant overrides at bank entry.
  Ok(Self{common,overrides})
 }
 pub fn uniform(common:Profile)->Result<Self,&'static str>{Self::new(common,Overrides::new())}
 pub fn profile(&self)->Profile{self.common}
 pub fn overrides(&self)->&Overrides{&self.overrides}
 fn normalized(&self,g:&Grid)->Result<Self,&'static str>{
  validate(g,self.common,&self.overrides)?;
  let mut o=self.overrides.clone();o.retain(|_,p|*p!=self.common);Ok(Self{common:self.common,overrides:o})
 }
}
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
enum State{Sym(Vec<Cell>),Full(Vec<Cell>)}
impl State{
 fn canonical(q:&Quot,x:Vec<Cell>)->Self{match q.pack(&x){Some(a)=>Self::Sym(a),None=>Self::Full(x)}}
 fn cells(&self)->usize{match self{Self::Sym(x)|Self::Full(x)=>x.len()}}
 fn decode(&self,q:&Quot)->Vec<Cell>{match self{Self::Sym(x)=>q.class.iter().map(|&i|x[i]).collect(),Self::Full(x)=>x.clone()}}
 fn mass(&self,q:&Quot)->i64{match self{Self::Sym(x)=>q.mass(x),Self::Full(x)=>mass(x)}}
 fn step(&self,g:&Grid,q:&Quot,c:&Contract)->(Self,Flow,usize){
  match self{
   Self::Sym(a) if c.overrides.is_empty()=>{
    let mut out=vec![Cell::default();a.len()];let mut fs=vec![Flow::default();a.len()];let flow=q.step(a,&mut out,&mut fs,c.common);
    (Self::Sym(out),flow,a.len())
   }
   _=>{
    let scratch;let x=match self{Self::Sym(_)=>{scratch=self.decode(q);&scratch},Self::Full(x)=>x};
    let mut out=vec![Cell::default();x.len()];let flow=full_step(g,x,&mut out,c.common,&c.overrides);
    (Self::canonical(q,out),flow,x.len())
   }
  }
 }
}
/// Fingerprints are only candidate-bucket indices. Equality of the complete
/// canonical state is compulsory even when fingerprints collide.
fn fingerprint(s:&State)->u64{
 let (tag,cells)=match s{State::Sym(x)=>(1u64,x),State::Full(x)=>(2u64,x)};
 let mut h=(tag^cells.len()as u64).wrapping_mul(0x9E3779B185EBCA87);
 for c in cells{h=(h^c.vapor as u64).wrapping_mul(0x100000001B3);h=(h^c.ice as u64).wrapping_mul(0x100000001B3);}
 h
}
fn lookup(map:&HashMap<u64,Vec<usize>>,states:&[Arc<State>],hash:u64,state:&State)->Option<usize>{
 map.get(&hash).and_then(|bucket|bucket.iter().copied().find(|&i|states[i].as_ref()==state))
}
fn insert(map:&mut HashMap<u64,Vec<usize>>,states:&mut Vec<Arc<State>>,hash:u64,state:State)->usize{
 let i=states.len();states.push(Arc::new(state));map.entry(hash).or_default().push(i);i
}
#[derive(Clone,Debug)]
pub struct BranchReport{
 pub time:usize,pub paths:usize,pub previous_unique:usize,pub transitions:usize,pub new_unique:usize,
 pub rejoined_transitions:usize,pub evaluated_cells:usize,pub stored_cells:usize,pub peak_two_layer_cells:usize,
}
pub struct BranchBank<'a>{
 g:&'a Grid,q:&'a Quot<'a>,states:Vec<Arc<State>>,ids:Vec<usize>,ledger:Vec<Flow>,time:usize,
 budget:usize,stored_cells:usize,initial_mass:Vec<i64>,
}
impl<'a> BranchBank<'a>{
 pub fn new(g:&'a Grid,q:&'a Quot<'a>,initial:&[Cell],paths:usize,state_budget:usize)->Result<Self,&'static str>{
  if paths==0||paths>MAX_PATHS{return Err("path limit")}
  if !std::ptr::eq(g,q.grid){return Err("foreign quotient")}
  if !valid_state(initial,g.points.len()){return Err("invalid initial state")}
  let s=State::canonical(q,initial.to_vec());let n=s.cells();
  if n>state_budget{return Err("state storage budget")}
  Ok(Self{g,q,states:vec![Arc::new(s)],ids:vec![0;paths],ledger:vec![Flow::default();paths],time:0,budget:state_budget,stored_cells:n,initial_mass:vec![mass(initial);paths]})
 }
 pub fn path_count(&self)->usize{self.ids.len()}
 pub fn time(&self)->usize{self.time}
 pub fn unique(&self)->usize{self.states.len()}
 pub fn logical_cells(&self)->usize{self.stored_cells}
 pub fn state_id(&self,i:usize)->Option<usize>{self.ids.get(i).copied()}
 pub fn expand(&self,i:usize)->Option<Vec<Cell>>{self.ids.get(i).map(|&j|self.states[j].decode(self.q))}
 pub fn ledger(&self,i:usize)->Option<Flow>{self.ledger.get(i).copied()}
 /// Duplicate a path at its current time. Both start with the same state and
 /// historical ledger; subsequent calls may choose different environments.
 pub fn fork(&mut self,i:usize)->Result<usize,&'static str>{
  if i>=self.ids.len(){return Err("invalid path")}
  if self.ids.len()>=MAX_PATHS{return Err("path limit")}
  let n=self.ids.len();self.ids.push(self.ids[i]);self.ledger.push(self.ledger[i]);self.initial_mass.push(self.initial_mass[i]);Ok(n)
 }
 /// Advance all paths once. Every result is staged before commit. The budget
 /// covers logically stored old+new unique state cells, not transient scratch
 /// allocations, indices, hash maps, profiles or process RSS.
 pub fn step(&mut self,contracts:&[Contract])->Result<BranchReport,&'static str>{
  if self.time>=MAX_CLOCK{return Err("time limit")}
  if contracts.len()!=self.ids.len(){return Err("contract count")}
  let normalized:Vec<_>=contracts.iter().map(|c|c.normalized(self.g)).collect::<Result<_,_>>()?;
  let mut next:Vec<Arc<State>>=vec![];let mut interner=HashMap::new();
  let mut computed:HashMap<(usize,&Contract),(usize,Flow)>=HashMap::new();
  let mut ids=vec![];let mut ledger=self.ledger.clone();let mut evaluated=0;let mut stored=0usize;
  for (i,c) in normalized.iter().enumerate(){
   let key=(self.ids[i],c);
   let (j,f)=if let Some(r)=computed.get(&key){*r}else{
    let(s,f,n)=self.states[key.0].step(self.g,self.q,c);evaluated+=n;
    let hash=fingerprint(&s);
    let j=if let Some(j)=lookup(&interner,&next,hash,&s){j}else{
     let proposed=self.stored_cells.checked_add(stored).and_then(|x|x.checked_add(s.cells())).ok_or("state storage budget")?;
     if proposed>self.budget{return Err("state storage budget")}
     stored+=s.cells();
     insert(&mut interner,&mut next,hash,s)
    };
    computed.insert(key,(j,f));(j,f)
   };
   ids.push(j);ledger[i].add(f,1);
   debug_assert_eq!(next[j].mass(self.q),self.initial_mass[i]+ledger[i].net());
  }
  let rep=BranchReport{time:self.time+1,paths:ids.len(),previous_unique:self.states.len(),transitions:computed.len(),new_unique:next.len(),rejoined_transitions:computed.len()-next.len(),evaluated_cells:evaluated,stored_cells:stored,peak_two_layer_cells:self.stored_cells+stored};
  self.states=next;self.ids=ids;self.ledger=ledger;self.stored_cells=stored;self.time+=1;
  Ok(rep)
 }
}

#[cfg(test)]mod tests{
 use super::*;
 fn p(v:i64)->Profile{profile(STAR,1,Some(v))}
 fn c(p:Profile)->Contract{Contract::uniform(p).unwrap()}
 fn step_compare(bank:&mut BranchBank,g:&Grid,states:&mut[Vec<Cell>],flows:&mut[Flow],contracts:&[Contract])->BranchReport{
  let rep=bank.step(contracts).unwrap();
  for i in 0..states.len(){let mut next=states[i].clone();let f=reference(g,&states[i],&mut next,contracts[i].profile(),contracts[i].overrides()).unwrap();states[i]=next;flows[i].add(f,1);assert_eq!(bank.expand(i).unwrap(),states[i]);assert_eq!(bank.ledger(i),Some(flows[i]));}
  rep
 }
 #[test]fn prefix_and_diverge(){let g=Grid::new(8,3).unwrap();let q=Quot::build(&g);let x=g.seed(72*SCALE).unwrap();let mut b=BranchBank::new(&g,&q,&x,16,1_000_000).unwrap();let mut states=vec![x;16];let mut flows=vec![Flow::default();16];for t in 0..80{let cs:Vec<_>=(0..16).map(|i|if t<30{c(p(72))}else{c(p(40+i as i64*3))}).collect();let r=step_compare(&mut b,&g,&mut states,&mut flows,&cs);if t<30{assert_eq!(r.transitions,1);assert_eq!(r.new_unique,1)}else{assert!(r.new_unique>1)}}}
 #[test]fn exact_rejoin_but_separate_gross_ledger(){
  let g=Grid::new(1,0).unwrap();let q=Quot::build(&g);
  let mut x=vec![Cell{ice:THRESHOLD,vapor:0};g.points.len()];let i=g.index[&P(0,0,0)];x[i]=Cell{ice:0,vapor:16*SCALE};
  let mut b=BranchBank::new(&g,&q,&x,2,100).unwrap();
  let closed=c(profile([0;7],0,None));
  let r=b.step(&[c(profile([0;7],0,Some(32))),closed.clone()]).unwrap();assert_eq!(r.new_unique,2);
  let r=b.step(&[c(profile([0;7],0,Some(2))),closed.clone()]).unwrap();assert_eq!(r.new_unique,1);assert_eq!(r.rejoined_transitions,1);
  assert_eq!(b.expand(0),b.expand(1));assert_eq!(b.expand(0),Some(x));
  assert_eq!(b.ledger(0),Some(Flow{supplied:2*SCALE,released:2*SCALE}));assert_eq!(b.ledger(1),Some(Flow::default()));
  let r=b.step(&[closed.clone(),closed]).unwrap();assert_eq!(r.transitions,1);assert_ne!(b.ledger(0),b.ledger(1));
 }
 #[test]fn same_mesh_insufficient(){let g=Grid::new(4,2).unwrap();let q=Quot::build(&g);let x=g.seed(65*SCALE).unwrap();let mut b=BranchBank::new(&g,&q,&x,2,100000).unwrap();let mut o=Overrides::new();o.insert(g.index[&P(4,0,0)],p(100));let r=b.step(&[c(p(65)),Contract::new(p(65),o).unwrap()]).unwrap();let a=b.expand(0).unwrap();let d=b.expand(1).unwrap();assert_eq!(a.iter().map(|s|s.solid()).collect::<Vec<_>>(),d.iter().map(|s|s.solid()).collect::<Vec<_>>());assert_ne!(a,d);assert_eq!(r.new_unique,2);}
 #[test]fn fork_after_history(){let g=Grid::new(5,2).unwrap();let q=Quot::build(&g);let x=g.seed(55*SCALE).unwrap();let mut b=BranchBank::new(&g,&q,&x,1,100000).unwrap();for _ in 0..10{b.step(&[c(p(90))]).unwrap();}let id=b.fork(0).unwrap();assert_eq!(id,1);assert_eq!(b.expand(0),b.expand(1));assert_eq!(b.ledger(0),b.ledger(1));let r=b.step(&[c(p(0)),c(p(120))]).unwrap();assert_eq!(r.transitions,2);assert_ne!(b.expand(0),b.expand(1));}
 #[test]fn normalize_only_valid_redundancy(){let g=Grid::new(4,2).unwrap();let q=Quot::build(&g);let x=g.seed(70*SCALE).unwrap();let mut b=BranchBank::new(&g,&q,&x,2,100000).unwrap();let mut o=Overrides::new();o.insert(0,p(70));assert_eq!(b.step(&[c(p(70)),Contract::new(p(70),o).unwrap()]).unwrap().transitions,1);let mut o=Overrides::new();o.insert(x.len(),p(70));let before=b.expand(0);assert!(b.step(&[c(p(70)),Contract::new(p(70),o).unwrap()]).is_err());assert_eq!(b.time(),1);assert_eq!(b.expand(0),before);}
 #[test]fn invalid_budget_atomic(){let g=Grid::new(4,2).unwrap();let q=Quot::build(&g);let x=g.seed(70*SCALE).unwrap();let mut b=BranchBank::new(&g,&q,&x,2,q.reps.len()*2).unwrap();let a=b.expand(0);assert!(b.step(&[c(p(0)),c(p(200))]).is_err());assert_eq!(b.time(),0);assert_eq!(b.expand(0),a);assert_eq!(b.ledger(0),Some(Flow::default()));assert!(b.step(&[c(p(70)),c(p(70))]).is_ok());}
 #[test]fn forced_hash_collision_is_not_merge(){
  let mut map=HashMap::new();let mut states=vec![];let a=State::Sym(vec![Cell{vapor:1,ice:0}]);let b=State::Sym(vec![Cell{vapor:2,ice:0}]);let h=0;
  assert_eq!(insert(&mut map,&mut states,h,a.clone()),0);assert_eq!(lookup(&map,&states,h,&b),None);assert_eq!(insert(&mut map,&mut states,h,b.clone()),1);assert_eq!(lookup(&map,&states,h,&a),Some(0));assert_eq!(lookup(&map,&states,h,&b),Some(1));}

 #[test]fn path_and_contract_errors(){let g=Grid::new(2,1).unwrap();let q=Quot::build(&g);let x=g.seed(30*SCALE).unwrap();assert!(BranchBank::new(&g,&q,&x,0,10000).is_err());assert!(BranchBank::new(&g,&q,&x,513,10000).is_err());let mut b=BranchBank::new(&g,&q,&x,512,10000).unwrap();assert!(b.fork(0).is_err());assert!(b.step(&[]).is_err());assert_eq!(b.time(),0);}
 #[test]fn local_override_reference_random(){let mut rng=43u64;let mut rand=||{rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);(rng>>32)as usize};for _ in 0..12{let g=Grid::new(4,2).unwrap();let q=Quot::build(&g);let x=g.seed(55*SCALE).unwrap();let mut b=BranchBank::new(&g,&q,&x,12,100_000).unwrap();let mut states=vec![x;12];let mut flows=vec![Flow::default();12];for t in 0..50{let cs:Vec<_>=(0..12).map(|i|{let base=p(if t<10{55}else{(rand()%120)as i64});let mut o=Overrides::new();if t>12&&i%3==0{o.insert(rand()%g.points.len(),profile(COLUMN,38,Some((rand()%200)as i64)));}Contract::new(base,o).unwrap()}).collect();step_compare(&mut b,&g,&mut states,&mut flows,&cs);}}}
}
