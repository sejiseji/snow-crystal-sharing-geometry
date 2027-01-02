use scsg::{Grid,Cell,P,Flow,THRESHOLD,MAX_VAPOR,SCALE,Profile};
use scsg::reversible::{self,Phase};
use scsg_equitable::{State,Topology};
fn rnd(s:&mut u64,n:u64)->u64{*s=s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);(*s>>16)%n}
fn cell(s:&mut u64)->Cell{
 let ice=[0,1,THRESHOLD-1,THRESHOLD,THRESHOLD+1,THRESHOLD+MAX_VAPOR][rnd(s,6)as usize];
 let vapor=if ice>=THRESHOLD{0}else{[0,1,15,16,MAX_VAPOR-1,MAX_VAPOR,rnd(s,(MAX_VAPOR+1)as u64)as i64][rnd(s,7)as usize]};
 Cell{ice,vapor}
}
fn phase(s:&mut u64,t:usize)->Phase{
 let reservoir=match rnd(s,4){0=>None,1=>Some(0),2=>Some(MAX_VAPOR),_=>Some(rnd(s,(MAX_VAPOR+1)as u64)as i64)};
 if t%2==0{
  let mut prism=[0;7];for k in 1..7{prism[k]=rnd(s,(64*SCALE+1)as u64)as i64}
  Phase::Grow(Profile{prism,basal:rnd(s,(64*SCALE+1)as u64)as i64,reservoir})
 }else{Phase::Thaw{rate:rnd(s,(64*SCALE+1)as u64)as i64,reservoir}}
}
fn independent_step(g:&Grid,x:&[Cell],phase:Phase)->(Vec<Cell>,Flow){
 let mut out=Vec::with_capacity(x.len());let mut ledger=Flow::default();
 // Explicit source coordinates rather than stored adjacency or quotient signature.
 // Sum gross boundary exchanges separately, never only their net.
 for (i,&P(q,r,z)) in g.points().iter().enumerate(){
  let c=x[i];let n=[P(q+1,r,z),P(q,r+1,z),P(q-1,r+1,z),P(q-1,r,z),P(q,r-1,z),P(q+1,r-1,z),P(q,r,z+1),P(q,r,z-1)];
  let near=n.map(|p|g.index_of(p).map(|j|x[j]));
  let (res,rt,pr)=match phase{Phase::Grow(p)=>(p.reservoir,0,Some(p)),Phase::Thaw{rate,reservoir}=>(reservoir,rate,None)};
  let mut v=c.vapor;let mut ice=c.ice;let mut hs=0;let mut vs=0;
  if c.solid(){
   if pr.is_none(){for s in near.into_iter().flatten().filter(|s|!s.solid()){ice-=rt.min(ice0(c)/16).min((MAX_VAPOR-s.vapor)/16)}}
  }else{
   for (k,s) in near.into_iter().enumerate(){
    let f=match s{
     None=>{let f=res.map_or(0,|v|(v-c.vapor)/16);ledger.supplied+=f.max(0);ledger.released+=(-f).max(0);f},
     Some(s) if s.solid()=>{if k<6{hs+=1}else{vs+=1};if pr.is_none(){rt.min(s.ice/16).min((MAX_VAPOR-c.vapor)/16)}else{0}},
     Some(s)=>(s.vapor-c.vapor)/16,
    };v+=f;
   }
   if let Some(p)=pr{
    let attach=(p.prism[hs]+p.basal*vs).min(v);
    if ice+attach>=THRESHOLD{ice+=v;v=0}else{ice+=attach;v-=attach}
   }else{let thaw=rt.min(ice).min(MAX_VAPOR-v);v+=thaw;ice-=thaw;}
  }
  out.push(Cell{vapor:v,ice});
 }
 (out,ledger)
}
fn ice0(c:Cell)->i64{c.ice}
fn main(){
 let mut seed=103202701u64;let(mut cases,mut frames,mut values,mut edits,mut rejected,mut gross,mut compressed)=(0,0,0,0,0,0,0);
 for r in 1..=6 {for layer in [0,1,2,4] {
  let g=Grid::new(r,layer).unwrap();let t=Topology::new(&g);let n=g.points().len();
  for kind in 0..8 {
   let mut x=match kind{
    0=>g.seed(0).unwrap(),1=>g.seed(MAX_VAPOR).unwrap(),2=>vec![Cell{ice:0,vapor:MAX_VAPOR/2};n],3=>vec![Cell{ice:THRESHOLD,vapor:0};n],
    _=> (0..n).map(|_|cell(&mut seed)).collect(),
   };
   // Force mirror or z-reflection fixtures without requiring C6.
   if kind==5 || kind==6 || kind==7 {let old=x.clone();for(i,&p)in g.points().iter().enumerate(){
    let q=if kind==5{p.min(P(p.1,p.0,p.2))}else if kind==6{p.min(P(p.0,p.1,-p.2))}else{p.min(P(p.1,p.0,p.2)).min(P(p.0,p.1,-p.2)).min(P(p.1,p.0,-p.2))};
    x[i]=old[g.index_of(q).unwrap()];
   }}
   let mut a=State::new(&t,&x).unwrap();compressed+=usize::from(a.count()<n);cases+=1;
   let mut refout=x.clone();
   for time in 0..18{
    if time%6==3{
      let i=rnd(&mut seed,n as u64)as usize;let c=cell(&mut seed);let old=scsg::mass(&x);
      let j=(i+1)%n;let d=cell(&mut seed);
      x[i]=c;x[j]=d;assert_eq!(a.edit_many(&[(i,c),(j,d)]).unwrap(),scsg::mass(&x)-old);assert_eq!(a.expand(),x);edits+=2;
      for patch in [vec![(i,c),(i,d)],vec![(n,c)],vec![(i,Cell{ice:THRESHOLD,vapor:1})],vec![(i,Cell{ice:-1,vapor:0})]]{
        let old=a.expand();let before=a.count();assert!(a.edit_many(&patch).is_err());assert_eq!(a.expand(),old);assert_eq!(a.count(),before);rejected+=1;
      }
      assert!(a.step(Phase::Thaw{rate:-1,reservoir:None}).is_err());assert_eq!(a.expand(),x);rejected+=1;
    }
    let p=phase(&mut seed,time);let (expected,f)=independent_step(&g,&x,p);
    let fref=reversible::step(&g,&x,&mut refout,p).unwrap();
    assert_eq!(expected,refout);assert_eq!(f,fref);
    assert_eq!(a.step(p).unwrap(),f);assert_eq!(a.expand(),expected);assert_eq!(a.mass(),scsg::mass(&x)+f.net());
    gross+=usize::from(f.supplied>0 && f.released>0);
    frames+=1;values+=n*2;x=expected;
   }
  }
 }}
 // Explicit H/V negative: identical untyped solid count, different prism/basal.
 let g=Grid::new(3,2).unwrap();let mut x=vec![Cell{ice:0,vapor:80*SCALE};g.points().len()];
 for p in [P(-1,0,0),P(2,0,1)]{x[g.index_of(p).unwrap()]=Cell{ice:THRESHOLD,vapor:0}}
 let p=Phase::Grow(scsg::profile(scsg::PLATE,1,None));
 let (y,_)=independent_step(&g,&x,p);
 assert_eq!(y[g.index_of(P(0,0,0)).unwrap()].ice,38*SCALE);
 assert_eq!(y[g.index_of(P(2,0,0)).unwrap()].ice,SCALE);
 // Gross can be nonzero on both channels despite zero net.
 let g=Grid::new(1,0).unwrap();let mut x=vec![Cell{ice:0,vapor:MAX_VAPOR/2};g.points().len()];
 x[g.index_of(P(1,0,0)).unwrap()].vapor=0;x[g.index_of(P(-1,0,0)).unwrap()].vapor=MAX_VAPOR;
 let p=Phase::Grow(Profile{prism:[0;7],basal:0,reservoir:Some(MAX_VAPOR/2)});
 let (_,f)=independent_step(&g,&x,p);assert!(f.supplied>0&&f.released>0&&f.net()==0);
 let top=Topology::new(&g);let mut a=State::new(&top,&x).unwrap();assert_eq!(a.step(p).unwrap(),f);
 println!("{{\"status\":\"PASS\",\"cases\":{cases},\"frames\":{frames},\"cell_scalars\":{values},\"edits\":{edits},\"invalid_rejections\":{rejected},\"gross_both_nonzero_frames\":{gross},\"initial_compressed\":{compressed},\"zero_net_gross_supply\":{},\"zero_net_gross_release\":{}}}",f.supplied,f.released);
}
