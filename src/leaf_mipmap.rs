pub fn dark_cutout(input:&[u8],width:usize,height:usize,levels:usize)->Vec<Vec<u8>>{
    let sl:Vec<f32>=(0..256).map(|i|{
        let x=i as f32/255.;
        let y=if x>=0.04045 {(((x as f64+0.055)/1.055).powf(2.4)) as f32}else{x/12.92};
        ((y*1023.+0.5).floor())/1023.
    }).collect();
    let ls:Vec<u8>=(0..1024).map(|i|{
        let x=i as f32/1023.;
        let y=if x>=0.0031308 {(1.055*(x as f64).powf(0.4166666666666667)-0.055) as f32}else{12.92*x};
        (y*255.+0.5).floor() as u8
    }).collect();
    fn coverage(data:&[u8],w:usize,h:usize,scale:f32)->f32{
        let mut total=0f32;
        let alpha=|x,y| (data[(y*w+x)*4+3] as f32/255.*scale).clamp(0.,1.);
        for y in 0..h.saturating_sub(1){for x in 0..w.saturating_sub(1){
            let (a,b,c,d)=(alpha(x,y),alpha(x+1,y),alpha(x,y+1),alpha(x+1,y+1));
            let mut count=0;
            for j in 0..4{for i in 0..4{
                let u=(i as f32+0.5)/4.;let v=(j as f32+0.5)/4.;
                let value=a*(1.-u)*(1.-v)+b*u*(1.-v)+c*(1.-u)*v+d*u*v;
                if value>0.5{count+=1;}
            }}
            total+=count as f32/16.;
        }}
        total/((w.saturating_sub(1)*h.saturating_sub(1)) as f32)
    }
    let mut first=input.to_vec();let mut min=usize::MAX;let mut dark=[0;3];
    for x in 0..width{for y in 0..height{
        let p=&input[(y*width+x)*4..][..4];let sum=p[0] as usize+p[1] as usize+p[2] as usize;
        if p[3]>0&&sum<min{min=sum;dark=[p[0],p[1],p[2]].map(|v|(v as u16*3/4)as u8);}
    }}
    for p in first.chunks_exact_mut(4){if p[3]==0{p[..3].copy_from_slice(&dark);}}
    let base=coverage(&first,width,height,1.);
    let mut out=vec![first];let(mut w,mut h)=(width,height);
    for _ in 0..levels{
        let prev=out.last().unwrap();let(w1,h1)=(w/2,h/2);assert!(w1>0&&h1>0);
        let mut next=vec![0;w1*h1*4];
        for y in 0..h1{for x in 0..w1{
            let p=[(2*y*w+2*x)*4,(2*y*w+2*x+1)*4,((2*y+1)*w+2*x)*4,((2*y+1)*w+2*x+1)*4];
            for k in 0..4{
                let s=p.iter().filter(|&&i|prev[i+3]!=0).map(|&i|sl[prev[i+k] as usize]).sum::<f32>()/4.;
                next[(y*w1+x)*4+k]=ls[(s*1023.).floor()as usize];
            }
        }}
        let(mut lo,mut hi,mut scale,mut best,mut best_err)=(0f32,4f32,1f32,1f32,f32::MAX);
        for _ in 0..5{
            let c=coverage(&next,w1,h1,scale);let err=(c-base).abs();
            if err<best_err{best_err=err;best=scale;}
            if c<base{lo=scale;}else if c>base{hi=scale;}else{break;}
            scale=(lo+hi)*0.5;
        }
        for p in next.chunks_exact_mut(4){p[3]=((p[3] as f32/255.*best+0.025).clamp(0.,1.)*255.).floor() as u8;}
        out.push(next);w=w1;h=h1;
    }
    out
}
