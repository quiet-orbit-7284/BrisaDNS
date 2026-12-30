// Optional, offline design review on Linux. Calls the same layout, paint and
// button functions as the Windows UI. Cairo approximates GDI and native text.
#include <stdio.h>
#include <stdarg.h>
#include <assert.h>
#include "../src/brisa.c"
extern H cairo_image_surface_create(int,int,int),cairo_create(H),cairo_image_surface_create_for_data(byte*,int,int,int,int),cairo_get_source(H);
extern void cairo_set_source_rgb(H,double,double,double),cairo_rectangle(H,double,double,double,double),cairo_fill(H),cairo_move_to(H,double,double),cairo_show_text(H,const char*),cairo_text_extents(H,const char*,double*),cairo_select_font_face(H,const char*,int,int),cairo_set_font_size(H,double),cairo_arc(H,double,double,double,double,double),cairo_stroke(H),cairo_fill_preserve(H),cairo_set_line_width(H,double),cairo_close_path(H),cairo_save(H),cairo_restore(H),cairo_clip(H),cairo_translate(H,double,double),cairo_scale(H,double,double),cairo_set_source_surface(H,H,double,double),cairo_pattern_set_filter(H,int),cairo_paint(H),cairo_destroy(H),cairo_surface_destroy(H);
extern int cairo_surface_write_to_png(H,const char*);
extern void cairo_new_path(H);
static H cv,canvas,brush,pen,fontobj;
static U ink;
static int fontSize[16],bold[16],created,overflows;
typedef struct {W name[1200],items[32][240];int n,picked,visible,enabled,button,edit;} Widget;
static Widget ui[LASTID];
static void color(U c){cairo_set_source_rgb(cv,(c&255)/255.,(c>>8&255)/255.,(c>>16&255)/255.);}
static char *utf(Str s){
    static char out[4800];char *p=out;
    while(*s && p<out+4700){U c=*s++;
        if(c<128)*p++=c;
        else if(c<2048){*p++=192|(c>>6);*p++=128|(c&63);}
        else{*p++=224|(c>>12);*p++=128|((c>>6)&63);*p++=128|(c&63);}
    }
    *p=0;return out;
}
int wsprintfW(W *d,Str s,...){
    va_list args;va_start(args,s);int n=0;
    while(*s){
        if(*s!='%'){d[n++]=*s++;continue;}
        s++;if(*s=='s'){Str q=va_arg(args,Str);while(*q)d[n++]=*q++;}
        else if(*s=='d' || *s=='u'){
            char tmp[32];sprintf(tmp,"%d",va_arg(args,int));for(char *p=tmp;*p;)d[n++]=*p++;
        }else assert(0);
        s++;
    }
    va_end(args);d[n]=0;return n;
}
int GetClientRect(H h,Rect *r){*r=rect(0,0,WIDTH,HEIGHT);return 1;}
H CreateSolidBrush(U c){return (H)((Q)c+0x1000000);}
H CreatePen(int a,int b,U c){return (H)((Q)c+0x2000000);}
H CreateFontW(int sz,int x,int a,int b,int weight,U d,U e,U f,U g,U h,U i,U j,U k,Str name){
    fontSize[created]=-sz;bold[created]=weight>500;
    return (H)(Q)(1+created++);
}
H SelectObject(H dc,H handle){
    H *slot=(Q)handle>=0x2000000?&pen:(Q)handle>=0x1000000?&brush:&fontobj;
    H old=*slot;*slot=handle;return old;
}
int DeleteObject(H h){return 1;}
int FillRect(H dc,const Rect *r,H b){
    color((Q)b);cairo_rectangle(cv,r->l,r->t,r->r-r->l,r->b-r->t);cairo_fill(cv);return 1;
}
int RoundRect(H h,int l,int t,int r,int b,int rad,int ry){
    cairo_new_path(cv);
    double k=MIN(MIN(r-l,b-t),rad)*.5-.5,pi=3.14159265;
    cairo_arc(cv,r-.5-k,t+.5+k,k,-pi*.5,0);cairo_arc(cv,r-.5-k,b-.5-k,k,0,pi*.5);
    cairo_arc(cv,l+.5+k,b-.5-k,k,pi*.5,pi);cairo_arc(cv,l+.5+k,t+.5+k,k,pi,pi*1.5);
    cairo_close_path(cv);color((Q)brush);cairo_fill_preserve(cv);color((Q)pen);cairo_set_line_width(cv,1);cairo_stroke(cv);return 1;
}
int Ellipse(H dc,int l,int t,int r,int b){return RoundRect(dc,l,t,r,b,b-t,b-t);}
U SetTextColor(H dc,U c){ink=c;return c;}
int SetBkMode(H dc,int k){return 1;}
int DrawTextW(H dc,Str s,int n,Rect *r,U flags){
    int f=(Q)fontobj-1,size=fontSize[f];char *p=utf(s);double ext[6];
    cairo_select_font_face(cv,f==6?"DejaVu Sans Mono":"Lato",0,bold[f]);
    cairo_set_font_size(cv,size);cairo_text_extents(cv,p,ext);
    if(flags&0x400)return (int)(size*1.25);
    int w=r->r-r->l,h=r->b-r->t;
    if(ext[4]>w+1){fprintf(stderr,"P%d width %d / %d %s\n",page,(int)ext[4],w,p);overflows++;}
    double x=(flags&1)?r->l+(w-ext[4])/2:(flags&2)?r->r-ext[4]:r->l;
    double y=r->t+((flags&4)?h*.5+size*.35:size);
    cairo_save(cv);cairo_rectangle(cv,r->l,r->t,w,h);cairo_clip(cv);
    color(ink);cairo_move_to(cv,x,(int)(y+.5));cairo_show_text(cv,p);cairo_restore(cv);
    return h;
}
static byte resources[3][2104704];
static U sizes[3];
H FindResourceW(H m,Str id,Str type){
    int i=(Q)id-201;
    const char *files[]={"build/dia.brc","build/noite.brc","build/glyphs.brc"};
    assert(i>=0 && i<3);
    if(!sizes[i]){
        FILE *f=fopen(files[i],"rb");assert(f);
        sizes[i]=fread(resources[i],1,sizeof resources[i],f);
        assert(sizes[i] && feof(f));fclose(f);
    }
    return (H)id;
}
U SizeofResource(H h,H r){return sizes[(Q)r-201];}
H LoadResource(H m,H res){return resources[(Q)res-201];}
H LockResource(H h){return h;}
int SetStretchBltMode(H dc,int m){return 1;}
int SetBrushOrgEx(H dc,int x,int y,Point *old){return 1;}
int StretchDIBits(H dc,int x,int y,int w,int h,int i,int j,int width,int height,const void *data,const void *header,U flags,U op){
    static U pix[1624*432];
    const byte *src=data;int depth=((const DibHeader*)header)->bits/8;
    for(int k=0;k<width*height;k++,src+=depth)pix[k]=src[0]+(src[1]<<8)+(src[2]<<16);
    H image=cairo_image_surface_create_for_data((byte*)pix,1,width,height,width*4);
    cairo_save(cv);cairo_translate(cv,x,y);cairo_scale(cv,(double)w/width,(double)h/height);
    cairo_rectangle(cv,0,0,width,height);cairo_clip(cv);cairo_set_source_surface(cv,image,0,0);cairo_pattern_set_filter(cairo_get_source(cv),2);
    cairo_paint(cv);cairo_restore(cv);cairo_surface_destroy(image);return 1;
}
H CreateWindowExW(U ex,Str cls,Str s,U style,int x,int y,int w,int h,H main,H id,H m,void *d){
    Widget *v=ui+(Q)id;v->button=weq(cls,L"BUTTON");v->edit=weq(cls,L"EDIT");
    wcopy(v->name,1200,s);v->picked=-1;return id;
}
int SetWindowSubclass(H h,SubProc p,Q id,Q data){return 1;}
int SetWindowTextW(H h,Str text){if(h)wcopy(ui[(Q)h].name,1200,text);return 1;}
int GetWindowTextW(H h,W *out,int cap){
    Widget *v=ui+(Q)h;
    wcopy(out,cap,v->picked>=0 && isCombo[(Q)h]?v->items[v->picked]:v->name);
    int n=0;while(out[n])n++;return n;
}
I SendMessageW(H h,U m,Q w,I l){
    Widget *v=ui+(Q)h;
    if(m==CB_SET || m==0x186)v->picked=(int)w;
    if(m==CB_RESET || m==0x184){v->picked=-1;v->n=0;}
    if(m==CB_ADD || m==0x180){assert(v->n<32);wcopy(v->items[v->n++],240,(Str)l);}
    if(m==CB_CUR || m==0x188)return v->picked;
    return 0;
}
int IsWindowEnabled(H h){return ui[(Q)h].enabled;}
int EnableWindow(H h,int on){return ui[(Q)h].enabled=on;}
int ShowWindow(H h,int on){return ui[(Q)h].visible=on;}
int IsWindowVisible(H h){return ui[(Q)h].visible;}
H GetFocus(void){return 0;}
U GetFileAttributesW(Str p){return 0x80;}
int RegGetValueW(H h,Str sub,Str key,U mask,U *type,H out,U *sz){return 2;}
// stdlib.h também declara o select do Linux, incompatível com a ABI do Winsock.
H HeapAlloc(H h,U a,Q b){return __builtin_calloc(1,b);}
int HeapFree(H h,U a,H p){__builtin_free(p);return 1;}
H GetProcessHeap(void){return 0;}
// A prévia usa os adaptadores de demonstração. Nunca enumera placas reais.
U GetAdaptersAddresses(U family,U flags,void *reserved,Adapter *data,U *size){return 232;}
U ConvertInterfaceLuidToGuid(const Q *luid,Guid *guid){return 1168;}
void AcquireSRWLockExclusive(void *x){}
void ReleaseSRWLockExclusive(void *x){}
int MoveWindow(H h,int x,int y,int w,int b,int f){return 1;}
int InvalidateRect(H h,const Rect *r,int f){return 1;}
int noop(void){return 0;}
void badexit(void){__builtin_trap();}
static void render(int p,int dark,const char *file){
    options.dark=dark;page=p;update_controls();
    canvas=cairo_image_surface_create(0,px(WIDTH),px(HEIGHT));cv=cairo_create(canvas);H dc=cv;paint_body(cv);
    for(int i=1;i<LASTID;i++)if(ctrl[i] && ui[i].visible){
        Rect g=geometry[i];
        int height=isCombo[i]?38:g.b;
        assert(g.l>=0 && g.l+g.r<=WIDTH && g.t>=0 && g.t+height<=HEIGHT);
        for(int j=1;j<i;j++)if(ctrl[j] && ui[j].visible){
            Rect b=geometry[j];
            int bh=isCombo[j]?38:b.b;
            assert(g.l>=b.l+b.r || b.l>=g.l+g.r || g.t>=b.t+bh || b.t>=g.t+height);
        }
        cairo_save(cv);cairo_translate(cv,px(g.l),px(g.t));
        Rect r={0,0,px(g.r),px(height)};
        Widget *v=ui+i;
        if(v->button){
            Draw d={.dc=cv,.win=ctrl[i],.r=r,.id=i,.state=v->enabled?0:4};draw_button(&d);
        }else if(isCombo[i])combo_face(ctrl[i],i,cv,r);
        else if(v->edit)label(cv,r,face[i],INK,v->name,0);
        else if(i==SAVEDLIST){
            for(int j=0;j<v->n;j++){
                Rect t=rect(0,j*32,g.r,32);
                if(j==v->picked)fillbox(cv,t,SOFT);t.l+=px(4);label(cv,t,2,j==v->picked?GREEN:INK,v->items[j],0);
            }
        }else if(i==HIST)TXT(0,0,746,31,7,SUB,L"Hora                 Domínio                                             Resposta                 Empresa                    Ref.         IP país");
        cairo_restore(cv);
    }
    assert(!cairo_surface_write_to_png(canvas,file));cairo_destroy(cv);cairo_surface_destroy(canvas);
}
int main(void){
    mainwin=(H)999;brush=(H)0x1000000;pen=(H)0x2000000;fontobj=(H)1;
    for(int i=0;i<COUNT(font);i++)font[i]=make_font(i);
    controls();
    options.mode=0;sel(MODE,0);edgeFound=edgeEnabled=1;
    sel(ADAPTER,-1);SendMessageW(ctrl[ADAPTER],CB_RESET,0,0);
    add(ADAPTER,L"Ethernet   ·   IPv4 + IPv6");sel(ADAPTER,0);
    Service s={.name=L"NextDNS",.preset=9,.url=L"https://dns.nextdns.io/abc123",.ips=L"45.90.28.0 45.90.30.0"};
    place_service(&book,-1,&s);list_services(0);
    sel(PROFILE,9);fill_address(URL,s.url);SetWindowTextW(ctrl[IPS],s.ips);
    say(L"Escolha o serviço e o adaptador de rede para conectar.",0);
    render(0,0,"build/desligado.png");
    engine.plan.primary.proto=DOH;state=ONLINE;readyOnce=1;latency=18;
    stats.count=2847;stats.blocked=316;stats.failed=2;stats.hits=934;
    say(L"Ethernet   ·   DoH   ·   teste inicial em 18 ms. Minimize para continuar na bandeja.",0);
    render(0,0,"build/claro.png");render(0,1,"build/escuro.png");
    state=NEEDS_RESTORE;loginEnabled=profileSaved=last.valid=1;readyOnce=0;
    say(L"O backup, a placa ou o DNS mudou. Confira a rede e use Restaurar DNS.",1);
    render(0,1,"build/recuperacao.png");
    state=IDLE;last.data.version=2;wcopy(last.adapter,130,L"Ethernet");wcopy(last.data.url,770,s.url);wcopy(last.data.ips,150,s.ips);
    stats=(Stats){0};
    say(L"Preferências salvas neste computador.",0);
    for(int p=0;p<8;p++){
        char contrast[80];sprintf(contrast,"build/alternativo%d.png",p);render(p,!(p%2),contrast);
        char out[80];sprintf(out,"build/tela%d.png",p);render(p,p%2,out);
    }
    options.mode=engine.plan.mode=GAME_SINGLE;state=ONLINE;sel(MODE,5);refresh();
    render(0,0,"build/placa.png");render(6,0,"build/semplaca.png");
    set_game_ipv4(1);render(6,1,"build/semplaca4.png");set_game_ipv4(0);
    options.mode=engine.plan.mode=VPN_SPLIT;state=ONLINE;sel(MODE,3);refresh();
    render(6,0,"build/dividido.png");
    set_game_ipv4(1);render(6,1,"build/ipv4.png");set_game_ipv4(0);state=IDLE;
    options.mode=GAME_PAIR;sel(MODE,4);refresh();
    add(ADAPTER,L"X-VPN");sel(ADAPTER,1);add(LAN,L"Ethernet");sel(LAN,0);
    render(0,1,"build/jogos.png");render(6,1,"build/protecao.png");
    for(int j=0;j<2;j++){
        scale=j?150:92;created=0;
        for(int i=0;i<COUNT(font);i++)font[i]=make_font(i);
        render(0,j,j?"build/large.png":"build/small.png");
    }
    release_pixels();
    assert(!scenery.data && !glyphBuffer.data);
    assert(pixels(201,1624*432*3) && pixels(203,IC_COUNT*4096));
    release_pixels();
    printf("Layout reviewed: 8 pages, two themes, %d overflow warnings.\n",overflows);
}
