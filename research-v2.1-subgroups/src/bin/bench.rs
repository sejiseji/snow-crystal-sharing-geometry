use std::hint::black_box;
use std::time::Instant;
use scsg::{Cell, Flow, Grid, P, Quot, SCALE};
use scsg::{adaptive::Adaptive,reversible};
use scsg_subgroups::{fixture,phase_at,Plans,State,Symmetry};

struct Sample{final_state:Vec<Cell>,prep_ms:f64,hot_ms:f64,evaluations:usize,flow:Flow,mode:String,state_bytes:usize}
fn ms(t:Instant)->f64{t.elapsed().as_secs_f64()*1000.}
fn direct(g:&Grid,x:&[Cell],steps:usize)->Sample{
    let t=Instant::now();let mut a=x.to_vec();let mut b=x.to_vec();let prep_ms=ms(t);
    let t=Instant::now();let mut flow=Flow::default();
    for i in 0..steps{let f=reversible::step(g,&a,&mut b,black_box(phase_at(i))).unwrap();flow.add(f,1);std::mem::swap(&mut a,&mut b);}
    let hot_ms=ms(t);
    Sample{final_state:a,prep_ms,hot_ms,evaluations:g.points().len()*steps,flow,mode:"Direct".into(),state_bytes:x.len()*2*size_of::<Cell>()}
}
fn acs(g:&Grid,q:&Quot,x:&[Cell],steps:usize)->Sample{
    let t=Instant::now();let mut a=Adaptive::new(q,x).unwrap();let prep_ms=ms(t);
    let t=Instant::now();let(mut flow,mut evaluations)=(Flow::default(),0);
    for i in 0..steps{let r=a.step(black_box(phase_at(i))).unwrap();flow.add(r.flow,1);evaluations+=r.evaluations;}
    let hot_ms=ms(t);let y=a.expand();assert_eq!(y.len(),g.points().len());
    Sample{final_state:y,prep_ms,hot_ms,evaluations,flow,mode:format!("{:?}",a.mode()),state_bytes:0}
}
fn subgroup(g:&Grid,plans:&Plans,x:&[Cell],steps:usize)->Sample{
    let t=Instant::now();let mut a=State::new(plans,x).unwrap();let prep_ms=ms(t);
    let t=Instant::now();let(mut flow,mut evaluations)=(Flow::default(),0);
    for i in 0..steps{let r=a.step(black_box(phase_at(i))).unwrap();flow.add(r.flow,1);evaluations+=r.evaluated;}
    let hot_ms=ms(t);let y=a.expand();assert_eq!(y.len(),g.points().len());
    Sample{final_state:y,prep_ms,hot_ms,evaluations,flow,mode:format!("{:?}",a.mode()),state_bytes:a.state_payload_bytes()}
}
fn verify(a:&Sample,b:&Sample){assert_eq!(a.final_state,b.final_state);assert_eq!(a.flow,b.flow);}
fn main(){
    let g=Grid::new(32,6).unwrap();let n=g.points().len();
    // Report full topology preparation separately. No direct topology-plan cost.
    println!("kind,case,repeat,method,cells,steps,prep_ms,hot_ms,evals,mode,state_payload_bytes,topology_payload_bytes,supplied,released");
    for k in 0..7{
        let (pms,qms,bytes);
        if k%2==0{let t=Instant::now();let p=Plans::new(&g).unwrap();pms=ms(t);bytes=p.topology_payload_bytes();let t=Instant::now();let q=Quot::build(&g);qms=ms(t);black_box(q);}
        else{let t=Instant::now();let q=Quot::build(&g);qms=ms(t);black_box(q);let t=Instant::now();let p=Plans::new(&g).unwrap();pms=ms(t);bytes=p.topology_payload_bytes();}
        println!("topology,all,{k},subgroup,{n},0,{pms},0,0,all,0,{bytes},0,0");
        println!("topology,all,{k},acs,{n},0,{qms},0,0,all,0,0,0,0");
    }
    let plans=Plans::new(&g).unwrap();let q=Quot::build(&g);
    let mut sparse=g.seed(67*SCALE).unwrap();let i=g.index_of(P(17,0,0)).unwrap();sparse[i].vapor+=101;
    let mut cases=vec![];
    for s in Symmetry::ALL{cases.push((format!("dense_{s:?}"),fixture(&g,s,20270103),96));}
    cases.push(("sparse_C1".into(),sparse,12));
    for (name,x,steps) in cases{
        // All three methods warm once for the same input; no timings exported.
        let a=direct(&g,&x,steps);let b=acs(&g,&q,&x,steps);let c=subgroup(&g,&plans,&x,steps);
        verify(&a,&b);verify(&a,&c);
        for k in 0..7{
            let mut samples=Vec::new();
            // Latin order / reversed order across repeats, all independent states.
            for j in 0..3{
                let z=if k%2==0{(j+k)%3}else{(3+k%3-j)%3};
                let (tag,s)=match z{0=>("direct",direct(&g,&x,steps)),1=>("acs",acs(&g,&q,&x,steps)),_=>("subgroup",subgroup(&g,&plans,&x,steps))};
                samples.push((tag,s));
            }
            verify(&samples[0].1,&samples[1].1);verify(&samples[0].1,&samples[2].1);
            for (tag,s) in samples{
                println!("run,{name},{k},{tag},{n},{steps},{},{},{},{},{},{},{},{}",s.prep_ms,s.hot_ms,s.evaluations,s.mode,s.state_bytes,if tag=="subgroup"{plans.topology_payload_bytes()}else{0},s.flow.supplied,s.flow.released);
            }
        }
    }
}
