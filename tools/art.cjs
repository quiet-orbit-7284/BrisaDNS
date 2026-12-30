// Original artwork, exported only when the visual assets are updated.
// From the project root: node tools/art.cjs (Node, Inkscape and ImageMagick).
const fs=require("fs"),{execFileSync:run}=require("child_process");
fs.mkdirSync("build",{recursive:true});
function raster(name,src,width,type){
  const path="build/"+name;
  fs.writeFileSync(path+".svg",src);
  run("inkscape",[path+".svg","--export-width="+width,"-o",path+".png"]);
  run("convert",[path+".png","-alpha","off","-depth","8",type+":src/"+name+".bin"]);
}
function scene(night){
  let seed=81,rand=()=>((seed=seed*16807%2147483647)/2147483647);
  let c=(day,n)=>"#"+(night?n:day);
  let bg=c('f4f7f8','0d171e'),left=c('0b4148','112936');
  let a='<svg xmlns="http://www.w3.org/2000/svg" width="812" height="216" viewBox="0 0 812 216"><defs>';
  let grad=(id,cl,xy='x2="0" y2="1"')=>{
    a+='<linearGradient id="'+id+'" '+xy+'>';
    cl.forEach(([p,col,opacity=1])=>a+='<stop offset="'+p+'" stop-color="'+col+'" stop-opacity="'+opacity+'"/>');
    a+='</linearGradient>';
  };
  grad("sky",[[0,c('51aac4','122944')],[.34,c('a3d3d1','18516b')],[.57,c('ffdfab','438b9b')],[.74,c('ffa372','95c4c5')],[1,c('f7b980','639cab')]]);
  grad("haze",[[0,left],[.374,left],[.45,left,.91],[.53,left,.5],[.67,left,0]],'x2="1" y2="0.04"');
  grad("water",[[0,c('f2cb9c','658c9d')],[.22,c('89c8c0','27637d')],[1,c('277989','0c3447')]]);
  grad("ridge",[[0,c('447f92','204462')],[1,c('8cb6ad','487e8e')]]);
  grad("front",[[0,c('166574','173c59')],[1,c('318386','226480')]]);
  let glow=c('ffcb80','8ed9e8');
  a+='<radialGradient id="light"><stop stop-color="'+glow+'"/><stop offset="1" stop-color="'+glow+'" stop-opacity="0"/></radialGradient><clipPath id="clip"><rect width="812" height="216" rx="20"/></clipPath></defs>';
  const rect=(x,y,w,h,col,o=1)=>a+='<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" fill="'+col+'" opacity="'+o+'"/>';
  const circle=(x,y,r,col,o=1)=>a+='<circle cx="'+x+'" cy="'+y+'" r="'+r+'" fill="'+col+'" opacity="'+o+'"/>';
  const path=(d,fill,o=1)=>a+='<path d="'+d+'" fill="'+fill+'" opacity="'+o+'"/>';
  rect(0,0,812,216,bg);a+='<g clip-path="url(#clip)">';rect(0,0,812,216,'url(#sky)');
  circle(611,67,137,'url(#light)',night?.44:.87);
  if(night){
    for(let j=0;j<142;j++)circle(295+rand()*520,rand()*95,.2+rand()*.8,'#d9faff',.17+rand()*.75);
    for(let [x,y] of [[534,23],[681,44],[759,15],[462,57],[712,27]]){
      a+='<g transform="translate('+x+' '+y+')">';path("M0 -3 Q0 0 2.6 0 Q0 0 0 3.4 Q0 0 -2.6 0 Q0 0 0 -3","#cff8ff");a+='</g>';
    }
    circle(611,59,21,'#eefff7');circle(607,53,19,'#d3f3f3',.36);
    for(let [x,y,r] of [[615,64,3],[621,59,1.7],[605,46,3],[604,63,5]])circle(x,y,r,'#a0d8db',.25);
  }else{
    circle(611,72,29,'#fff7c9');circle(611,72,35,'#fffdd8',.17);
  }
  const cream=c('fff6db','90cbd7');
  for(let [x,y,w] of [[415,30,102],[655,52,128],[473,68,100],[576,87,100],[705,26,92],[391,57,44]]){
    a+='<g transform="translate('+x+','+y+') scale('+w/100+' 1)">';
    path('M0 0Q9 -2 22 -2Q27 -8 38 -6C49 -14 60 -11 66 -4Q77 -5 81 -2L100 0Z',cream,night?.1:.46);
    path('M-19 4L69 3L12 5Z',cream,night?.15:.54);a+='</g>';
  }
  // Faceted ridges and narrow bands of mist.
  path('M275 118L385 62L409 70L436 54L471 76L502 64L522 80L532 78L554 95L570 89L586 99L603 86L617 93L640 77L651 79L681 58L716 87L758 60L834 50V161H275Z',c('7d9faf','26516c'));
  path('M438 56L471 76L502 64L478 87L487 85L458 112M681 58L674 72L685 66L622 120L640 77L651 79Z',cream,.35);
  path('M300 70L387 41L408 62L415 64L447 82L475 96L510 104L526 100L568 122L599 111L656 97L693 89L721 64L755 50L776 34L835 50V168H300Z','url(#ridge)');
  path('M387 41L408 62L415 64L447 82L475 96L415 85L425 82L402 76Z M776 34L755 50L721 64L693 89L669 94L711 91L732 71L746 67L742 65Z',cream,.32);
  path('M309 111Q443 68 560 131Q493 98 398 97L293 154Z',cream,.12);
  path('M290 66L413 101L481 124L517 128L582 149L623 137L699 117L753 73L846 47V161H290Z','url(#front)');
  const p1=c('195869','11344e'),p2=c('104454','0b263b'),p3=c('092f3c','081e2d');
  function fir(x,y,h,col){
    let d='M0 -100L4 -84L2 -85L9 -70L6 -71L13 -56L8 -58L17 -40L12 -42L21 -22L15 -25L25 -7L2 -9V0H-2V-9L-24 -6L-16 -23L-22 -22L-12 -44L-17 -40L-9 -59L-13 -56L-6 -72L-9 -70L-2 -86L-4 -84Z';
    a+='<path transform="translate('+x+' '+y+') scale('+h*.009+' '+h*.01+')" d="'+d+'" fill="'+col+'"/>';
  }
  function forest(points,col,maxH,density,ground=217){
    path('M'+points.map(p=>p.join(' ')).join('L')+'V'+ground+'H'+points[0][0]+'Z',col);
    for(let k=0;k<points.length-1;k++){
      let [x,y]=points[k],[X,Y]=points[k+1];
      for(let t=x;t<X;t+=density*(.55+rand()))fir(t,y+(Y-y)*(t-x)/(X-x)+1,2+rand()*maxH,col);
    }
  }
  forest([[315,79],[427,119],[464,129],[510,141],[521,146],[561,150],[580,157]],p1,9,1.6,158);
  forest([[624,157],[661,147],[690,142],[735,121],[779,118],[820,78]],p1,12,2,159);
  rect(299,157,530,61,'url(#water)');
  for(let i=0;i<220;i++){
    let y=rand()*64,x=431+rand()*412;
    rect(x,157+y,rand()*26+1,.15+rand()*.8,rand()<.5?p1:cream,.06+rand()*.42);
  }
  for(let i=0;i<82;i++){
    let y=rand()*51;
    rect(609+(rand()-.5)*(19+y*.98)-9,157+y,3+rand()*18,.3+rand(),cream,.15+rand()*.68);
  }
  forest([[323,94],[403,124],[431,128],[481,152],[518,156],[526,160],[558,164]],p2,16,2.2,165);
  forest([[653,162],[690,154],[728,144],[775,105],[830,85]],p2,15,2,164);
  path('M345 140L525 165L544 165L469 167L490 170L453 171L425 182L314 183Z M655 164L812 163V182L746 171L685 169L719 167Z',p2,.6);
  forest([[265,98],[390,150],[418,165],[475,180],[505,192],[528,207],[551,216]],p3,24,3);
  for(let x=365;x<471;x+=7)fir(x,158+(x-365)*.39,11+rand()*61,p3);
  // A little lookout with a warm light above the far shore.
  const dark=c('153c46','092738');
  path('M670 173L687 167L693 164L714 162L743 150L781 156L836 131V226H800L766 200L753 186L720 183L691 179L658 178Z',p3);
  for(let x=698;x<783;x+=3)fir(x,166-(x-698)*.19,3+rand()*11,p3);
  a+='<g transform="translate(710 100)">';
  for(let d of ['M-12 9L-15 63H-12L-9 9M10 9L14 60H17L13 9','M-11 12L14 36H-10L14 60H11L-14 34H10L-12 14Z','M11 11L-14 35H11L-13 61H-10L15 34H-10L13 12Z'])path(d,dark);
  rect(-19,10,38,3,dark);rect(-14,-3,28,14,dark);
  rect(-12,-2,24,7,c("ffe9a8","ffbf70"));rect(2,-2,10,7,c("efa960","ffd88a"));
  for(let x of [-8,-3,2,7])rect(x,-3,1.4,9,dark);
  path('M-19 -3L-2 -12L17 -6L20 -3Z',dark);rect(-2,-22,1,12,dark);rect(-19,5,38,1,dark);
  for(let x=-19;x<=19;x+=6)rect(x,5,1,6,dark);
  if(night)circle(-6,1,14,"url(#light)",.33);
  a+='</g>';
  for(let x=750;x<828;x+=4)fir(x,167,32+rand()*65,p3);
  fir(784,164,146,p3);fir(804,174,124,p3);fir(758,165,101,p3);
  path('M584 219L690 197L724 193L732 187L812 164V241H540Z',p3);
  for(let [x,y,h] of [[669,214,24],[679,214,42],[703,208,35],[738,208,92],[723,220,52],[786,213,80],[472,193,45],[490,206,26]])fir(x,y,h,p3);
  if(!night)for(let [x,y,s] of [[520,36,1],[546,46,.76],[533,54,.53],[567,27,.47],[554,38,.37]]){
    a+='<g transform="translate('+x+' '+y+') scale('+s+')">';path('M-11 -4Q-4 -4 0 0Q4 -6 12 -7Q4 -4 0 3Q-4 -2 -11 -4Z',p2);a+='</g>';
  }
  rect(0,0,812,216,"url(#haze)");a+='</g></svg>';
  raster(night?"noite":"dia",a,1624,"BGR");
}
scene(false);scene(true);
// 24-unit master paths. Alpha masks preserve the same shape in each theme.
let symbols={
wind:"M2 8H15C21 8 21 1 16 2Q14 2 13 4M2 13H19C23 13 24 8 21.7 7M5 18H14C18 18 17 23 14 22Q12 22 11 21",
home:"M12 2V11M6.2 5Q3 7.5 3 12.5A9 9 0 1 0 21 12.5Q21 7.5 17.8 5",
grid:"M4 3H9Q10 3 10 4V9Q10 10 9 10H4Q3 10 3 9V4Q3 3 4 3ZM15 3H20Q21 3 21 4V9Q21 10 20 10H15Q14 10 14 9V4Q14 3 15 3ZM4 14H9Q10 14 10 15V20Q10 21 9 21H4Q3 21 3 20V15Q3 14 4 14ZM15 14H20Q21 14 21 15V20Q21 21 20 21H15Q14 21 14 20V15Q14 14 15 14Z",
server:"M4 3H20Q22 3 22 5V9Q22 11 20 11H4Q2 11 2 9V5Q2 3 4 3ZM4 14H20Q22 14 22 16V20Q22 22 20 22H4Q2 22 2 20V16Q2 14 4 14ZM6 7H7M6 18H7",
rules:"M3 5L5 7L8 3M12 5H21M3 12L5 14L8 10M12 12H21M3 19L5 21L8 17M12 19H21",
pulse:"M2 12H6L10 3L14 21L18 12H22",
chart:"M3 3V21H22M8 16V11M14 16V5M20 16V9",
shield:"M12 2Q16 5 21 5V10Q21 18 12 22Q3 18 3 10V5Q8 5 12 2ZM8 12L11 15L16 9.5",
settings:"M10 2H14L15 4.7L17 5.8L20 5.5L22 9L20 11V13L22 15L20 18.5L17 18.2L15 19.3L14 22H10L9 19.3L7 18.2L4 18.5L2 15L4 13V11L2 9L4 5.5L7 5.8L9 4.7ZM15.5 12A3.5 3.5 0 1 0 8.5 12A3.5 3.5 0 0 0 15.5 12",
restore:"M3 3V9H9M3.6 8.5A9 9 0 1 1 3.5 15M12 7V12L15 14",
moon:"M20.8 14.4A9.3 9.3 0 0 1 9.6 3.2A9.2 9.2 0 1 0 20.8 14.4Z",
sun:"M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12ZM12 1V3M12 21V23M1 12H3M21 12H23M4 4L6 6M18 18L20 20M4 20L6 18M18 6L20 4",
full:"M3 9V3H9M15 3H21V9M3 15V21H9M15 21H21V15",
shrink:"M9 3V9H3M15 3V9H21M9 21V15H3M15 21V15H21",
arrow:"M9 5L16 12L9 19",down:"M5 9L12 16L19 9",check:"M5 12L10 17L19 7",
tune:"M2 5H13M17 5H22M2 12H7M11 12H22M2 19H13M17 19H22M13 2V8M10 9V15M16 16V22",
refresh:"M21 3V9H15M3 21V15H9M4 9A9 9 0 0 1 20.6 8M20 15A9 9 0 0 1 3.4 16",
info:"M22 12A10 10 0 1 0 2 12A10 10 0 1 0 22 12ZM12 11V16M12 7.2V7.7",
alert:"M10 4Q12 1 14 4L22 18Q23 21 20 21H4Q1 21 2 18ZM12 9V13M12 16.4V17",
bolt:"M14 2L4 14H11L10 22L20 10H13Z",
cloud:"M6 19Q2 19 2 15Q2 11 6 11A7 7 0 0 1 19.5 10Q23 11 22 16Q21 19 18 19Z",
globe:"M22 12A10 10 0 1 0 2 12A10 10 0 1 0 22 12ZM2 12H22M12 2C6 6 6 18 12 22C18 18 18 6 12 2Z",
layers:"M12 2L22 7L12 12L2 7ZM2 12L12 17L22 12M2 17L12 22L22 17",
monitor:"M4 3H20Q22 3 22 5V15Q22 17 20 17H4Q2 17 2 15V5Q2 3 4 3ZM12 17V21M8 21H16",
bell:"M5 13V10Q5 3 12 3Q19 3 19 10V13L21 17H3ZM9 20Q12 24 15 20",
switch:"M3 7H21L16 2M21 17H3L8 22",
file:"M5 2H14L20 8V22H5ZM14 2V8H20M9 13H16M9 17H16",
lock:"M5 10H19Q21 10 21 12V19Q21 21 19 21H5Q3 21 3 19V12Q3 10 5 10ZM7 10V7A5 5 0 0 1 17 7V10M12 14V17",
cancel:"M5 5L19 19M5 19L19 5",
};
let glyphs='<svg xmlns="http://www.w3.org/2000/svg" width="24" height="'+24*Object.keys(symbols).length+'"><rect width="100%" height="100%" fill="black"/>';
Object.values(symbols).forEach((v,i)=>glyphs+='<path transform="translate(0,'+24*i+')" d="'+v+'" fill="none" stroke="white" stroke-width="'+(i===0?2.6:1.9)+'" stroke-linejoin="round" stroke-linecap="round"/>');
raster("glyphs",glyphs+'</svg>',64,'GRAY');
fs.writeFileSync('src/glyphs.h','// Generated by tools/art.cjs\nenum { '+Object.keys(symbols).map(k=>'IC_'+k.toUpperCase()).join(', ')+', IC_COUNT };\n');
