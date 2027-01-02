//! Conditional finite exact sharing via colored equitable partition refinement.
//! No physical claims, no floating-point approximation.
use scsg::{Cell,Flow,Grid,MAX_VAPOR,THRESHOLD};
use scsg::reversible::Phase;
use std::collections::{HashMap,BTreeMap};
const MISSING:u32=u32::MAX;
fn valid(c:Cell)->bool{(0..=MAX_VAPOR).contains(&c.vapor)&&(0..=THRESHOLD+MAX_VAPOR).contains(&c.ice)&&(!c.solid()||c.vapor==0)}
pub struct Topology<'a>{g:&'a Grid,full:Vec<[u32;8]>}
impl<'a> Topology<'a>{
    pub fn new(g:&'a Grid)->Self{Self{g,full:g.points().iter().map(|&p|p.ns().map(|q|g.index_of(q).map_or(MISSING,|i|i as u32))).collect()}}
    pub fn bytes(&self)->usize{self.full.capacity()*size_of::<[u32;8]>()}
}
fn signature(ns:[u32;8],class:&[u32])->[u32;8]{let mut s=ns.map(|j|if j==MISSING{MISSING}else{class[j as usize]});s[..6].sort_unstable();s[6..].sort_unstable();s}
pub struct State<'a,'g>{top:&'a Topology<'g>,class:Vec<u32>,adj:Vec<[u32;8]>,size:Vec<u32>,now:Vec<Cell>,next:Vec<Cell>,pub rounds:usize,pub inspections:usize}
impl<'a,'g> State<'a,'g>{
    pub fn new(top:&'a Topology<'g>,x:&[Cell])->Result<Self,&'static str>{
        if x.len()!=top.g.points().len()||!x.iter().copied().all(valid){return Err("invalid state")}
        let n=x.len();let mut init=HashMap::new();let mut class=Vec::with_capacity(n);
        for c in x{let k=init.len() as u32;class.push(*init.entry((c.vapor,c.ice)).or_insert(k));}
        let mut count=init.len();let mut rounds=0;let mut inspections=0;
        loop{
            // A singleton partition is trivially closed.
            if count==n{break}
            let mut keys=HashMap::new();let mut next=Vec::with_capacity(n);
            for (i,&ns) in top.full.iter().enumerate(){
                let k=keys.len() as u32;
                next.push(*keys.entry((class[i],signature(ns,&class))).or_insert(k));
            }
            rounds+=1;inspections+=n;
            let unchanged=keys.len()==count;count=keys.len();class=next;
            if unchanged{break}
        }
        let mut size=vec![0;count];let mut reps=vec![0;count];
        for (i,&q) in class.iter().enumerate(){let q=q as usize;size[q]+=1;reps[q]=i;}
        let adj:Vec<_>=reps.iter().map(|&i|signature(top.full[i],&class)).collect();
        // Independently check actual resulting complete-state and typed signatures against representatives.
        if class.iter().enumerate().any(|(i,&q)|x[i]!=x[reps[q as usize]]||signature(top.full[i],&class)!=adj[q as usize]){return Err("certificate failed")}
        let now:Vec<_>=reps.iter().map(|&i|x[i]).collect();let next=now.clone();
        Ok(Self{top,class,adj,size,now,next,rounds,inspections})
    }
    pub fn count(&self)->usize{self.now.len()}
    pub fn expand(&self)->Vec<Cell>{self.class.iter().map(|&q|self.now[q as usize]).collect()}
    pub fn mass(&self)->i64{self.now.iter().zip(&self.size).map(|(c,&n)|c.mass()*n as i64).sum()}
    pub fn bytes(&self)->usize{self.class.capacity()*4+self.adj.capacity()*32+self.size.capacity()*4+(self.now.capacity()+self.next.capacity())*size_of::<Cell>()}
    pub fn step(&mut self,phase:Phase)->Result<Flow,&'static str>{
        if !phase.valid(){return Err("invalid phase")}
        let mut flow=Flow::default();
        for(i,&ns)in self.adj.iter().enumerate(){
            let(c,f)=local(self.now[i],ns.map(|q|if q==MISSING{None}else{Some(self.now[q as usize])}),phase);
            self.next[i]=c;flow.add(f,self.size[i] as i64);
        }
        std::mem::swap(&mut self.now,&mut self.next);Ok(flow)
    }
    // Full recertification, not inferred local edits or automatic merging; transaction is atomic.
    pub fn edit_many(&mut self,patch:&[(usize,Cell)])->Result<i64,&'static str>{
        let mut edits=BTreeMap::new();for &(i,c) in patch{if i>=self.class.len()||!valid(c)||edits.insert(i,c).is_some(){return Err("invalid or duplicate edit")}}
        let mut x=self.expand();let mut delta=0;
        for(i,c)in edits{delta+=c.mass()-x[i].mass();x[i]=c;}
        let replacement=Self::new(self.top,&x)?;*self=replacement;Ok(delta)
    }
}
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
