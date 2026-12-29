//! Bounded Leaf Crystal Sharing (BLCS): geometric subset LOD, exact stored restoration.
use super::*;
use std::collections::VecDeque;
pub struct Lod<'a>{g:&'a Grid,original:Vec<bool>,current:Vec<bool>,rounds:Vec<Vec<usize>>}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Certificate{pub rounds:usize,pub removed:usize,pub max_graph_distance:usize}
impl<'a> Lod<'a>{
 pub fn new(g:&'a Grid,occupied:&[bool])->Result<Self,&'static str>{
 if occupied.len()!=g.points.len()||!occupied.iter().any(|&s|s){return Err("invalid / empty occupancy")}
 Ok(Self{g,original:occupied.to_vec(),current:occupied.to_vec(),rounds:vec![]})
 }
 pub fn current(&self)->&[bool]{&self.current}
 pub fn original(&self)->&[bool]{&self.original}
 pub fn simplify(&mut self,k:usize)->Result<Certificate,&'static str>{
 if k>64{return Err("round budget")}
 self.current.clone_from(&self.original);self.rounds.clear();
 for _ in 0..k{
  let deg:Vec<_>=self.g.adj.iter().map(|ns|ns.iter().flatten().filter(|&&j|self.current[j]).count()).collect();
  let remove:Vec<_>=(0..self.current.len()).filter(|&i|self.current[i] && deg[i]==1 && self.g.adj[i].iter().flatten().any(|&j|self.current[j]&&deg[j]>1)).collect();
  if remove.is_empty(){break}
  for &i in &remove{self.current[i]=false}self.rounds.push(remove);
 }
 let d=self.certificate()?;assert!(d.max_graph_distance<=k);Ok(d)
 }
 pub fn certificate(&self)->Result<Certificate,&'static str>{
 let n=self.current.len();let mut dist=vec![usize::MAX;n];let mut queue=VecDeque::new();
 for i in 0..n{if self.current[i]{if !self.original[i]{return Err("outside original")}dist[i]=0;queue.push_back(i)}}
 while let Some(i)=queue.pop_front(){for &j in self.g.adj[i].iter().flatten(){if self.original[j]&&dist[j]==usize::MAX{dist[j]=dist[i]+1;queue.push_back(j)}}}
 let mut max=0;let mut removed=0;for i in 0..n{if self.original[i]{if dist[i]==usize::MAX{return Err("lost component")}max=max.max(dist[i]);removed+=usize::from(!self.current[i])}}
 Ok(Certificate{rounds:self.rounds.len(),removed,max_graph_distance:max})
 }
 pub fn restore(&mut self){for round in self.rounds.iter().rev(){for &i in round{self.current[i]=true}}self.rounds.clear();assert_eq!(self.current,self.original)}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn path_keeps_middle_and_bound(){let g=Grid::new(8,1).unwrap();let mut x=vec![false;g.points.len()];for q in -5..=5{x[g.index[&P(q,0,0)]]=true}let mut l=Lod::new(&g,&x).unwrap();let c=l.simplify(3).unwrap();assert_eq!(c,Certificate{rounds:3,removed:6,max_graph_distance:3});l.restore();assert_eq!(l.current(),x)}
 #[test]fn isolated_and_pair_survive(){let g=Grid::new(7,2).unwrap();let mut x=vec![false;g.points.len()];for p in [P(-5,0,0),P(2,0,0),P(3,0,0)]{x[g.index[&p]]=true}let mut l=Lod::new(&g,&x).unwrap();assert_eq!(l.simplify(64).unwrap().removed,0);assert_eq!(l.current(),x)}
 #[test]fn symmetry_preserved(){let g=Grid::new(8,2).unwrap();let mut x=vec![false;g.points.len()];for i in 0..6{for q in 0..=6{let p=(0..i).fold(P(q,0,0),|p,_|p.rot());x[g.index[&p]]=true}}let mut l=Lod::new(&g,&x).unwrap();l.simplify(4).unwrap();for (i,p) in g.points.iter().enumerate(){assert_eq!(l.current()[i],l.current()[g.index[&p.rot()]])}l.restore();assert_eq!(l.current(),x)}
 #[test]fn refuse_empty_and_excess(){let g=Grid::new(3,1).unwrap();assert!(Lod::new(&g,&vec![false;g.points.len()]).is_err());let x=g.seed(0).unwrap().iter().map(|c|c.solid()).collect::<Vec<_>>();let mut l=Lod::new(&g,&x).unwrap();assert!(l.simplify(65).is_err());assert_eq!(l.current(),x)}
}
