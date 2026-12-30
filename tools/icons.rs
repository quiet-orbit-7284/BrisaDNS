//! Rasterização dos mesmos sete símbolos e tamanhos usados na versão 0.22.
use super::Resources;
const GLYPHS: &[u8] = include_bytes!("../src/glyphs.bin");

fn rounded(x:f64,y:f64,l:f64,t:f64,r:f64,b:f64,radius:f64) -> bool {
    let dx=(l+radius-x).max(0.0).max(x-r+radius);
    let dy=(t+radius-y).max(0.0).max(y-b+radius);
    dx*dx+dy*dy<=radius*radius
}
fn symbol(k:usize,x:f64,y:f64)->bool {
    let line=|x0:f64,y0:f64,x1:f64,y1:f64| {
        let (a,b)=(x1-x0,y1-y0);
        let f=(((x-x0)*a+(y-y0)*b)/(a*a+b*b)).clamp(0.,1.);
        (x-x0-a*f).powi(2)+(y-y0-b*f).powi(2)<=25.
    };
    match k {
        1 => (7.0..57.0).contains(&x) && (7.0..57.0).contains(&y)
            && GLYPHS[((y-7.)*64./50.) as usize*64+((x-7.)*64./50.) as usize]>120,
        2 => line(19.,19.,45.,45.) || line(19.,45.,45.,19.),
        3 => line(15.,32.,27.,44.) || line(27.,44.,50.,20.),
        4 => [16.,32.,48.].iter().any(|&c| (x-c).powi(2)+(y-32.).powi(2)<=30.25),
        5 => [18.,36.].iter().any(|&l|rounded(x,y,l,14.,l+10.,50.,3.)),
        6 => line(21.,16.,21.,46.) || line(21.,46.,45.,46.),
        7 => line(32.,15.,32.,33.) || (x-32.).powi(2)+(y-48.).powi(2)<=30.25,
        _ => unreachable!(),
    }
}

fn icon(n:u32,k:usize)->Vec<u8> {
    let mut data=Vec::new();
    for word in [40,n,n*2,0x00200001,0,n*n*4,0,0,0,0] {data.extend(word.to_le_bytes());}
    let color=[0u32,0x008273,0xff8796,0x64efbb,0xffcd66,0xffb765,0x87ccff,0xff756d][k];
    let ink=if k==1 {[255,255,255]}else{[57,37,16]};
    let mut mask=Vec::new();
    let samples=if n<=32 {4u32}else{2};
    let coord=|p:u32,s:u32| (p as f64+(s as f64+0.5)/samples as f64)*64./n as f64;
    for j in (0..n).rev() {
        let mut row=vec![0u8; (n.div_ceil(32)*4) as usize];
        for i in 0..n {
            let (mut on,mut bar)=(0u32,0u32);
            for dy in 0..samples {
                for dx in 0..samples {
                    let (x,y)=(coord(i,dx),coord(j,dy));
                    if rounded(x,y,1.,1.,63.,63.,15.) {
                        on+=1;
                        bar+=symbol(k,x,y) as u32;
                    }
                }
            }
            for (idx,c) in ink.into_iter().enumerate() {
                let bg=(color>>(idx*8))&255;
                data.push(((c*bar+bg*(on-bar))/on.max(1)) as u8);
            }
            data.push((255.*on as f64/(samples*samples) as f64).round_ties_even() as u8);
            if on==0 {row[i as usize/8]|=1<<(7-i%8);}
        }
        mask.extend(row);
    }
    data.extend(mask);
    data
}

pub(super) fn insert(res:&mut Resources, groups:usize) {
    let mut id=0u16;
    for k in 1..=groups {
        let sizes:&[u8]=if k==1 {&[16,32,48,64]}else{&[16,20,24,32,40,48]};
        let mut list=vec![0,0,1,0,sizes.len() as u8,0];
        for &n in sizes {
            id+=1;
            let data=icon(n.into(),k);
            res.add(3,id,&data);
            list.extend([n,n,0,0,1,0,32,0]);
            list.extend((data.len() as u32).to_le_bytes());
            list.extend(id.to_le_bytes());
        }
        res.add(14,k as u16,&list);
    }
}
