//! Dynamic Multi-Crystal Composition Sharing (DMCS). Common time-varying global contract.
use super::*;
use crate::reversible::{Phase,local};
const MAX_SEEDS:usize=8;
const MAX_WORLDS:usize=64;
const MAX_STATE_RECORDS:usize=4_000_000;
pub struct Bank<'a>{g:&'a Grid,base:Vec<Cell>,singles:Vec<Vec<Cell>>,worlds:Vec<World>,pub steps:u64}
struct World{ids:Vec<usize>,mask:u8,state:Vec<Cell>,correction:Vec<bool>}
#[derive(Debug)]pub struct BatchReport{pub flows:Vec<Flow>,pub independent_evals:usize,pub correction_evals:usize,pub full_evals:usize}
fn seed_cells(g:&Grid,p:P)->Result<Vec<usize>,&'static str>{
 let mut cells=vec![g.index_of(p).ok_or("seed outside grid")?];
 for n in p.ns().into_iter().take(6){cells.push(g.index_of(n).ok_or("clipped seed")?)}Ok(cells)
}
fn representative(base:&[Cell],singles:&[Vec<Cell>],ids:&[usize],i:usize)->Cell{
 ids.iter().find_map(|&s|(singles[s][i]!=base[i]).then_some(singles[s][i])).unwrap_or(base[i])
}
fn evolve(g:&Grid,x:&[Cell],p:Phase)->(Vec<Cell>,Vec<Flow>,Flow){
 let mut y=Vec::with_capacity(x.len());let mut fs=Vec::with_capacity(x.len());let mut total=Flow::default();
 for(i,ns)in g.adj.iter().enumerate(){let(c,f)=local(x[i],ns.map(|j|j.map(|j|x[j])),p);y.push(c);fs.push(f);total.add(f,1)}(y,fs,total)
}
impl<'a> Bank<'a>{
 pub fn new(g:&'a Grid,vapor:i64,seeds:&[P],subsets:&[Vec<usize>])->Result<Self,&'static str>{
 if !(0..=MAX_VAPOR).contains(&vapor)||seeds.is_empty()||seeds.len()>MAX_SEEDS||subsets.is_empty()||subsets.len()>MAX_WORLDS||g.points.len().saturating_mul(1+seeds.len()+subsets.len())>MAX_STATE_RECORDS{return Err("bank budget / vapor")}
 let base=vec![Cell{vapor,ice:0};g.points.len()];let mut occupied=BTreeSet::new();let mut singles=vec![];
 for p in seeds{let cells=seed_cells(g,*p)?;let mut x=base.clone();for i in cells{if !occupied.insert(i){return Err("seed overlap")}x[i]=Cell{ice:400*SCALE,vapor:0};}singles.push(x)}
 let mut worlds=vec![];let mut seen=BTreeSet::new();
 for ids in subsets{let mut ids=ids.clone();ids.sort_unstable();if ids.is_empty()||ids.iter().any(|&i|i>=seeds.len())||ids.windows(2).any(|p|p[0]==p[1])||!seen.insert(ids.clone()){return Err("invalid/duplicate subset")}
 let state=(0..base.len()).map(|i|representative(&base,&singles,&ids,i)).collect();let mask=ids.iter().fold(0u8,|m,&i|m|(1u8<<i));worlds.push(World{ids,mask,state,correction:vec![false;base.len()]});}
 Ok(Self{g,base,singles,worlds,steps:0})
 }
 pub fn state(&self,world:usize)->Option<&[Cell]>{self.worlds.get(world).map(|w|w.state.as_slice())}
 pub fn step(&mut self,p:Phase)->Result<BatchReport,&'static str>{
 if !p.valid()||self.steps==u64::MAX{return Err("invalid phase/tick")}
 let g=self.g;let n=self.base.len();let (base,bf,btotal)=evolve(g,&self.base,p);
 let mut next=vec![];let mut flows=vec![];let mut totals=vec![];let mut support=vec![0u8;n];let mut next_mask=vec![0u8;n];
 for (k,s) in self.singles.iter().enumerate(){
  let (y,f,total)=evolve(g,s,p);
  for i in 0..n{if s[i]!=self.base[i] {support[i]|=1u8<<k;for j in g.adj[i].iter().flatten(){support[*j]|=1u8<<k}}if y[i]!=base[i]{next_mask[i]|=1u8<<k}}
  next.push(y);flows.push(f);totals.push(total)
 }
 let mut reports=BatchReport{flows:vec![],independent_evals:n*(1+self.singles.len()),correction_evals:0,full_evals:n*self.worlds.len()};
 for w in &mut self.worlds{
  let mut flow=Flow::default();for &id in &w.ids{flow.add(totals[id],1)}flow.add(btotal,1-w.ids.len() as i64);
  let mut state=Vec::with_capacity(n);let mut correction=Vec::with_capacity(n);let mut frontier=vec![false;n];for (i,&c) in w.correction.iter().enumerate(){if c{frontier[i]=true;for j in g.adj[i].iter().flatten(){frontier[*j]=true}}}
  for i in 0..n{
   let m=next_mask[i]&w.mask;let rep=if m==0 {base[i]} else {next[m.trailing_zeros() as usize][i]};
   let candidate=(support[i]&w.mask).count_ones()>=2 || frontier[i];
   let actual=if candidate{
    reports.correction_evals+=1;let(c,f)=local(w.state[i],g.adj[i].map(|j|j.map(|j|w.state[j])),p);
    for &id in &w.ids{flow.add(flows[id][i],-1)}flow.add(bf[i],w.ids.len() as i64-1);flow.add(f,1);c
   }else{rep};
   state.push(actual);correction.push(actual!=rep)
  }
  assert!(flow.supplied>=0&&flow.released>=0);assert!(valid_state(&state,n));assert_eq!(mass(&state),mass(&w.state)+flow.net());
  w.state=state;w.correction=correction;reports.flows.push(flow);
 }
 self.base=base;self.singles=next;self.steps+=1;Ok(reports)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn dynamic_all_subsets(){let g=Grid::new(9,2).unwrap();let seeds=[P(-5,0,0),P(0,0,0),P(5,0,0)];let ids=vec![vec![0],vec![1],vec![2],vec![0,1],vec![1,2],vec![0,2],vec![0,1,2]];
 let mut b=Bank::new(&g,55*SCALE,&seeds,&ids).unwrap();let mut refs:Vec<_>=(0..ids.len()).map(|i|b.state(i).unwrap().to_vec()).collect();let mut interactions=false;
 for t in 0..100{let p=match t%40{0..=19=>Phase::Grow(profile(PLATE,3,Some(80))),20..=29=>Phase::Thaw{rate:SCALE/2,reservoir:Some(0)},_=>Phase::Grow(profile(COLUMN,18,None))};let r=b.step(p).unwrap();interactions|=r.correction_evals>0;
 for(i,x)in refs.iter_mut().enumerate(){let mut y=x.clone();assert_eq!(crate::reversible::step(&g,x,&mut y,p).unwrap(),r.flows[i]);assert_eq!(&y,b.state(i).unwrap());*x=y}
 }assert!(interactions)}
 #[test]fn refusal_atomic(){let g=Grid::new(5,1).unwrap();let s=[P(-2,0,0),P(2,0,0)];assert!(Bank::new(&g,0,&[P(0,0,0),P(1,0,0)],&[vec![0,1]]).is_err());assert!(Bank::new(&g,0,&s,&[vec![0,0]]).is_err());assert!(Bank::new(&g,0,&s,&[vec![0,3]]).is_err());assert!(Bank::new(&g,0,&s,&[vec![1,0],vec![0,1]]).is_err());let mut b=Bank::new(&g,0,&s,&[vec![0,1]]).unwrap();let x=b.state(0).unwrap().to_vec();assert!(b.step(Phase::Thaw{rate:-1,reservoir:None}).is_err());assert_eq!(b.steps,0);assert_eq!(b.state(0).unwrap(),x)}
}
