//! Exact finite cyclic-subgroup refinement on the existing SCSG integer grid.
//! No physical model, geometric compression error, or speed guarantee.
use scsg::{Cell, Flow, Grid, P, MAX_VAPOR, SCALE, THRESHOLD};
use scsg::reversible::{self, Phase};
use std::collections::{BTreeMap,BTreeSet};
const MISSING:u32=u32::MAX;

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Symmetry { C6, C3, C2, C1 }
impl Symmetry {
    pub const ALL:[Self;4]=[Self::C6,Self::C3,Self::C2,Self::C1];
    pub const fn stride(self)->usize{match self{Self::C6=>1,Self::C3=>2,Self::C2=>3,Self::C1=>6}}
    pub const fn order(self)->usize{6/self.stride()}
    fn index(self)->usize{match self{Self::C6=>0,Self::C3=>1,Self::C2=>2,Self::C1=>3}}
    fn refines(self, old:Self)->bool{self.stride()%old.stride()==0}
}
fn rotate(p:P,n:usize)->P{(0..n).fold(p,|x,_|x.rot())}
fn orbit(p:P,s:Symmetry)->Vec<P>{
    let mut out=Vec::with_capacity(s.order());let mut q=p;
    for _ in 0..s.order(){if !out.contains(&q){out.push(q);}q=rotate(q,s.stride());}
    assert_eq!(q,p);out
}
fn valid_cell(c:Cell)->bool{
    (0..=MAX_VAPOR).contains(&c.vapor)&&(0..=THRESHOLD+MAX_VAPOR).contains(&c.ice)&&(!c.solid()||c.vapor==0)
}
#[derive(Debug)]
struct Plan {
    class:Vec<u32>, reps:Vec<u32>, sizes:Vec<u8>, adj:Vec<[u32;8]>,
}
fn signature(mut ns:[u32;8])->[u32;8]{ns[..6].sort_unstable();ns[6..].sort_unstable();ns}
impl Plan {
    fn build(g:&Grid, full:&[[u32;8]], s:Symmetry)->Result<Self,&'static str>{
        let n=g.points().len(); let mut lookup=vec![MISSING;n];
        let(mut class,mut reps,mut sizes)=(Vec::with_capacity(n),Vec::new(),Vec::<u8>::new());
        for p in g.points(){
            let canon=orbit(*p,s).into_iter().min().ok_or("empty orbit")?;
            let ri=g.index_of(canon).ok_or("rotation outside grid")?;
            if lookup[ri]==MISSING{
                lookup[ri]=u32::try_from(reps.len()).map_err(|_|"class overflow")?;
                reps.push(ri as u32);sizes.push(0);
            }
            let id=lookup[ri] as usize;
            class.push(id as u32);
            sizes[id]=sizes[id].checked_add(1).ok_or("orbit size overflow")?;
            if sizes[id] as usize>s.order(){return Err("orbit size larger than group order")}
        }
        let bind=|ns:[u32;8]|ns.map(|i|if i==MISSING{MISSING}else{class[i as usize]});
        let adj:Vec<_>=reps.iter().map(|&i|bind(full[i as usize])).collect();
        let sig:Vec<_>=adj.iter().copied().map(signature).collect();
        if full.iter().enumerate().any(|(i,&ns)|signature(bind(ns))!=sig[class[i] as usize]){return Err("non-equivalent local orbit signatures")}
        let axis=g.points().iter().filter(|p|p.0==0&&p.1==0).count();
        if sizes.iter().map(|&v|v as usize).sum::<usize>()!=n||reps.len()!=axis+(n-axis)/s.order(){return Err("orbit count mismatch")}
        Ok(Self{class,reps,sizes,adj})
    }
    fn payload(&self)->usize{
        self.class.capacity()*size_of::<u32>()+self.reps.capacity()*size_of::<u32>()+
        self.sizes.capacity()*size_of::<u8>()+self.adj.capacity()*size_of::<[u32;8]>()
    }
}

/// All three nontrivial orbit plans share one fixed checked grid. Building plans
/// is an upfront resource; direct execution on an existing grid needs none of them.
pub struct Plans<'g>{g:&'g Grid, plans:[Plan;3]}
impl<'g> Plans<'g>{
    pub fn new(g:&'g Grid)->Result<Self,&'static str>{
        let full:Vec<_>=g.points().iter().map(|&p|p.ns().map(|q|g.index_of(q).map_or(MISSING,|i|i as u32))).collect();
        let plans=[Plan::build(g,&full,Symmetry::C6)?,Plan::build(g,&full,Symmetry::C3)?,Plan::build(g,&full,Symmetry::C2)?];
        // Verify each finer generator orbit lies inside every declared coarse group.
        for coarse in Symmetry::ALL[..3].iter().copied(){
            for fine in Symmetry::ALL[..3].iter().copied().filter(|f|f.refines(coarse)){
                let c=&plans[coarse.index()]; let f=&plans[fine.index()];
                if f.class.iter().enumerate().any(|(i,&j)|c.class[i]!=c.class[f.reps[j as usize] as usize]){return Err("non-nested refinement")}
            }
        }
        Ok(Self{g,plans})
    }
    fn plan(&self,s:Symmetry)->Option<&Plan>{self.plans.get(s.index())}
    pub fn representative_count(&self,s:Symmetry)->usize{self.plan(s).map_or(self.g.points().len(),|p|p.reps.len())}
    pub fn index_class(&self,s:Symmetry,i:usize)->Option<usize>{if i>=self.g.points().len(){None}else{Some(self.class(s,i))}}
    fn class(&self,s:Symmetry,i:usize)->usize{self.plan(s).map_or(i,|p|p.class[i] as usize)}
    pub fn topology_payload_bytes(&self)->usize{self.plans.iter().map(Plan::payload).sum()}
    fn exact(&self,s:Symmetry,observe:impl Fn(usize)->Cell)->bool{
        self.plan(s).map_or(true,|p|p.class.iter().enumerate().all(|(i,&j)|observe(i)==observe(p.reps[j as usize] as usize)))
    }
    fn strongest(&self,observe:impl Fn(usize)->Cell)->Symmetry{Symmetry::ALL.into_iter().find(|&s|self.exact(s,&observe)).unwrap_or(Symmetry::C1)}
    fn pack(&self,s:Symmetry,observe:impl Fn(usize)->Cell)->Vec<Cell>{
        match self.plan(s){Some(p)=>p.reps.iter().map(|&i|observe(i as usize)).collect(),None=>(0..self.g.points().len()).map(observe).collect()}
    }
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct StepReport{pub mode:Symmetry,pub evaluated:usize,pub flow:Flow,pub tick:u64}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct EditReport{pub before:Symmetry,pub after:Symmetry,pub mass_delta:i64,pub inspected:usize,pub written:usize}

pub struct State<'a,'g>{plans:&'a Plans<'g>, mode:Symmetry,now:Vec<Cell>,next:Vec<Cell>,tick:u64}
impl<'a,'g> State<'a,'g>{
    pub fn new(plans:&'a Plans<'g>,x:&[Cell])->Result<Self,&'static str>{
        if x.len()!=plans.g.points().len()||!x.iter().copied().all(valid_cell){return Err("invalid full state")}
        let mode=plans.strongest(|i|x[i]);let now=plans.pack(mode,|i|x[i]);let next=now.clone();
        Ok(Self{plans,mode,now,next,tick:0})
    }
    pub fn mode(&self)->Symmetry{self.mode}
    pub fn represented_cells(&self)->usize{self.now.len()}
    /// Allocated Cell buffers only; plan payload and original grid are separate.
    pub fn state_payload_bytes(&self)->usize{(self.now.capacity()+self.next.capacity())*size_of::<Cell>()}
    pub fn tick(&self)->u64{self.tick}
    pub fn get(&self,i:usize)->Option<Cell>{self.plans.index_class(self.mode,i).map(|j|self.now[j])}
    fn at(&self,i:usize)->Cell{self.now[self.plans.class(self.mode,i)]}
    pub fn expand(&self)->Vec<Cell>{(0..self.plans.g.points().len()).map(|i|self.at(i)).collect()}
    pub fn mass(&self)->i64{
        self.plans.plan(self.mode).map_or_else(||scsg::mass(&self.now),|p|self.now.iter().zip(&p.sizes).map(|(c,&w)|c.mass()*w as i64).sum())
    }
    pub fn step(&mut self,phase:Phase)->Result<StepReport,&'static str>{
        if !phase.valid()||self.tick==u64::MAX{return Err("invalid uniform phase/tick")}
        let flow=if let Some(q)=self.plans.plan(self.mode){
            let mut flow=Flow::default();
            for (i,&ns) in q.adj.iter().enumerate(){
                let (c,f)=local(self.now[i],ns.map(|j|if j==MISSING{None}else{Some(self.now[j as usize])}),phase);
                self.next[i]=c;flow.add(f,q.sizes[i] as i64);
            }
            flow
        }else{reversible::step(self.plans.g,&self.now,&mut self.next,phase)?};
        std::mem::swap(&mut self.now,&mut self.next);self.tick+=1;
        Ok(StepReport{mode:self.mode,evaluated:self.now.len(),flow,tick:self.tick})
    }

    /// Verify only touched finer orbits: all untouched members are equal by
    /// nesting with the previously certified group. Refine from packed values,
    /// not an eagerly expanded full frame. Never silently merge independent labels.
    pub fn edit_many(&mut self,edits:&[(usize,Cell)])->Result<EditReport,&'static str>{
        let mut patch=BTreeMap::new();
        for &(i,c) in edits{
            if i>=self.plans.g.points().len()||!valid_cell(c)||patch.insert(i,c).is_some(){return Err("invalid or duplicate edit")}
        }
        let before=self.mode;
        let mass_delta=patch.iter().map(|(&i,&c)|c.mass()-self.at(i).mass()).sum();
        let observed=|i|patch.get(&i).copied().unwrap_or_else(||self.at(i));
        let mut inspected=0;
        let mut next_mode=Symmetry::C1;
        for s in Symmetry::ALL.into_iter().filter(|m|m.refines(before)){
            if s==Symmetry::C1{next_mode=s;break}
            let q=self.plans.plan(s).unwrap();
            let touched:BTreeSet<_>=patch.keys().map(|&i|q.class[i]).collect();
            let mut valid=true;
            for j in touched{
                let rep=q.reps[j as usize] as usize;
                let c=observed(rep);
                for p in orbit(self.plans.g.points()[rep],s){
                    let i=self.plans.g.index_of(p).ok_or("broken orbit")?;
                    inspected+=1;
                    if observed(i)!=c{valid=false;break}
                }
                if !valid{break}
            }
            if valid{next_mode=s;break}
        }
        let written=if next_mode==before{
            let updates:BTreeMap<_,_>=patch.iter().map(|(&i,&c)|(self.plans.class(before,i),c)).collect();
            let len=updates.len();
            for(i,c)in updates{self.now[i]=c;}
            len
        }else{
            let now=self.plans.pack(next_mode,observed);
            let len=now.len();self.next=now.clone();self.now=now;self.mode=next_mode;
            len
        };
        Ok(EditReport{before,after:self.mode,mass_delta,inspected,written})
    }
    /// Optional full-state equality recertification, not a guaranteed recovery
    /// of earlier symmetry. The check reads the current packed observation.
    pub fn recertify(&mut self)->(Symmetry,Symmetry){
        let before=self.mode;let after=self.plans.strongest(|i|self.at(i));
        if after!=before{
            let now=self.plans.pack(after,|i|self.at(i));self.next=now.clone();self.now=now;self.mode=after;
        }
        (before,after)
    }
}

// Independent scalar transcription of the documented finite Grow/Thaw law.
// Existing core local() is crate-private; all outputs are tested against its
// checked full-grid entry point and a separate Python integer oracle.
fn transfer(ice:i64,vapor:i64,rate:i64)->i64{rate.min(ice/16).min((MAX_VAPOR-vapor)/16)}
fn local(center:Cell,ns:[Option<Cell>;8],phase:Phase)->(Cell,Flow){
    let mut flow=Flow::default();
    match phase{
        Phase::Grow(p)=>{
            if center.solid(){return(center,flow)}
            let(mut flux,mut h,mut v)=(0,0,0);
            for(k,n)in ns.into_iter().enumerate(){
                match n{
                    Some(n) if n.solid()=>if k<6{h+=1}else{v+=1},
                    Some(n)=>flux+=(n.vapor-center.vapor)/16,
                    None=>if let Some(r)=p.reservoir{let f=(r-center.vapor)/16;flux+=f;if f>=0{flow.supplied+=f}else{flow.released-=f}},
                }
            }
            let vapor=center.vapor+flux;
            let a=vapor.min(p.prism[h]+p.basal*v);
            (if center.ice+a>=THRESHOLD{Cell{ice:center.ice+vapor,vapor:0}}else{Cell{ice:center.ice+a,vapor:vapor-a}},flow)
        }
        Phase::Thaw{rate,reservoir}=>{
            if center.solid(){let loss:i64=ns.iter().flatten().filter(|n|!n.solid()).map(|n|transfer(center.ice,n.vapor,rate)).sum();return(Cell{ice:center.ice-loss,vapor:0},flow)}
            let mut vapor=center.vapor;
            for n in ns{match n{
                Some(n) if n.solid()=>vapor+=transfer(n.ice,center.vapor,rate),
                Some(n)=>vapor+=(n.vapor-center.vapor)/16,
                None=>if let Some(r)=reservoir{let f=(r-center.vapor)/16;vapor+=f;if f>=0{flow.supplied+=f}else{flow.released-=f}},
            }}
            let thaw=rate.min(center.ice).min(MAX_VAPOR-vapor);
            (Cell{vapor:vapor+thaw,ice:center.ice-thaw},flow)
        }
    }
}

/// Dense artificial finite-state fixture. Every representative gets its own
/// deterministic ordinary integer state, not a calibrated crystal.
pub fn fixture(g:&Grid,s:Symmetry,seed:u64)->Vec<Cell>{
    g.points().iter().map(|&p|{
        let q=orbit(p,s).into_iter().min().unwrap();
        let mut z=seed^(q.0 as i64 as u64).wrapping_mul(0x9e3779b97f4a7c15)^(q.1 as i64 as u64).wrapping_mul(0xbf58476d1ce4e5b9)^(q.2 as i64 as u64).wrapping_mul(0x94d049bb133111eb);
        z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^=z>>31;
        if z%9==0{Cell{vapor:0,ice:THRESHOLD+(z%9000) as i64}}
        else{Cell{vapor:(z as i64).rem_euclid(MAX_VAPOR+1),ice:((z>>13)%THRESHOLD as u64) as i64}}
    }).collect()
}

pub fn phase_at(t:usize)->Phase{
    match t%5{
        0=>Phase::Grow(scsg::profile(scsg::PLATE,1,None)),
        1=>Phase::Thaw{rate:SCALE*3,reservoir:Some(32*SCALE)},
        2=>Phase::Grow(scsg::profile(scsg::COLUMN,15,Some(250))),
        3=>Phase::Thaw{rate:12*SCALE,reservoir:Some(0)},
        _=>Phase::Grow(scsg::profile(scsg::STAR,0,Some(80))),
    }
}
pub fn orbit_indices(g:&Grid,p:P,s:Symmetry)->Result<Vec<usize>,&'static str>{
    if g.index_of(p).is_none(){return Err("outside grid")}
    orbit(p,s).into_iter().map(|p|g.index_of(p).ok_or("rotation outside grid")).collect()
}

#[cfg(test)]
mod tests{
    use super::*;
    fn verify(e:&State,g:&Grid,x:&[Cell]){assert_eq!(e.expand(),x);assert_eq!(e.mass(),scsg::mass(x));assert_eq!(x.len(),g.points().len());}
    fn different(c:Cell)->Cell{if c.solid(){Cell{vapor:0,ice:if c.ice==THRESHOLD{THRESHOLD+1}else{THRESHOLD}}}else{Cell{vapor:(c.vapor+101)%(MAX_VAPOR+1),ice:c.ice}}}
    #[test]fn exact_all_subgroups(){
        for radius in 1..=5{for layers in [0,1,3]{let g=Grid::new(radius,layers).unwrap();let plans=Plans::new(&g).unwrap();let n=g.points().len();let axis=(2*layers+1)as usize;
            for sym in Symmetry::ALL{assert_eq!(plans.representative_count(sym),axis+(n-axis)/sym.order());
                for seed in [1,20270103,77]{let mut x=fixture(&g,sym,seed);let mut y=x.clone();let mut state=State::new(&plans,&x).unwrap();
                    assert_eq!(state.mode(),sym);verify(&state,&g,&x);
                    for t in 0..24{let m=scsg::mass(&x);let phase=phase_at(t);let f=reversible::step(&g,&x,&mut y,phase).unwrap();let r=state.step(phase).unwrap();
                        assert_eq!(r.flow,f);assert_eq!(r.evaluated,plans.representative_count(sym));assert_eq!(state.mode(),sym);assert_eq!(m+f.net(),scsg::mass(&y));verify(&state,&g,&y);std::mem::swap(&mut x,&mut y);}
                }
            }
        }}
    }
    #[test]fn refine_and_recertify_both(){
        let g=Grid::new(4,2).unwrap();let plans=Plans::new(&g).unwrap();
        for sym in [Symmetry::C3,Symmetry::C2]{
            let base=g.seed(90*SCALE).unwrap();let mut x=base.clone();let mut e=State::new(&plans,&x).unwrap();assert_eq!(e.mode(),Symmetry::C6);
            let edits:Vec<_>=orbit_indices(&g,P(3,0,0),sym).unwrap().into_iter().map(|i|(i,different(x[i]))).collect();
            let r=e.edit_many(&edits).unwrap();let m=scsg::mass(&x);for &(i,c) in &edits{x[i]=c;}assert_eq!(scsg::mass(&x)-m,r.mass_delta);assert_eq!(r.after,sym);verify(&e,&g,&x);
            // Editing a whole current orbit touches and updates just one representative.
            let more:Vec<_>=orbit_indices(&g,P(2,1,0),sym).unwrap().into_iter().map(|i|(i,different(x[i]))).collect();
            let r=e.edit_many(&more).unwrap();for &(i,c) in &more{x[i]=c;}assert_eq!(r.after,sym);assert_eq!(r.written,1);verify(&e,&g,&x);
            let i=g.index_of(P(3,0,0)).unwrap();let c=different(x[i]);let r=e.edit_many(&[(i,c)]).unwrap();x[i]=c;assert_eq!(r.after,Symmetry::C1);verify(&e,&g,&x);
            let restore:Vec<_>=x.iter().enumerate().filter_map(|(i,&c)|(c!=base[i]).then_some((i,base[i]))).collect();e.edit_many(&restore).unwrap();assert_eq!(e.mode(),Symmetry::C1);assert_eq!(e.recertify(),(Symmetry::C1,Symmetry::C6));verify(&e,&g,&base);
        }
    }
    #[test]fn invalid_edit_atomic_and_phase(){
        let g=Grid::new(3,1).unwrap();let plans=Plans::new(&g).unwrap();let x=g.seed(0).unwrap();let mut s=State::new(&plans,&x).unwrap();
        for edits in [vec![(0,x[0]),(x.len(),Cell::default())],vec![(0,x[0]),(0,x[0])],vec![(0,Cell{vapor:-1,ice:0})],vec![(0,Cell{vapor:1,ice:THRESHOLD})]]{assert!(s.edit_many(&edits).is_err());verify(&s,&g,&x);}
        assert!(orbit_indices(&g,P(i32::MIN,i32::MAX,0),Symmetry::C6).is_err());assert!(s.step(Phase::Thaw{rate:-1,reservoir:None}).is_err());assert_eq!(s.tick(),0);assert_eq!(s.mode(),Symmetry::C6);verify(&s,&g,&x);
    }
    #[test]fn random_sparse_batches(){
        let g=Grid::new(5,2).unwrap();let plans=Plans::new(&g).unwrap();let mut x=g.seed(54*SCALE).unwrap();let mut y=x.clone();let mut s=State::new(&plans,&x).unwrap();let mut rng=4321u64;
        for t in 0..132{
            if t%11==0{
                let mut edits=BTreeMap::new();for _ in 0..(t%7+1){rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);let i=(rng>>32)as usize%x.len();edits.insert(i,different(x[i]));}
                let edits:Vec<_>=edits.into_iter().collect();let m=scsg::mass(&x);let r=s.edit_many(&edits).unwrap();for(i,c)in edits{x[i]=c;}assert_eq!(r.mass_delta,scsg::mass(&x)-m);verify(&s,&g,&x);
            }
            let f=reversible::step(&g,&x,&mut y,phase_at(t)).unwrap();assert_eq!(s.step(phase_at(t)).unwrap().flow,f);
            verify(&s,&g,&y);std::mem::swap(&mut x,&mut y);
        }
    }
    #[test]fn asym_local_environment_counterexample(){
        let g=Grid::new(3,0).unwrap();let plans=Plans::new(&g).unwrap();let x=g.seed(0).unwrap();let mut s=State::new(&plans,&x).unwrap();
        let mut y=x.clone();let mut o=scsg::Overrides::new();
        o.insert(g.index_of(P(3,0,0)).unwrap(),scsg::profile(scsg::STAR,0,Some(100)));
        let phase=scsg::profile(scsg::STAR,0,None);
        let f=scsg::reference(&g,&x,&mut y,phase,&o).unwrap();let r=s.step(Phase::Grow(phase)).unwrap();
        assert_ne!(y,s.expand());assert_ne!(f,r.flow);assert_ne!(State::new(&plans,&y).unwrap().mode(),Symmetry::C6);
    }
}
