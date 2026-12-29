use scsg_three_color::*;use std::{collections::BTreeSet,fs,io::{Write,BufWriter}};
fn read(name:&str)->BTreeSet<P>{let s=fs::read_to_string(format!("inputs/{name}.occ")).unwrap();let mut a=BTreeSet::new();for l in s.lines(){let n:Vec<i32>=l.split(',').map(|x|x.parse().unwrap()).collect();assert_eq!(n.len(),3);assert!(a.insert(P(n[0],n[1],n[2])));}a}
fn main(){
 for name in ["fern","branch"]{
  let h=History::new(read(&format!("{name}-early")),read(&format!("{name}-middle")),read(&format!("{name}-final"))).unwrap();let mut counts=[[0;3];2];let mut edges=0;let mut triangle=false;let mut reps=BTreeSet::new();
  for &p in h.cells(){let recipe=OrbitColorRecipe::from_point(p).unwrap();reps.insert(recipe.representative());let a=recipe.decode();assert_eq!(a,lattice(p));for phase in 0..3{assert_eq!(recipe.decode_phase(phase),palette_index(lattice(p),phase));}let b=h.epoch(p).unwrap();counts[0][a as usize]+=1;counts[1][b as usize]+=1;
   for n in p.neighbors(){if h.cells().contains(&n){assert_ne!(a,lattice(n));for phase in 0..3{assert_ne!(palette_index(a,phase),palette_index(lattice(n),phase));}edges+=1;}}
   let P(q,r,z)=p;if h.cells().contains(&P(q+1,r,z))&&h.cells().contains(&P(q,r+1,z)){triangle=true}
  }
  assert!(triangle);assert!(counts.iter().all(|c|c.iter().all(|&n|n>0)));
  let faces=fs::read_to_string(format!("inputs/{name}.faces")).unwrap();let mut f=BufWriter::new(fs::File::create(format!("results/{name}-labels.csv")).unwrap());writeln!(f,"q,r,z,side,lattice,epoch,phase1").unwrap();let mut nface=0;let mut fc=[[0;3];2];let mut seen=BTreeSet::new();
  for l in faces.lines(){let n:Vec<i32>=l.split(',').map(|x|x.parse().unwrap()).collect();assert_eq!(n.len(),4);let p=P(n[0],n[1],n[2]);let k=n[3]as usize;assert!(k<8&&h.cells().contains(&p)&&!h.cells().contains(&p.neighbors()[k]));assert!(seen.insert((p,k)));
   let a=OrbitColorRecipe::from_point(p).unwrap().decode();let b=h.epoch(p).unwrap();fc[0][a as usize]+=1;fc[1][b as usize]+=1;nface+=1;writeln!(f,"{},{},{},{k},{a},{b},{}",p.0,p.1,p.2,palette_index(a,1).unwrap()).unwrap();}
  let want:usize=h.cells().iter().map(|p|p.neighbors().iter().filter(|n|!h.cells().contains(n)).count()).sum();assert_eq!(want,nface);
  println!("PASS {name}: cells={} directed_occupied_edges={edges} three_clique={triangle} unique_geometry_orbits={} lattice_counts={:?} epoch_counts={:?} exposed_faces={nface} lattice_face_counts={:?} epoch_face_counts={:?}",h.cells().len(),reps.len(),counts[0],counts[1],fc[0],fc[1]);
 }
}
