// Local coordinates belong to the child window. Main-canvas helpers also
// account for the centered viewport in full screen.
#include "glyphs.h"
typedef struct {U size;int w,h;u16 planes,bits;U rest[6];} DibHeader;
_Static_assert(sizeof(DibHeader)==40,"BITMAPINFOHEADER");
static int hot[LASTID],isCombo[LASTID];
// Só a thread da interface usa estes buffers. Os dois temas compartilham
// a mesma área. O proxy em segundo plano não precisa descompactar as imagens.
typedef struct {byte *data;int id;} CanvasBuffer;
static CanvasBuffer scenery,glyphBuffer;
static void release_pixels(void){
    if(scenery.data)HeapFree(GetProcessHeap(),0,scenery.data);
    if(glyphBuffer.data)HeapFree(GetProcessHeap(),0,glyphBuffer.data);
    scenery=(CanvasBuffer){0};glyphBuffer=(CanvasBuffer){0};
}
static const byte *pixels(int id,U size){
    if(id<201 || id>203 || size!=(id==203?IC_COUNT*4096:1624*432*3))return 0;
    CanvasBuffer *buf=id==203?&glyphBuffer:&scenery;
    if(buf->id==id)return buf->data;
    H res=FindResourceW(instance,WINID(id),WINID(10));
    if(!res)return 0;
    U n=SizeofResource(instance,res);
    if(!n || n>=size)return 0;
    H h=LoadResource(instance,res);
    if(!h)return 0;
    const byte *data=LockResource(h);
    if(!data)return 0;
    if(!buf->data)buf->data=HeapAlloc(GetProcessHeap(),8,size);
    if(!buf->data)return 0;
    buf->id=0;
    if(!brisa_unpack(data,n,buf->data,size))return 0;
    buf->id=id;
    return buf->data;
}
static void bitmap(H dc,Rect box,const void *bits,int width,int height,int depth){
    DibHeader h={.size=40,.w=width,.h=-height,.planes=1,.bits=depth};
    int old=SetStretchBltMode(dc,4);SetBrushOrgEx(dc,0,0,0);
    StretchDIBits(dc,box.l,box.t,box.r-box.l,box.b-box.t,0,0,width,height,bits,&h,0,0xcc0020);
    SetStretchBltMode(dc,old);
}
static void landscape(H dc){
    const byte *src=pixels(201+options.dark,1624*432*3);
    Rect box=rect(236,84,812,216);
    if(src)bitmap(dc,box,src,1624,432,24);
    else shape(dc,box,40,HERO,HERO);
}
static U blend(U a,U b,int alpha){
    U out=0;
    for(int i=0;i<24;i+=8)
        out|=((((a>>i)&255)*(255-alpha)+((b>>i)&255)*alpha+127)/255)<<i;
    return out;
}
static void draw_glyph(H dc,int icon,int x,int y,int side,U fore,U back){
    const byte *all=pixels(203,IC_COUNT*4096);
    if(!all || icon<0 || icon>=IC_COUNT)return;
    const byte *mask=all+icon*4096;
    U frame[4096],lut[256];
    for(int i=0;i<256;i++){U c=blend(back,fore,i);lut[i]=RGBX(c);}
    for(int i=0;i<4096;i++)frame[i]=lut[mask[i]];
    bitmap(dc,(Rect){x,y,x+side,y+side},frame,64,64,32);
}
static void symbol(H dc,int which,int x,int y,int size,U color,U back){
    draw_glyph(dc,which,ox+px(x),oy+px(y),px(size),color,back);
}
static void badge(H dc,int x,int y,int icon,U color,U back){
    shape(dc,rect(x,y,38,38),22,back,back);
    symbol(dc,icon,x+9,y+9,20,color,back);
}
static void field(H dc,int x,int y,int w){
    shape(dc,rect(x,y,w,39),16,PAPER,FIELD);
}
static void size_combo(int id){
    SendMessageW(ctrl[id],0x153,0,px(27));
    SendMessageW(ctrl[id],0x153,(Q)-1,px(31));
    if(id==ADAPTER || id==LAN)SendMessageW(ctrl[id],0x160,px(450),0);
}
static void combo_face(H win,int id,H dc,Rect r){
    W text[300];GetWindowTextW(win,text,COUNT(text));
    int dis=!IsWindowEnabled(win),focus=GetFocus()==win;
    U back=dis?BG:PAPER;
    fillbox(dc,r,PAPER);
    shape(dc,r,16,back,focus||hot[id]?GREEN:FIELD);
    draw_glyph(dc,IC_DOWN,r.r-px(27),(r.b-px(15))/2,px(15),SUB,back);
    r.l+=px(12);r.r-=px(32);
    label(dc,r,7,dis || !text[0]?SUB:INK,*text?text:
        id==LAN?L"Selecione o Wi-Fi ou Ethernet":id==ADAPTER?L"Selecione o adaptador":L"Selecione",0);
}
// Keep the native list, accessibility, keyboard navigation and notifications.
// Only the collapsed combo box is painted here.
static I component(H win,U msg,Q wp,I lp,Q id,Q data){
    (void)data;
    if(msg==0x82){RemoveWindowSubclass(win,component,id);return DefSubclassProc(win,msg,wp,lp);}
    if(msg==0x200 && !hot[id]){
        Tracking t={sizeof t,2,win,0};
        if(TrackMouseEvent(&t)){hot[id]=1;InvalidateRect(win,0,0);}
    }else if(msg==0x2a3 || msg==0x18 || msg==0xa){
        if(hot[id]){hot[id]=0;InvalidateRect(win,0,0);}
    }else if(msg==0x20 && IsWindowEnabled(win) && !isCombo[id]){
        SetCursor(LoadCursorW(0,WINID(32649)));return 1;
    }
    if(isCombo[id]){
        if(msg==0x14)return 1;
        if(msg==0xf || msg==0x318){
            Paint ps;Rect r;GetClientRect(win,&r);
            H dc=msg==0xf?BeginPaint(win,&ps):(H)wp;
            if(dc)combo_face(win,(int)id,dc,r);
            if(msg==0xf)EndPaint(win,&ps);
            return 0;
        }
        if(msg==7 || msg==8 || msg==CB_SET || msg==CB_RESET || msg==0x14f){
            I ret=DefSubclassProc(win,msg,wp,lp);InvalidateRect(win,0,0);return ret;
        }
    }
    return DefSubclassProc(win,msg,wp,lp);
}
