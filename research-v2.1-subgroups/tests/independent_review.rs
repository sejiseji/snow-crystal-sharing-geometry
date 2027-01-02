use scsg::{Grid,P,Cell,Profile,SCALE,THRESHOLD,MAX_VAPOR,mass,reversible::{Phase,step}};
use scsg_subgroups::{Plans,State,Symmetry};
fn mode(g:&Grid,x:&[Cell],allowed:impl Fn(Symmetry)->bool)->Symmetry{
    [Symmetry::C6,Symmetry::C3,Symmetry::C2,Symmetry::C1].into_iter().filter(|&s|allowed(s)).find(|s|{
       g.points().iter().enumerate().all(|(i,&P(q,r,z))|{
          let (mut q,mut r)=(q,r);for _ in 0..s.stride(){(q,r)=(-r,q+r);}
          x[i]==x[g.index_of(P(q,r,z)).unwrap()]
       })
    }).unwrap()
}
fn pattern(g:&Grid,bits:u32,ring:&[usize])->Vec<Cell>{
   let a=Cell{vapor:MAX_VAPOR,ice:THRESHOLD-1};let b=Cell{vapor:0,ice:THRESHOLD+MAX_VAPOR};
   let mut x=vec![a;g.points().len()];
   for (j,&i) in ring.iter().enumerate(){if bits>>j&1==1{x[i]=b}}
   x
}
#[test]fn exhaustive_orbits_and_edits(){
  let g=Grid::new(1,0).unwrap();let p=Plans::new(&g).unwrap();
  let ring=[P(1,0,0),P(0,1,0),P(-1,1,0),P(-1,0,0),P(0,-1,0),P(1,-1,0)].map(|q|g.index_of(q).unwrap());
  for i in 0..64{
    let x=pattern(&g,i,&ring);let expected_initial=mode(&g,&x,|_|true);
    for j in 0..64{
      let y=pattern(&g,j,&ring);let mut s=State::new(&p,&x).unwrap();
      assert_eq!(s.mode(),expected_initial);
      let mut patch:Vec<_>=x.iter().zip(&y).enumerate().filter_map(|(k,(&a,&b))|(a!=b).then_some((k,b))).collect();
      patch.reverse();
      let e=s.edit_many(&patch).unwrap();
      let expected=mode(&g,&y,|s|s.stride()%expected_initial.stride()==0);
      assert_eq!(e.after,expected);assert_eq!(s.expand(),y);assert_eq!(e.mass_delta,mass(&y)-mass(&x));assert_eq!(s.mass(),mass(&y));
      let coarsened=mode(&g,&y,|_|true);assert_eq!(s.recertify(),(expected,coarsened));assert_eq!(s.expand(),y);
      let invalid=[(0,x[0]),(0,y[0])];assert!(s.edit_many(&invalid).is_err());assert_eq!(s.expand(),y);
      let phases=[Phase::Grow(Profile{prism:[0,64*SCALE,0,1,2,3,4],basal:64*SCALE,reservoir:Some(MAX_VAPOR)}), Phase::Thaw{rate:64*SCALE,reservoir:Some(0)}];
      let mut full=y;
      for ph in phases{
         let mut out=full.clone();let f=step(&g,&full,&mut out,ph).unwrap();
         let r=s.step(ph).unwrap();assert_eq!(r.flow,f);assert_eq!(s.expand(),out);assert_eq!(s.mass(),mass(&out));full=out;
      }
    }
  }
}
