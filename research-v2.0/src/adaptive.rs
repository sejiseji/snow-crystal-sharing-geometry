//! ACS: adaptive exact crystal sharing; deterministic cost heuristic, not optimality.
use super::*;
use crate::reversible::{Phase,local};
#[derive(Debug,Clone,Copy,Eq,PartialEq)]pub enum Mode{Direct,Orbit,Delta}
#[derive(Debug)]pub struct AdaptiveReport{pub mode:Mode,pub evaluations:usize,pub frontier:usize,pub flow:Flow,pub switched:bool}
struct Sparse{base:Vec<Cell>,next:Vec<Cell>,flow:Vec<Flow>,diff:BTreeMap<usize,Cell>}
enum Storage{Full(Vec<Cell>,Vec<Cell>),Sparse(Sparse)}
pub struct Adaptive<'a>{q:&'a Quot<'a>,store:Storage,tick:u64,mode:Mode}
fn pack(q:&Quot,x:&[Cell])->Sparse{
 let base:Vec<_>=q.reps.iter().map(|&i|x[i]).collect();
 let diff=x.iter().enumerate().filter_map(|(i,&c)|(c!=base[q.class[i]]).then_some((i,c))).collect();
 Sparse{next:base.clone(),flow:vec![Flow::default();base.len()],base,diff}
}
fn try_pack(q:&Quot,x:&[Cell])->Option<Sparse>{
 // Cheap necessary condition before allocating any tree for dense state.
 let n=x.len();let reps=q.reps.len();let extra=n/8;
 let limit=n.saturating_sub(reps.saturating_add(extra)).saturating_add(3)/4;
 let count=x.iter().enumerate().filter(|(i,c)|**c!=x[q.reps[q.class[*i]]]).take(limit).count();
 if choose(n,reps,count,true)==Mode::Direct{return None}
 let s=pack(q,x);(choose(n,reps,frontier(q,&s).len(),true)!=Mode::Direct).then_some(s)
}
fn get(q:&Quot,s:&Sparse,i:usize)->Cell{s.diff.get(&i).copied().unwrap_or(s.base[q.class[i]])}
fn expand(q:&Quot,s:&Sparse)->Vec<Cell>{(0..q.class.len()).map(|i|get(q,s,i)).collect()}
fn frontier(q:&Quot,s:&Sparse)->BTreeSet<usize>{
 let mut f=BTreeSet::new();for &i in s.diff.keys(){f.insert(i);for j in q.grid.adj[i].into_iter().flatten(){f.insert(j);}}f
}
/// Cost proxy counts quotient evaluations + weighted correction lookups. Switching
/// from direct is conservative: allow only if the proxy plus amortized conversion fits.
pub fn choose(n:usize,reps:usize,f:usize,converting:bool)->Mode{
 let cost=reps.saturating_add(f.saturating_mul(4)).saturating_add(if converting{n/8}else{0});
 if cost>=n {Mode::Direct}else if f==0{Mode::Orbit}else{Mode::Delta}
}
impl<'a> Adaptive<'a>{
 pub fn new(q:&'a Quot<'a>,x:&[Cell])->Result<Self,&'static str>{
 if !valid_state(x,q.class.len()){return Err("invalid adaptive state")}
 let (m,store)=match try_pack(q,x){Some(s)=>(if s.diff.is_empty(){Mode::Orbit}else{Mode::Delta},Storage::Sparse(s)),None=>(Mode::Direct,Storage::Full(x.to_vec(),x.to_vec()))};
 Ok(Self{q,store,tick:0,mode:m})
 }
 pub fn mode(&self)->Mode{self.mode}
 pub fn expand(&self)->Vec<Cell>{match &self.store{Storage::Full(x,_)=>x.clone(),Storage::Sparse(s)=>expand(self.q,s)}}
 /// Explicit external mass edit, separate from physical step and ledger.
 pub fn edit(&mut self,i:usize,c:Cell)->Result<i64,&'static str>{
 if i>=self.q.class.len()||!valid_state(&[c],1){return Err("invalid edit")}
 let old=match &mut self.store{Storage::Full(x,_)=>{let old=x[i];x[i]=c;old},Storage::Sparse(s)=>{let old=get(self.q,s,i);if c==s.base[self.q.class[i]]{s.diff.remove(&i);}else{s.diff.insert(i,c);}old}};
 Ok(c.mass()-old.mass())
 }
 pub fn step(&mut self,p:Phase)->Result<AdaptiveReport,&'static str>{
 if !p.valid()||self.tick==u64::MAX{return Err("invalid phase/tick")}
 let q=self.q;let n=q.class.len();let old=self.mode;let mut f=BTreeSet::new();
 // Only try rebuilding from full state every 8 steps; no prediction of future equality.
 if self.tick%8==0{if let Storage::Full(x,_)=&self.store{if let Some(s)=try_pack(q,x){self.store=Storage::Sparse(s);}}}
 if let Storage::Sparse(s)=&self.store{f=frontier(q,s);let m=choose(n,q.reps.len(),f.len(),false);
 if m==Mode::Direct{let x=expand(q,s);self.store=Storage::Full(x.clone(),x);}}
 let mut flow=Flow::default();let mode;let evaluations;
 match &mut self.store{
 Storage::Full(x,y)=>{for(i,ns)in q.grid.adj.iter().enumerate(){let(c,l)=local(x[i],ns.map(|j|j.map(|j|x[j])),p);y[i]=c;flow.add(l,1)}std::mem::swap(x,y);mode=Mode::Direct;evaluations=n;},
 Storage::Sparse(s)=>{
  for(i,ns)in q.adj.iter().enumerate(){let(c,l)=local(s.base[i],ns.map(|j|j.map(|j|s.base[j])),p);s.next[i]=c;s.flow[i]=l;flow.add(l,q.sizes[i]as i64);}
  let mut diff=BTreeMap::new();
  for &i in &f{let(c,l)=local(get(q,s,i),q.grid.adj[i].map(|j|j.map(|j|get(q,s,j))),p);let cidx=q.class[i];flow.add(s.flow[cidx],-1);flow.add(l,1);if c!=s.next[cidx]{diff.insert(i,c);}}
  s.diff=diff;std::mem::swap(&mut s.base,&mut s.next);mode=if f.is_empty(){Mode::Orbit}else{Mode::Delta};evaluations=q.reps.len()+f.len();
 }}
 assert!(flow.supplied>=0&&flow.released>=0);self.tick+=1;self.mode=mode;
 Ok(AdaptiveReport{mode,evaluations,frontier:f.len(),flow,switched:old!=mode})
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn exact_three_paths_and_return(){let g=Grid::new(8,2).unwrap();let q=Quot::build(&g);let mut x=g.seed(53*SCALE).unwrap();let mut a=Adaptive::new(&q,&x).unwrap();let mut y=x.clone();let mut used=[false;3];
 for t in 0..48{
 if t==8{let i=g.index[&P(5,0,0)];x[i].vapor+=1;assert_eq!(a.edit(i,x[i]),Ok(1));}
 if t==16{for i in 0..x.len(){if !x[i].solid(){x[i].vapor=(i%512)as i64*SCALE;a.edit(i,x[i]).unwrap();}}}
 if t==32{let z=g.seed(10*SCALE).unwrap();for(i,c)in z.into_iter().enumerate(){a.edit(i,c).unwrap();x[i]=c}}
 let p=if t%3==0{Phase::Thaw{rate:SCALE/8,reservoir:Some(20)}}else{Phase::Grow(profile(PLATE,1,Some(60)))};
 let flow=crate::reversible::step(&g,&x,&mut y,p).unwrap();let r=a.step(p).unwrap();assert_eq!(r.flow,flow);assert_eq!(a.expand(),y);used[match r.mode{Mode::Direct=>0,Mode::Orbit=>1,Mode::Delta=>2}]=true;std::mem::swap(&mut x,&mut y);
 }assert_eq!(used,[true;3]);assert_eq!(a.mode(),Mode::Orbit)}
 #[test]fn invalid_atomic(){let g=Grid::new(3,2).unwrap();let q=Quot::build(&g);let x=g.seed(50*SCALE).unwrap();let mut a=Adaptive::new(&q,&x).unwrap();assert!(a.edit(x.len(),Cell::default()).is_err());assert!(a.edit(0,Cell{vapor:-1,ice:0}).is_err());assert!(a.step(Phase::Thaw{rate:-1,reservoir:None}).is_err());assert_eq!(a.expand(),x)}
 #[test]fn policy_ties_direct(){assert_eq!(choose(100,20,20,false),Mode::Direct);assert_eq!(choose(100,20,19,false),Mode::Delta);assert_eq!(choose(100,20,0,false),Mode::Orbit);assert_eq!(choose(100,20,19,true),Mode::Direct)}
}
