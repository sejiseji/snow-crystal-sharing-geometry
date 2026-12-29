//! Game-facing checked prism mesh; integer positions + exact oriented topology.
use super::*;
type V=[i32;3];
#[derive(Clone,Debug)]pub struct DrawMesh{pub vertices:Vec<V>,pub triangles:Vec<[usize;4]>,pub cells:usize,pub occupancy:Vec<P>}
const CORNERS:[[i32;2];6]=[[1,1],[0,2],[-1,1],[-1,-1],[0,-2],[1,-1]];
pub fn triadic(p:P)->usize {((p.0-p.1+p.2).rem_euclid(3))as usize}
fn face_vertices(p:P,k:u8)->Vec<V>{
 let P(q,r,z)=p;let x=2*q+r;let y=3*r;
 let top=CORNERS.map(|[a,b]|[x+a,y+b,2*z+1]);let bot=CORNERS.map(|[a,b]|[x+a,y+b,2*z-1]);
 match k{6=>top.to_vec(),7=>bot.iter().rev().copied().collect(),_=>{let a=(k as usize+5)%6;let b=k as usize;vec![bot[a],bot[b],top[b],top[a]]}}
}
fn det(a:V,b:V,c:V)->i64 {
 let a=a.map(i64::from);let b=b.map(i64::from);let c=c.map(i64::from);
 a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0])
}
impl DrawMesh{
 pub fn build(g:&Grid,occ:&[bool])->Result<Self,&'static str>{
 if occ.len()!=g.points.len(){return Err("invalid occupancy")}
 if g.layers==0{return Err("mesh requires interior vertical padding")}
 if occ.iter().zip(&g.points).any(|(&s,p)|s&&(p.radius()>=g.radius||p.2.abs()>=g.layers)){return Err("touches domain boundary")}
 let n=occ.iter().filter(|&&s|s).count();if n>50_000{return Err("mesh cell budget")}
 let mut mesh=Self{vertices:vec![],triangles:vec![],cells:n,occupancy:g.points.iter().zip(occ).filter_map(|(&p,&s)|s.then_some(p)).collect()};let mut index=BTreeMap::new();
 let faces=Surface::new(g,occ)?;
 for &(i,k) in faces.faces(){
  let p=g.points[i];let vs=face_vertices(p,k).iter().map(|&v|*index.entry(v).or_insert_with(||{let i=mesh.vertices.len();mesh.vertices.push(v);i})).collect::<Vec<_>>();
  for j in 1..vs.len()-1{mesh.triangles.push([vs[0],vs[j],vs[j+1],triadic(p)])}
 }
 mesh.verify()?;Ok(mesh)
 }
 pub fn verify(&self)->Result<(),&'static str>{
 if self.occupancy.len()!=self.cells||self.occupancy.iter().copied().collect::<BTreeSet<_>>().len()!=self.cells||self.vertices.iter().copied().collect::<BTreeSet<_>>().len()!=self.vertices.len(){return Err("duplicate vertex or occupancy mismatch")}
 if self.vertices.len()>800_000||self.triangles.len()>1_600_000||self.cells>50_000{return Err("mesh budget")}
 if self.cells==0{return if self.vertices.is_empty()&&self.triangles.is_empty(){Ok(())}else{Err("nonempty zero-cell mesh")}}
 let mut directed:BTreeMap<(usize,usize),(usize,usize)>=BTreeMap::new();
 let mut links=vec![BTreeMap::<usize,Vec<usize>>::new();self.vertices.len()];let mut volume=0i64;
 for &[a,b,c,col] in &self.triangles{
  if col>=3||a>=self.vertices.len()||b>=self.vertices.len()||c>=self.vertices.len()||a==b||b==c||c==a{return Err("invalid triangle")}
  let (u,v,w)=(self.vertices[a],self.vertices[b],self.vertices[c]);
  if [u,v,w].iter().flatten().any(|&x|!(-400..=400).contains(&x)){return Err("vertex range")}
  let ab=[v[0]-u[0],v[1]-u[1],v[2]-u[2]];let ac=[w[0]-u[0],w[1]-u[1],w[2]-u[2]];
  if [ab[1]*ac[2]-ab[2]*ac[1],ab[2]*ac[0]-ab[0]*ac[2],ab[0]*ac[1]-ab[1]*ac[0]]==[0;3]{return Err("zero area")}
  volume=volume.checked_add(det(u,v,w)).ok_or("volume overflow")?;
  for (x,y,z)in [(a,b,c),(b,c,a),(c,a,b)]{let e=directed.entry((x.min(y),x.max(y))).or_default();if x<y{e.0+=1}else{e.1+=1};links[x].entry(y).or_default().push(z);links[x].entry(z).or_default().push(y);}
 }
 if directed.values().any(|&v|v!=(1,1)){return Err("edge incidence")}
 for l in &links{
  if l.is_empty()||l.values().any(|v|v.len()!=2){return Err("vertex link degree")}
  let start=*l.keys().next().unwrap();let mut seen=BTreeSet::from([start]);let mut todo=vec![start];while let Some(i)=todo.pop(){for &j in &l[&i]{if seen.insert(j){todo.push(j)}}}
  if seen.len()!=l.len(){return Err("nonmanifold vertex link")}
 }
 if volume!=72*self.cells as i64{return Err("integer volume mismatch")}
 Ok(())
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn single_and_pair(){let g=Grid::new(5,2).unwrap();let mut x=vec![false;g.points.len()];x[g.index[&P(0,0,0)]]=true;let m=DrawMesh::build(&g,&x).unwrap();assert_eq!(m.triangles.len(),20);x[g.index[&P(1,0,0)]]=true;assert_eq!(DrawMesh::build(&g,&x).unwrap().triangles.len(),36)}
 #[test]fn reject_boundary_and_nonmanifold(){let g=Grid::new(5,2).unwrap();let mut x=vec![false;g.points.len()];x[g.index[&P(5,0,0)]]=true;assert!(DrawMesh::build(&g,&x).is_err());x.fill(false);x[g.index[&P(0,0,0)]]=true;x[g.index[&P(1,0,1)]]=true;assert!(DrawMesh::build(&g,&x).is_err())}
 #[test]fn empty_and_corrupt(){let g=Grid::new(5,2).unwrap();let mut x=vec![false;g.points.len()];assert!(DrawMesh::build(&g,&x).unwrap().triangles.is_empty());x[g.index[&P(0,0,0)]]=true;let mut m=DrawMesh::build(&g,&x).unwrap();m.triangles[0][3]=3;assert!(m.verify().is_err())}
 #[test]fn three_colors_all_neighbors(){let g=Grid::new(4,2).unwrap();for p in g.points(){for n in p.ns(){assert_ne!(triadic(*p),triadic(n))}}}
}
