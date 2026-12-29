//! GTCS: growth–thaw crystal sharing. Discrete sublimation surrogate, not thermodynamics.
use super::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase { Grow(Profile), Thaw { rate:i64,reservoir:Option<i64> } }
impl Phase {
 pub fn valid(self)->bool {match self {Self::Grow(p)=>p.valid(), Self::Thaw{rate,reservoir} => (0..=64*SCALE).contains(&rate)&&reservoir.map_or(true,|v|(0..=MAX_VAPOR).contains(&v))}}
}
fn transfer(ice:i64,vapor:i64,rate:i64)->i64 {rate.min(ice/16).min((MAX_VAPOR-vapor)/16)}
pub(crate) fn local(c:Cell,ns:[Option<Cell>;8],phase:Phase)->(Cell,Flow){
 match phase {
 Phase::Grow(p)=>transition(c,ns,p),
 Phase::Thaw{rate,reservoir}=>{
  let mut f=Flow::default();
  if c.solid(){
   let loss: i64=ns.iter().flatten().filter(|n|!n.solid()).map(|n|transfer(c.ice,n.vapor,rate)).sum();
   return (Cell{vapor:0,ice:c.ice-loss},f)
  }
  let mut v=c.vapor;
  for n in ns {
   match n {
    Some(n) if n.solid()=>v+=transfer(n.ice,c.vapor,rate),
    Some(n)=>v+=(n.vapor-c.vapor)/16,
    None=>if let Some(r)=reservoir {let flux=(r-c.vapor)/16;v+=flux;if flux>=0 {f.supplied+=flux}else{f.released-=flux}}
   }
  }
  let thaw=rate.min(c.ice).min(MAX_VAPOR-v);
  (Cell{vapor:v+thaw,ice:c.ice-thaw},f)
 }}
}
pub fn step(g:&Grid,x:&[Cell],out:&mut[Cell],phase:Phase)->Result<Flow,&'static str>{
 if !phase.valid()||!valid_state(x,g.points.len())||out.len()!=x.len(){return Err("invalid cycle contract")}
 let mut f=Flow::default();
 for(i,ns)in g.adj.iter().enumerate(){let(c,a)=local(x[i],ns.map(|j|j.map(|j|x[j])),phase);out[i]=c;f.add(a,1);}
 debug_assert!(valid_state(out,x.len()));debug_assert_eq!(mass(out),mass(x)+f.net());Ok(f)
}
pub struct Shared<'a>{q:&'a Quot<'a>,now:Vec<Cell>,next:Vec<Cell>}
impl<'a> Shared<'a>{
 pub fn new(q:&'a Quot<'a>,x:&[Cell])->Result<Self,&'static str>{
 if !valid_state(x,q.class.len()){return Err("invalid cycle state")}
 let now=q.pack(x).ok_or("state not C6 invariant")?;
 Ok(Self{q,next:now.clone(),now})
 }
 pub fn expand(&self)->Vec<Cell>{self.q.class.iter().map(|&i|self.now[i]).collect()}
 pub fn step(&mut self,p:Phase)->Result<Report,&'static str>{
 if !p.valid(){return Err("invalid phase")}
 let mut f=Flow::default();
 for (i,ns) in self.q.adj.iter().enumerate(){let(c,a)=local(self.now[i],ns.map(|j|j.map(|j|self.now[j])),p);self.next[i]=c;f.add(a,self.q.sizes[i] as i64);}
 std::mem::swap(&mut self.now,&mut self.next);
 Ok(Report{flow:f,evaluated:self.now.len(),frontier:0,exceptions:0})
 }
}
impl Surface<'_>{
 /// Atomic bidirectional occupancy update; no monotonicity assumption.
 pub fn replace(&mut self,add:&[usize],remove:&[usize])->Result<SurfacePatch,&'static str>{
 let a:BTreeSet<_>=add.iter().copied().collect();let r:BTreeSet<_>=remove.iter().copied().collect();
 if a.len()!=add.len()||r.len()!=remove.len()||!a.is_disjoint(&r)||a.iter().any(|&i|i>=self.solid.len()||self.solid[i])||r.iter().any(|&i|i>=self.solid.len()||!self.solid[i]){return Err("invalid occupancy delta")}
 let mut frontier=BTreeSet::new();
 for &i in a.iter().chain(r.iter()){self.solid[i]=a.contains(&i);frontier.insert(i);for j in self.g.adj[i].into_iter().flatten(){frontier.insert(j);}}
 let mut p=SurfacePatch{added:vec![],removed:vec![],touched:frontier.len()};
 for &i in &frontier{for(k,j)in self.g.adj[i].iter().enumerate(){let id=(i,k as u8);let exists=self.solid[i]&&j.map_or(true,|j|!self.solid[j]);if exists{if self.faces.insert(id){p.added.push(id)}}else if self.faces.remove(&id){p.removed.push(id)}}}
 Ok(p)
 }
 pub fn replace_snapshot(&mut self,x:&[Cell])->Result<SurfacePatch,&'static str>{
 if !valid_state(x,self.solid.len()){return Err("invalid snapshot")}
 let(mut a,mut r)=(vec![],vec![]);
 for(i,(c,&s))in x.iter().zip(&self.solid).enumerate(){match(c.solid(),s){(true,false)=>a.push(i),(false,true)=>r.push(i),_=>()}}
 self.replace(&a,&r)
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn phase_legacy_matches(){let g=Grid::new(5,2).unwrap();let x=g.seed(72*SCALE).unwrap();let mut a=x.clone();let mut b=x.clone();let p=profile(PLATE,0,Some(90));assert_eq!(step(&g,&x,&mut a,Phase::Grow(p)),reference(&g,&x,&mut b,p,&Overrides::new()));assert_eq!(a,b)}
 #[test]fn closed_mass_and_bounded(){let g=Grid::new(5,2).unwrap();let q=Quot::build(&g);let mut x=g.seed(72*SCALE).unwrap();let mut b=x.clone();let mut s=Shared::new(&q,&x).unwrap();let total=mass(&x);let mut n=[0;3];for t in 0..150{let p=if t<50||t>=100{Phase::Grow(profile(PLATE,0,None))}else{Phase::Thaw{rate:12*SCALE,reservoir:None}};let f=step(&g,&x,&mut b,p).unwrap();assert_eq!(f,Flow::default());assert_eq!(s.step(p).unwrap().flow,f);assert_eq!(s.expand(),b);assert_eq!(mass(&b),total);if t%50==49{n[t/50]=b.iter().filter(|c|c.solid()).count()};std::mem::swap(&mut x,&mut b)}assert!(n[1]<n[0]);assert!(n[2]>=n[1]);}
 #[test]fn saturated_target(){let c=Cell{ice:0,vapor:MAX_VAPOR};let s=Cell{ice:THRESHOLD,vapor:0};let p=Phase::Thaw{rate:64*SCALE,reservoir:None};assert_eq!(local(c,[Some(s);8],p).0,c);assert_eq!(local(s,[Some(c);8],p).0,s)}
 #[test]fn isolated_solid_unchanged(){let s=Cell{ice:THRESHOLD,vapor:0};assert_eq!(local(s,[Some(s);8],Phase::Thaw{rate:64*SCALE,reservoir:Some(0)}).0,s);}
 #[test]fn rejected_phase_atomic(){let g=Grid::new(3,1).unwrap();let q=Quot::build(&g);let x=g.seed(0).unwrap();let mut s=Shared::new(&q,&x).unwrap();assert!(s.step(Phase::Thaw{rate:-1,reservoir:None}).is_err());assert_eq!(s.expand(),x);let mut b=x.clone();assert!(step(&g,&x,&mut b,Phase::Thaw{rate:i64::MAX,reservoir:None}).is_err());assert_eq!(b,x);}
 #[test]fn surface_birth_death(){let g=Grid::new(3,2).unwrap();let a=g.index[&P(0,0,0)];let b=g.index[&P(1,0,0)];let mut s=Surface::new(&g,&vec![false;g.points.len()]).unwrap();s.replace(&[a],&[]).unwrap();let p=s.replace(&[b],&[a]).unwrap();assert!(s.verify());assert_eq!(p.removed.len(),8);assert_eq!(p.added.len(),8);let old=s.faces().clone();assert!(s.replace(&[a],&[a]).is_err());assert_eq!(*s.faces(),old);s.replace(&[],&[b]).unwrap();assert!(s.faces().is_empty());assert!(s.verify());}
 #[test]fn random_surface_changes(){let g=Grid::new(6,2).unwrap();let n=g.points.len();let mut x=vec![false;n];let mut s=Surface::new(&g,&x).unwrap();let mut rng=17u64;for _ in 0..300{let(mut a,mut r)=(vec![],vec![]);for i in 0..n{rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);if rng>>60==0{if x[i]{r.push(i)}else{a.push(i)}x[i]=!x[i]}}let p=s.replace(&a,&r).unwrap();assert!(p.touched<=9*(a.len()+r.len()));assert!(s.verify());assert_eq!(s.faces(),Surface::new(&g,&x).unwrap().faces());}}
}
