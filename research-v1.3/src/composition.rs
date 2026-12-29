//! Environmental Composition Sharing (ECS).
//! A stationary no-crystal reference reservoir, two isolated exact trajectories,
//! and the cells at which their dependency cones interact. Not linear superposition.
use super::*;
const MAX_STEPS:usize=1024;
const CACHE_BUDGET:usize=12_000_000;
fn seed_ids(g:&Grid,c:P)->Result<Vec<usize>,&'static str>{
 // Require a complete radius-one seed, not clipped by the finite simulation domain.
 let P(x,y,z)=c;
 if x.abs_diff(0)>64||y.abs_diff(0)>64||z.abs_diff(0)>40{return Err("seed outside bounded domain")}
 let mut ids=vec![g.index_of(c).ok_or("seed center outside grid")?];
 for n in c.ns().into_iter().take(6){ids.push(g.index_of(n).ok_or("clipped seed")?)}
 ids.sort_unstable();Ok(ids)
}
fn stationary(vapor:i64,p:Profile)->Result<Cell,&'static str>{
 if !p.valid()||!(0..=MAX_VAPOR).contains(&vapor)||p.reservoir.is_some_and(|r|r!=vapor){return Err("reference must have stationary uniform vapor")}
 Ok(Cell{vapor,ice:0})
}
pub fn initial(g:&Grid,centers:&[P],vapor:i64)->Result<Vec<Cell>,&'static str>{
 if centers.is_empty()||!(0..=MAX_VAPOR).contains(&vapor){return Err("invalid seeds or vapor")}
 let mut out=vec![Cell{vapor,ice:0};g.points.len()];
 for &c in centers{for i in seed_ids(g,c)?{if out[i].solid(){return Err("overlapping seeds")}out[i]=Cell{vapor:0,ice:400*SCALE};}}
 Ok(out)
}
// Under v1.0's bounds, indices and nonnegative cell/flow values fit u32.
// Checked conversion on writes; no lossy numeric compression.
#[derive(Debug,Clone,Copy)]
struct Record([u32;3]);
fn u(x:i64)->u32{u32::try_from(x).expect("validated finite model u32 bound")}
impl Record{
 fn cell(i:usize,c:Cell)->Self{Self([u32::try_from(i).unwrap(),u(c.vapor),u(c.ice)])}
 fn flow(i:usize,f:Flow)->Self{Self([u32::try_from(i).unwrap(),u(f.supplied),u(f.released)])}
 fn index(self)->usize{self.0[0] as usize}
 fn as_cell(self)->Cell{Cell{vapor:self.0[1]as i64,ice:self.0[2]as i64}}
 fn as_flow(self)->Flow{Flow{supplied:self.0[1]as i64,released:self.0[2]as i64}}
}
#[derive(Debug)]
struct Frame{diff:Vec<Record>,boundary:Vec<Record>,frontier:Vec<u32>,sum:Flow}
impl Frame{
 fn flow_at(&self,i:usize)->Flow{self.boundary.binary_search_by_key(&i,|x|x.index()).ok().map(|j|self.boundary[j].as_flow()).unwrap_or_default()}
}
pub struct SingleCache<'a>{
 g:&'a Grid,profile:Profile,base:Cell,seed:Vec<usize>,frames:Vec<Frame>,state_entries:usize,flow_entries:usize,frontier_entries:usize,evaluations:usize,
}
impl<'a> SingleCache<'a>{
 pub fn build(g:&'a Grid,center:P,vapor:i64,p:Profile,steps:usize)->Result<Self,&'static str>{
  if steps==0||steps>MAX_STEPS{return Err("invalid steps")}
  let base=stationary(vapor,p)?;let seed=seed_ids(g,center)?;
  let mut current=initial(g,&[center],vapor)?;let mut next=vec![base;g.points.len()];
  let mut frames=vec![Frame{diff:seed.iter().map(|&i|Record::cell(i,current[i])).collect(),boundary:vec![],frontier:vec![],sum:Flow::default()}];
  let mut state_entries=seed.len();let mut flow_entries=0;let mut frontier_entries=0;let mut evaluations=0;let mut marked=vec![false;current.len()];let mut frontier=vec![];
  for _ in 0..steps{
   frontier.clear();
   let old=frames.last().unwrap();
   for record in &old.diff{let i=record.index();
    let mut add=|j:usize|{if !marked[j]{marked[j]=true;frontier.push(j)}};
    add(i);for j in g.adj[i].into_iter().flatten(){add(j)}
   }
   let mut diff=vec![];let mut boundary=vec![];let mut sum=Flow::default();
   // next is base at all positions; only dependency frontier can differ.
   for &i in &frontier{
    let(c,f)=transition(current[i],g.adj[i].map(|n|n.map(|j|current[j])),p);
    if c!=base{next[i]=c;diff.push(Record::cell(i,c));}
    if f!=Flow::default(){boundary.push(Record::flow(i,f));sum.add(f,1);}
    marked[i]=false;
   }
   evaluations+=frontier.len();diff.sort_unstable_by_key(|x|x.index());boundary.sort_unstable_by_key(|x|x.index());
   state_entries+=diff.len();flow_entries+=boundary.len();frontier_entries+=frontier.len();
   if state_entries+flow_entries+frontier_entries>CACHE_BUDGET{return Err("isolated cache record budget")}
   for record in &old.diff{let i=record.index();current[i]=base} // the old buffer becomes clean scratch
   std::mem::swap(&mut current,&mut next);
   frontier.sort_unstable();frames.last_mut().unwrap().frontier=frontier.iter().map(|&i|u32::try_from(i).unwrap()).collect();
   frames.push(Frame{diff,boundary,frontier:vec![],sum});
  }
  Ok(Self{g,profile:p,base,seed,frames,state_entries,flow_entries,frontier_entries,evaluations})
 }
 pub fn steps(&self)->usize{self.frames.len()-1}
 pub fn state_entries(&self)->usize{self.state_entries}
 pub fn flow_entries(&self)->usize{self.flow_entries}
 pub fn frontier_entries(&self)->usize{self.frontier_entries}
 pub fn logical_bytes(&self)->usize{(self.state_entries+self.flow_entries)*std::mem::size_of::<Record>()+self.frontier_entries*std::mem::size_of::<u32>()}
 pub fn evaluations(&self)->usize{self.evaluations}
 pub fn expand(&self,t:usize)->Option<Vec<Cell>>{let f=self.frames.get(t)?;let mut out=vec![self.base;self.g.points.len()];for rec in &f.diff{out[rec.index()]=rec.as_cell();}Some(out)}
 pub fn flow(&self,t:usize)->Option<Flow>{self.frames.get(t).map(|f|f.sum)}
}
#[derive(Clone,Copy,Debug)]
pub struct CompositionReport{pub time:usize,pub evaluated:usize,pub overlap_frontier:usize,pub correction_frontier:usize,pub corrections:usize,pub flow:Flow}
pub struct Composition<'a>{
 g:&'a Grid,l:&'a SingleCache<'a>,r:&'a SingleCache<'a>,actual:Vec<Cell>,next:Vec<Cell>,
 marks:Vec<u8>,touched:Vec<usize>,corrections:Vec<usize>,time:usize,initial_mass:i64,ledger:Flow,
}
fn merged(base:Cell,left:&Frame,right:&Frame,out:&mut[Cell]){
 // Deterministic priority is only a representation. Actual result is patched.
 out.fill(base);for rec in &right.diff{out[rec.index()]=rec.as_cell();}for rec in &left.diff{out[rec.index()]=rec.as_cell();}
}
impl<'a> Composition<'a>{
 pub fn new(g:&'a Grid,l:&'a SingleCache<'a>,r:&'a SingleCache<'a>)->Result<Self,&'static str>{
  if !std::ptr::eq(g,l.g)||!std::ptr::eq(g,r.g)||l.profile!=r.profile||l.base!=r.base||l.steps()!=r.steps(){return Err("incompatible cache contracts")}
  if l.seed.iter().any(|i|r.seed.binary_search(i).is_ok()){return Err("overlapping seeds")}
  let mut actual=vec![l.base;g.points.len()];merged(l.base,&l.frames[0],&r.frames[0],&mut actual);
  let initial_mass=mass(&actual);let n=actual.len();
  Ok(Self{g,l,r,next:actual.clone(),actual,marks:vec![0;n],touched:vec![],corrections:vec![],time:0,initial_mass,ledger:Flow::default()})
 }
 pub fn state(&self)->&[Cell]{&self.actual}
 pub fn time(&self)->usize{self.time}
 pub fn ledger(&self)->Flow{self.ledger}
 pub fn naive(&self)->Vec<Cell>{let mut out=vec![self.l.base;self.actual.len()];merged(self.l.base,&self.l.frames[self.time],&self.r.frames[self.time],&mut out);out}
 pub fn step(&mut self)->Result<CompositionReport,&'static str>{
  if self.time>=self.l.steps(){return Err("end of cache")}
  let l0=&self.l.frames[self.time];let r0=&self.r.frames[self.time];let l1=&self.l.frames[self.time+1];let r1=&self.r.frames[self.time+1];
  // Reuse the exact isolated dependency frontiers precomputed once per seed.
  // Sorted intersection; only overlap plus old error-neighborhood is evaluated.
  self.touched.clear();
  let(mut i,mut j)=(0,0);
  let(mut overlap,mut correction)=(0,0);
  while i<l0.frontier.len()&&j<r0.frontier.len(){
   let(a,b)=(l0.frontier[i],r0.frontier[j]);
   match a.cmp(&b){std::cmp::Ordering::Less=>i+=1,std::cmp::Ordering::Greater=>j+=1,std::cmp::Ordering::Equal=>{self.touched.push(a as usize);self.marks[a as usize]=3;overlap+=1;i+=1;j+=1;}}
  }
  for &i in &self.corrections{
   let mut mark=|j:usize|{if self.marks[j]==0{self.touched.push(j);}if self.marks[j]&4==0{correction+=1;}self.marks[j]|=4;};
   mark(i);for j in self.g.adj[i].into_iter().flatten(){mark(j)}
  }
  merged(self.l.base,l1,r1,&mut self.next);
  let mut flow=l1.sum;flow.add(r1.sum,1);
  self.corrections.clear();
  let mut evaluated=0;
  for &i in &self.touched{
   self.marks[i]=0;
   evaluated+=1;
   let(c,f)=transition(self.actual[i],self.g.adj[i].map(|n|n.map(|j|self.actual[j])),self.l.profile);
   if c!=self.next[i]{self.corrections.push(i);self.next[i]=c;}
   // Stationary baseline flow = zero; replace BOTH isolated fluxes by actual.
   flow.add(l1.flow_at(i),-1);flow.add(r1.flow_at(i),-1);flow.add(f,1);
  }
  assert!(flow.supplied>=0&&flow.released>=0);
  std::mem::swap(&mut self.actual,&mut self.next);self.time+=1;self.ledger.add(flow,1);
  debug_assert_eq!(mass(&self.actual),self.initial_mass+self.ledger.net());
  Ok(CompositionReport{time:self.time,evaluated,overlap_frontier:overlap,correction_frontier:correction,corrections:self.corrections.len(),flow})
 }
}
#[cfg(test)]mod tests{
 use super::*;
 fn pp(v:Option<i64>)->Profile{profile([0,38,1,0,0,0,0],1,v)}
 fn check(g:&Grid,l:P,r:P,v:i64,p:Profile,steps:usize)->(usize,usize,usize){
  let a=SingleCache::build(g,l,v,p,steps).unwrap();let b=SingleCache::build(g,r,v,p,steps).unwrap();
  let mut actual=initial(g,&[l,r],v).unwrap();let m=mass(&actual);let mut out=actual.clone();let mut c=Composition::new(g,&a,&b).unwrap();
  let mut x=initial(g,&[l],v).unwrap();let mut nx=x.clone();let mut y=initial(g,&[r],v).unwrap();let mut ny=y.clone();let mut ledger=Flow::default();
  let(mut first_front,mut first_diff,mut max_eval)=(0,0,0);
  for t in 1..=steps{
   let fa=reference(g,&x,&mut nx,p,&Overrides::new()).unwrap();std::mem::swap(&mut x,&mut nx);assert_eq!(a.expand(t),Some(x.clone()));assert_eq!(a.flow(t),Some(fa));
   let fb=reference(g,&y,&mut ny,p,&Overrides::new()).unwrap();std::mem::swap(&mut y,&mut ny);assert_eq!(b.expand(t),Some(y.clone()));assert_eq!(b.flow(t),Some(fb));
   let f=reference(g,&actual,&mut out,p,&Overrides::new()).unwrap();std::mem::swap(&mut actual,&mut out);ledger.add(f,1);
   let r=c.step().unwrap();assert_eq!(r.flow,f);assert_eq!(c.state(),actual);assert_eq!(c.ledger(),ledger);assert_eq!(mass(c.state()),m+ledger.net());
   assert_eq!(r.corrections,c.naive().iter().zip(c.state()).filter(|(a,b)|a!=b).count());
   if r.overlap_frontier>0&&first_front==0{first_front=t}if r.corrections>0&&first_diff==0{first_diff=t}max_eval=max_eval.max(r.evaluated);
  }
  assert!(c.step().is_err());
  (first_front,first_diff,max_eval)
 }
 #[test]fn separated_and_contact(){
 let g=Grid::new(18,2).unwrap();
 let a=check(&g,P(-10,0,0),P(10,0,0),55*SCALE,pp(None),4);assert_eq!(a,(0,0,0));
 let a=check(&g,P(-3,0,0),P(3,0,0),55*SCALE,pp(Some(55)),130);assert!(a.0>0&&a.1>=a.0&&a.2>0);}
 #[test]fn varied_environment_and_seed_offsets(){let g=Grid::new(12,2).unwrap();for (l,r)in[(P(-4,1,0),P(3,-2,0)),(P(-5,2,-1),P(4,-1,1)),(P(-8,0,0),P(7,0,0))]{for v in[45,80]{check(&g,l,r,v*SCALE,pp(Some(v)),45);check(&g,l,r,v*SCALE,pp(None),35);}}}
 #[test]fn incompatible_contracts(){let g=Grid::new(8,2).unwrap();let h=Grid::new(8,2).unwrap();let a=SingleCache::build(&g,P(-3,0,0),55*SCALE,pp(None),10).unwrap();let b=SingleCache::build(&h,P(3,0,0),55*SCALE,pp(None),10).unwrap();assert!(Composition::new(&g,&a,&b).is_err());let b=SingleCache::build(&g,P(3,0,0),55*SCALE,pp(Some(55)),10).unwrap();assert!(Composition::new(&g,&a,&b).is_err());assert!(SingleCache::build(&g,P(3,0,0),55*SCALE,pp(Some(56)),10).is_err())}
 #[test]fn packed_records_exact_and_size(){let c=Cell{vapor:MAX_VAPOR,ice:THRESHOLD-1};let r=Record::cell(499999,c);assert_eq!(r.index(),499999);assert_eq!(r.as_cell(),c);let f=Flow{supplied:MAX_VAPOR/2,released:MAX_VAPOR/2};assert_eq!(Record::flow(12,f).as_flow(),f);assert_eq!(std::mem::size_of::<Record>(),12);}
 #[test]fn overlap_and_clip_rejected(){let g=Grid::new(8,2).unwrap();assert!(initial(&g,&[P(0,0,0),P(1,0,0)],55*SCALE).is_err());assert!(SingleCache::build(&g,P(8,0,0),55*SCALE,pp(None),10).is_err());let a=SingleCache::build(&g,P(0,0,0),55*SCALE,pp(None),10).unwrap();let b=SingleCache::build(&g,P(1,0,0),55*SCALE,pp(None),10).unwrap();assert!(Composition::new(&g,&a,&b).is_err())}
 #[test]fn left_right_priority_not_physics(){let g=Grid::new(12,2).unwrap();let p=pp(Some(55));let a=SingleCache::build(&g,P(-3,0,0),55*SCALE,p,80).unwrap();let b=SingleCache::build(&g,P(3,0,0),55*SCALE,p,80).unwrap();let mut lr=Composition::new(&g,&a,&b).unwrap();let mut rl=Composition::new(&g,&b,&a).unwrap();let mut naive_different=false;for _ in 0..80{lr.step().unwrap();rl.step().unwrap();assert_eq!(lr.state(),rl.state());assert_eq!(lr.ledger(),rl.ledger());naive_different|=lr.naive()!=rl.naive();}assert!(naive_different);}
}
