use scsg::{*,composition::*};use std::{fs::File,io::{BufWriter,Write},time::Instant};
fn profile_for(v:i64,open:bool)->Profile{profile([0,38,1,0,0,0,0],0,open.then_some(v))}
fn export(g:&Grid,s:&[Cell],name:&str){
 let mut f=BufWriter::new(File::create(format!("results/{name}.csv")).unwrap());writeln!(f,"q,r,z,vapor,ice,solid").unwrap();for(P(q,r,z),c)in g.points().iter().zip(s){writeln!(f,"{q},{r},{z},{},{},{}",c.vapor,c.ice,i32::from(c.solid())).unwrap();}
 let surf=Surface::new(g,&s.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();let mut f=BufWriter::new(File::create(format!("results/{name}.faces")).unwrap());for &(i,k)in surf.faces(){let P(a,b,c)=g.points()[i];writeln!(f,"{a},{b},{c},{k}").unwrap();}
}
fn verify(name:&str,l:P,r:P,v:i64,open:bool,steps:usize){
 let g=Grid::new(38,4).unwrap();let p=profile_for(v,open);let v=v*SCALE;
 let a=SingleCache::build(&g,l,v,p,steps).unwrap();let b=SingleCache::build(&g,r,v,p,steps).unwrap();let mut comp=Composition::new(&g,&a,&b).unwrap();
 let mut direct=initial(&g,&[l,r],v).unwrap();let mut next=direct.clone();let mut ledger=Flow::default();let m0=mass(&direct);
 let(mut total,mut first_overlap,mut first_state_diff,mut first_shape_diff,mut max_corr,mut max_eval)=(0,0,0,0,0,0);
 let mut trace=BufWriter::new(File::create(format!("results/{name}-trace.txt")).unwrap());
 for t in 1..=steps{
  let f=reference(&g,&direct,&mut next,p,&Overrides::new()).unwrap();std::mem::swap(&mut direct,&mut next);ledger.add(f,1);
  let rep=comp.step().unwrap();assert_eq!(rep.flow,f);assert_eq!(comp.state(),direct);assert_eq!(comp.ledger(),ledger);assert_eq!(mass(comp.state()),m0+ledger.net());
  total+=rep.evaluated;max_corr=max_corr.max(rep.corrections);max_eval=max_eval.max(rep.evaluated);
  if rep.overlap_frontier>0&&first_overlap==0{first_overlap=t}if rep.corrections>0&&first_state_diff==0{first_state_diff=t}
  let naive=comp.naive(); // priority used only as diagnostic; compare actual occupied union separately at display.
  let al=a.expand(t).unwrap();let br=b.expand(t).unwrap();
  let mut only_ind=0;let mut only_act=0;
  for (i,c)in direct.iter().enumerate(){let ind=al[i].solid()||br[i].solid();if ind&&!c.solid(){only_ind+=1}else if !ind&&c.solid(){only_act+=1}}
  if only_ind+only_act>0&&first_shape_diff==0{first_shape_diff=t}
  assert_eq!(rep.corrections,naive.iter().zip(&direct).filter(|(a,b)|a!=b).count());
  writeln!(trace,"{t},{},{},{},{},{},{},{},{},{}",rep.evaluated,rep.overlap_frontier,rep.correction_frontier,rep.corrections,only_ind,only_act,ledger.supplied,ledger.released,mass(&direct)).unwrap();
  if t==steps||t==steps/2{
   export(&g,&direct,&format!("{name}-actual-{t:04}"));let union:Vec<Cell>=al.iter().zip(&br).map(|(x,y)|if x.solid(){*x}else{*y}).collect();export(&g,&union,&format!("{name}-independent-{t:04}"));
   let mut delta=BufWriter::new(File::create(format!("results/{name}-delta-{t:04}.tsv")).unwrap());
   writeln!(delta,"q\tr\tz\tvapor_delta\tice_delta\tactual_solid\tindependent_solid").unwrap();
   for (i,P(q,r,z))in g.points().iter().enumerate(){writeln!(delta,"{q}\t{r}\t{z}\t{}\t{}\t{}\t{}",direct[i].vapor-naive[i].vapor,direct[i].ice-naive[i].ice,i32::from(direct[i].solid()),i32::from(union[i].solid())).unwrap();}
  }
 }
 let a_occ=direct.iter().filter(|x|x.solid()).count();let al=a.expand(steps).unwrap();let br=b.expand(steps).unwrap();let independent=al.iter().zip(&br).filter(|(x,y)|x.solid()||y.solid()).count();
 println!("PASS {name}: cells={} steps={steps} shared_field_solid={a_occ} independent_union_solid={independent} first_frontier_overlap={first_overlap} first_state_difference={first_state_diff} first_shape_difference={first_shape_diff} direct_evals={} recompute_evals={total} max_corrected={max_corr} max_frontier={max_eval} cache_entries={} cache_frontier_entries={} cache_logical_bytes={} cache_evals={} gross={ledger:?}",g.points().len(),g.points().len()*steps,a.state_entries()+b.state_entries(),a.frontier_entries()+b.frontier_entries(),a.logical_bytes()+b.logical_bytes(),a.evaluations()+b.evaluations());
}
fn bench(){
 let g=Grid::new(30,3).unwrap();let v=45*SCALE;let p=profile_for(45,true);let steps=120;let centers=[P(-16,0,0),P(16,0,0),P(0,-12,0),P(0,12,0)];
 let pairs:Vec<_>=(0..centers.len()).flat_map(|i|((i+1)..centers.len()).map(move|j|(i,j))).collect();
 let mut runs=vec![];
 for k in 0..7{
  let start=Instant::now();let caches:Vec<_>=centers.iter().map(|&pos|SingleCache::build(&g,pos,v,p,steps).unwrap()).collect();let pre=start.elapsed().as_secs_f64()*1000.;
  let mut direct:Vec<_>=pairs.iter().map(|&(i,j)|Engine::direct(&g,&initial(&g,&[centers[i],centers[j]],v).unwrap()).unwrap()).collect();
  let mut shared:Vec<_>=pairs.iter().map(|&(i,j)|Composition::new(&g,&caches[i],&caches[j]).unwrap()).collect();
  let mut dl=vec![Flow::default();pairs.len()];let direct_run=|xs:&mut Vec<Engine>,ls:&mut Vec<Flow>|{let t=Instant::now();for (i,x)in xs.iter_mut().enumerate(){for _ in 0..steps{ls[i].add(x.step(p,&Overrides::new()).unwrap().flow,1);}}t.elapsed().as_secs_f64()*1000.};
  let pair_run=|xs:&mut Vec<Composition>|{let t=Instant::now();let mut eval=0;for x in xs{for _ in 0..steps{eval+=x.step().unwrap().evaluated;}}(t.elapsed().as_secs_f64()*1000.,eval)};
  let(d,(s,e))=if k%2==0{(direct_run(&mut direct,&mut dl),pair_run(&mut shared))}else{let t=pair_run(&mut shared);(direct_run(&mut direct,&mut dl),t)};
  for i in 0..pairs.len(){assert_eq!(direct[i].expand(),shared[i].state());assert_eq!(dl[i],shared[i].ledger());}
  let records:usize=caches.iter().map(|c|c.state_entries()+c.flow_entries()+c.frontier_entries()).sum();let bytes:usize=caches.iter().map(|c|c.logical_bytes()).sum();println!("RUN {k}: pairs={} setup_ms={pre:.3} direct_ms={d:.3} cached_pair_ms={s:.3} direct_evals={} interaction_evals={e} cached_records={records} cached_logical_bytes={bytes}",pairs.len(),g.points().len()*steps*pairs.len());
  runs.push([pre,d,s,pre+s]);
 }
 print!("MEDIAN");for j in 0..4{let mut v:Vec<_>=runs.iter().map(|x|x[j]).collect();v.sort_by(f64::total_cmp);print!(" {}={:.3}",["setup_ms","direct_ms","cached_pair_ms","setup_plus_pair_ms"][j],v[3]);}println!();
}
fn dense_bench(){
 let g=Grid::new(30,3).unwrap();let v=45*SCALE;let p=profile_for(45,true);let steps=200;let l=P(-3,0,0);let r=P(3,0,0);
 let mut runs=vec![];for k in 0..7{
  let t=Instant::now();let a=SingleCache::build(&g,l,v,p,steps).unwrap();let b=SingleCache::build(&g,r,v,p,steps).unwrap();let pre=t.elapsed().as_secs_f64()*1000.;
  let mut direct=Engine::direct(&g,&initial(&g,&[l,r],v).unwrap()).unwrap();let mut c=Composition::new(&g,&a,&b).unwrap();
  let dr=|d:&mut Engine|{let t=Instant::now();let mut f=Flow::default();for _ in 0..steps{f.add(d.step(p,&Overrides::new()).unwrap().flow,1);}(t.elapsed().as_secs_f64()*1000.,f)};
  let cr=|c:&mut Composition|{let t=Instant::now();let mut ev=0;for _ in 0..steps{ev+=c.step().unwrap().evaluated;}(t.elapsed().as_secs_f64()*1000.,ev)};
  let((d,f),(s,e))=if k%2==0{(dr(&mut direct),cr(&mut c))}else{let p=cr(&mut c);(dr(&mut direct),p)};assert_eq!(direct.expand(),c.state());assert_eq!(f,c.ledger());
  println!("DENSE RUN {k} pre={pre:.3} direct={d:.3} cached={s:.3} evals={e} full_evals={} cache_bytes={}",g.points().len()*steps,a.logical_bytes()+b.logical_bytes());runs.push([pre,d,s,pre+s]);
 }
 print!("DENSE MEDIAN");for j in 0..4{let mut v:Vec<_>=runs.iter().map(|r|r[j]).collect();v.sort_by(f64::total_cmp);print!(" {}={:.3}",["setup_ms","direct_ms","cached_pair_ms","setup_plus_pair_ms"][j],v[3]);}println!();
}
fn main(){
 verify("far",P(-17,0,0),P(17,0,0),45,true,240);
 verify("medium",P(-10,0,0),P(10,0,0),45,true,360);
 verify("close",P(-4,0,0),P(4,0,0),45,true,300);
 verify("closed",P(-7,0,0),P(7,0,0),55,false,240);
 bench();dense_bench();
}
