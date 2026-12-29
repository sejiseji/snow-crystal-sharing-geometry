use scsg::{*,branch::*};use std::{time::Instant,fs::File,io::{BufWriter,Write}};
fn uniform(p:Profile)->Contract{Contract::uniform(p).unwrap()}
fn p(i:i64)->Profile{profile([0,38,1,0,0,0,0],0,Some(i))}
fn plans(kind:&str,paths:usize,steps:usize)->Vec<Vec<Contract>>{
 (0..steps).map(|t|(0..paths).map(|i|{
 let v=match kind{"prefix"=>if t<60{55}else if t<90{42+(i%8)as i64*4}else{40+i as i64},"distinct"=>30+i as i64,"wide"=>if t<70{55}else{25+i as i64},"same"=>55,_=>unreachable!()};
 uniform(p(v))
 }).collect()).collect()
}
fn check(g:&Grid,q:&Quot,x:&[Cell],plans:&[Vec<Contract>])->(usize,usize,usize,usize,usize){
 let n=plans[0].len();let mut bank=BranchBank::new(g,q,x,n,8_000_000).unwrap();let mut full=vec![x.to_vec();n];let mut next=full.clone();let mut flow=vec![Flow::default();n];let(mut tasks,mut cells,mut state_peak,mut rejoin)=(0,0,0,0);
 for cs in plans{let r=bank.step(cs).unwrap();tasks+=r.transitions;cells+=r.evaluated_cells;state_peak=state_peak.max(r.stored_cells);rejoin+=r.rejoined_transitions;
  for i in 0..n{let f=reference(g,&full[i],&mut next[i],cs[i].profile(),cs[i].overrides()).unwrap();std::mem::swap(&mut full[i],&mut next[i]);flow[i].add(f,1);assert_eq!(bank.expand(i).unwrap(),full[i]);assert_eq!(bank.ledger(i),Some(flow[i]));}
 }
 (tasks,cells,state_peak,rejoin,bank.unique())
}
fn bench(kind:&str,paths:usize,steps:usize){
 let g=Grid::new(18,2).unwrap();let q=Quot::build(&g);let x=g.seed(55*SCALE).unwrap();let plans=plans(kind,paths,steps);
 let(t,c,m,rejoin,final_unique)=check(&g,&q,&x,&plans);
 println!("FULL CHECK {kind}: paths={paths} steps={steps} direct_calls={} branch_calls={t} full_cell_evals={} branch_cell_evals={c} peak_unique_state_cells={m} independent_quotient_cells={} rejoined_transitions={rejoin} final_unique={final_unique}",steps*paths,steps*paths*g.points().len(),paths*q.representative_count());
 let mut runs=vec![];
 for k in 0..7{
  let start=Instant::now();let mut direct:Vec<_>=(0..paths).map(|_|Engine::direct(&g,&x).unwrap()).collect();let ds=start.elapsed().as_secs_f64()*1e3;
  let start=Instant::now();let mut per:Vec<_>=(0..paths).map(|_|Engine::new(&g,&q,&x).unwrap()).collect();let ps=start.elapsed().as_secs_f64()*1e3;
  let start=Instant::now();let mut shared=BranchBank::new(&g,&q,&x,paths,8_000_000).unwrap();let bs=start.elapsed().as_secs_f64()*1e3;
  let mut dl=vec![Flow::default();paths];let mut pl=dl.clone();
  let independent=|bank:&mut Vec<Engine>,flow:&mut Vec<Flow>|{let start=Instant::now();for cs in &plans{for(i,c)in cs.iter().enumerate(){flow[i].add(bank[i].step(c.profile(),c.overrides()).unwrap().flow,1);}}start.elapsed().as_secs_f64()*1e3};
  let branch=|b:&mut BranchBank|{let start=Instant::now();for cs in &plans{b.step(cs).unwrap();}start.elapsed().as_secs_f64()*1e3};
  let(a,b,c)=if k%2==0{(independent(&mut direct,&mut dl),independent(&mut per,&mut pl),branch(&mut shared))}else{let c=branch(&mut shared);let b=independent(&mut per,&mut pl);(independent(&mut direct,&mut dl),b,c)};
  for i in 0..paths{assert_eq!(direct[i].expand(),shared.expand(i).unwrap());assert_eq!(per[i].expand(),shared.expand(i).unwrap());assert_eq!(dl[i],pl[i]);assert_eq!(Some(dl[i]),shared.ledger(i));}
  runs.push([a,b,c,ds,ps,bs]);println!("RUN {kind} {k}: direct={a:.3} per_quotient={b:.3} branch={c:.3} init_direct={ds:.3} init_per={ps:.3} init_branch={bs:.3}")
 }
 print!("MEDIAN {kind}:");for j in 0..6{let mut vs:Vec<_>=runs.iter().map(|a|a[j]).collect();vs.sort_by(f64::total_cmp);print!(" {}={:.3}",["direct_ms","per_quotient_ms","branch_ms","init_direct_ms","init_per_ms","init_branch_ms"][j],vs[3]);}println!();
}
fn export(g:&Grid,x:&[Cell],name:&str){
 let mut w=BufWriter::new(File::create(format!("results/{name}.csv")).unwrap());writeln!(w,"q,r,z,vapor,ice,solid").unwrap();for(P(a,b,c),s)in g.points().iter().zip(x){writeln!(w,"{a},{b},{c},{},{},{}",s.vapor,s.ice,i32::from(s.solid())).unwrap()}
 let surf=Surface::new(g,&x.iter().map(|c|c.solid()).collect::<Vec<_>>()).unwrap();
 let mut w=BufWriter::new(File::create(format!("results/{name}.faces")).unwrap());for &(i,k)in surf.faces(){let P(a,b,c)=g.points()[i];writeln!(w,"{a},{b},{c},{k}").unwrap();}
}
fn gallery(){
 let g=Grid::new(40,6).unwrap();let q=Quot::build(&g);let x=g.seed(45*SCALE).unwrap();let mut bank=BranchBank::new(&g,&q,&x,1,8_000_000).unwrap();
 let base=profile([0,38,1,0,0,0,0],0,Some(45));let mut states=vec![x];let mut ledgers=vec![Flow::default()];let mut calls=0;let mut eval=0;
 let variants=[(0,0,0,38),(1,0,0,45),(2,0,0,55),(3,0,0,65),(5,1,0,60),(9,2,0,70),(1,0,1,45),(2,0,2,55),(1,0,5,45),(1,1,1,52),(0,0,0,75),(12,3,0,72)];
 for t in 0..480{
  if t==240{for _ in 1..variants.len(){bank.fork(0).unwrap();states.push(states[0].clone());ledgers.push(ledgers[0]);}println!("GALLERY forked {} paths at t=240: {} physical state",bank.path_count(),bank.unique());}
  let cs:Vec<_>=if t<240{vec![uniform(base)]}else{variants.iter().map(|&(mid,inner,b,v)|uniform(profile([0,38,mid,inner,inner,inner,inner],b,Some(v)))).collect()};
  let r=bank.step(&cs).unwrap();calls+=r.transitions;eval+=r.evaluated_cells;
  for i in 0..states.len(){let mut out=vec![Cell::default();states[i].len()];let f=reference(&g,&states[i],&mut out,cs[i].profile(),cs[i].overrides()).unwrap();states[i]=out;ledgers[i].add(f,1);assert_eq!(bank.expand(i).unwrap(),states[i]);assert_eq!(bank.ledger(i),Some(ledgers[i]));}
  if t==119||t==239{export(&g,&states[0],&format!("prefix-{:04}",t+1))}
 }
 for(i,s)in states.iter().enumerate(){let name=format!("variant-{:02}",i+1);export(&g,s,&name);let occ:Vec<_>=g.points().iter().zip(s).filter_map(|(p,c)|c.solid().then_some(p)).collect();println!("GALLERY {name} profile={:?} cells={} r={} z={} gross={:?}",variants[i],occ.len(),occ.iter().map(|p|p.radius()).max().unwrap(),occ.iter().map(|p|p.2.abs()).max().unwrap(),bank.ledger(i).unwrap());}
 println!("GALLERY final unique={} transitions={calls} cell_evals={eval}",bank.unique());
}
fn main(){for(k,p,t)in[("same",128,100),("prefix",96,120),("distinct",24,100),("wide",256,80)]{bench(k,p,t);}gallery();}
