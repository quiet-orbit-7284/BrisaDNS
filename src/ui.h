// Native, single-window Win32 front end. All measurements in logical pixels.
#define WIDTH 1080
#define HEIGHT 722
#define RGBX(x) ((((x)&255)<<16)|((x)&0xff00)|(((x)>>16)&255))
typedef struct {U version,mode,cache,dark;} Options;
static Options options={1,1,1,0};
#define TONE(day,night) (options.dark?RGBX(night):RGBX(day))
#define NAV TONE(0xffffff,0x111e27)
#define BG TONE(0xf4f7f8,0x0d171e)
#define INK TONE(0x102e38,0xf0f6f7)
#define SUB TONE(0x526974,0xa7bdc7)
#define LINE TONE(0xdce5e8,0x2a3d49)
#define PAPER TONE(0xffffff,0x162631)
#define GREEN TONE(0x006b5c,0x6ee4c9)
#define MINT RGBX(0x83f3cd)
#define RED TONE(0xb03744,0xff9998)
#define SOFT TONE(0xddf6ef,0x133e3a)
#define WHITE RGBX(0xffffff)
#define BRAND RGBX(0x007867)
#define HERO TONE(0x0b4148,0x112936)
#define HOVER TONE(0xeaf0f2,0x203843)
#define FIELD TONE(0xc8d6da,0x40535e)
#define MUTED TONE(0x647884,0x90a9b7)
#define DANGER TONE(0xffedea,0x402831)
#define BLUE TONE(0x3066c6,0x85b6ff)
#define BLUEBG TONE(0xe9f1ff,0x1a3552)
#define GOLD TONE(0xa9660c,0xffc368)
#define GOLDBG TONE(0xfff2d9,0x413427)
#define LAV TONE(0x7156c3,0xb8a0ff)
#define LAVBG TONE(0xf0ebff,0x352f4f)
#define TITLE L"Brisa DNS"
#define STYLE 0x02ca0000u
#define CB_ADD 0x143
#define CB_SET 0x14e
#define CB_CUR 0x147
#define CB_RESET 0x14b
#define PAGE_ALL 8
enum {
    HOME=1,SERVERS,RULES,LOG,RECOVER,CONNECT,ADAPTER,REFRESH,CHOOSE,
    PROFILE,URL,IPS,DOMAIN,TEST,SAVE,EDITOR,CHECKRULES,SAVERULES,
    RECORD,CLEAR,HIST,TYPE,EXITAPP,OPENAPP,RANK,SETTINGS,STARTUP,RESUME,CAPACITY,DETAIL,GEO,LATEST,RANKFILTER,EGRESS,
    SECURITY,MODE,CACHEBTN,EMPTYCACHE,DIAG,THEME,FULL,IMPORTFILE,EXPORTFILE,LAN,GAMECHECK,
    MYDNS,QUICK1,QUICK2,QUICK3,QUICK4,MOREQUICK,SAVEDLIST,SVNAME,SVTEMPLATE,SVURL,SVIPS,
    SVNEW,SVDELETE,SVSAVE,SVUSE,SVFROM,SVNEXT,ALERTS,BACKGROUND,
    DEVICE,PCNAME,CLEARPC,SVDEVICE,SVPCNAME,SVCLEARPC,EDGE_DNS,MARK_PAGE,RANK_RESET,FAST_LOGIN,FIX_LOGIN,TRY_LOGIN,AUTO_OPEN,GAME_PREP,MODE_LINK,BOOK_LINK,GAME_IPV4,LASTID
};
enum {IDLE,PROBING,CHECKING,APPLYING,ONLINE,REVERTING,STOPPING,RECOVERING,NEEDS_RESTORE};
typedef struct {U version,idx;W url[770],ips[150],rules[MAXTEXT+1];} Pref;
static Pref prefs;
static H mainwin,instance,ctrl[LASTID],font[11],white;
static int vis[LASTID],page,state,scale=100,leaving,trayon,traymsg;
static int lanChosen=-1,lanMap[64],lanCount;
static int localOnly,chosen,latency=-1,errorText,readyOnce;
static W note[600],testText[512],selectedHost[260];
static H guard,stopSignal,readySignal,probeThread;
static Tray tray;
static struct {Plan plan;char name[256];Result result;int type,ok;} probe;
static int full,ox,oy,normalScale,face[LASTID];
static Rect windowed,geometry[LASTID];
static H diagThread;
static int pathOnly,pathRequired,firstPath;
static int is_paused(void){return __atomic_load_n(&trafficPaused,__ATOMIC_ACQUIRE);}
static int modeMissing;
static void load_options(void){
    Options o;U n=sizeof o;
    int rc=RegGetValueW(HKCU,APPKEY,L"Protecao3",8,0,&o,&n);
    modeMissing=rc==2 || rc==3;
    if(!rc && n==sizeof o && o.version==1 && o.mode<=GAME_SINGLE && o.cache<=1 && o.dark<=1)
        options=o;
}
static int px(int n){return (n*scale+50)/100;}
static Rect rect(int x,int y,int w,int h){
    Rect r={ox+px(x),oy+px(y),ox+px(x+w),oy+px(y+h)};return r;
}
static void fillbox(H dc,Rect r,U c){
    H b=CreateSolidBrush(c);FillRect(dc,&r,b);DeleteObject(b);
}
static void shape(H dc,Rect r,int rad,U color,U outline){
    H b=CreateSolidBrush(color),pen=CreatePen(0,1,outline);
    H b0=SelectObject(dc,b),p0=SelectObject(dc,pen);
    if(rad<0)Ellipse(dc,r.l,r.t,r.r,r.b);
    else RoundRect(dc,r.l,r.t,r.r,r.b,px(rad),px(rad));
    SelectObject(dc,b0);SelectObject(dc,p0);DeleteObject(b);DeleteObject(pen);
}
static void card(H dc,int x,int y,int w,int h){shape(dc,rect(x,y,w,h),26,PAPER,LINE);}
static void label(H dc,Rect r,int f,U color,Str s,int align){
    H prev=SelectObject(dc,font[f]);SetBkMode(dc,1);SetTextColor(dc,color);
    DrawTextW(dc,s,-1,&r,0x20|4|0x800|0x8000|align);SelectObject(dc,prev);
}
#define TXT(x,y,w,h,f,c,s) label(dc,rect(x,y,w,h),f,c,s,0)
static H make_font(int i){
    const int size[]={12,15,16,19,24,30,15,14,36,17,13};
    return CreateFontW(-px(size[i]),0,0,0,i==2||i==6||i==7?400:i==4||i==5||i==8?700:600,
        0,0,0,1,0,0,5,0,i==6?L"Consolas":L"Segoe UI");
}
#include "skin.h"
static void invalidate(void){if(mainwin)InvalidateRect(mainwin,0,0);}
static int current(int id){return (int)SendMessageW(ctrl[id],CB_CUR,0,0);}
static void sel(int id,int j){SendMessageW(ctrl[id],CB_SET,j,0);}
static void add(int id,Str s){SendMessageW(ctrl[id],CB_ADD,0,(I)s);}
static void say(Str s,int red){wcopy(note,COUNT(note),s);errorText=red;invalidate();}
static Str protocol(int p){return p==DOH?L"DoH":p==DOT?L"DoT":p==PLAIN?L"UDP":L"Local";}
static Str rcode(int n){
    switch(n){
    case 0:return L"OK";case 2:return L"SERVFAIL";case 3:return L"NXDOMAIN";
    case 5:return L"Recusado";case -1:return L"Sem resposta";case -2:return L"Suspenso";default:return L"Erro DNS";
    }
}
#include "nextdns.h"
#include "device.h"
static int getpref(void){
    prefs.version=1;prefs.idx=current(PROFILE);
    GetWindowTextW(ctrl[IPS],prefs.ips,COUNT(prefs.ips));
    GetWindowTextW(ctrl[EDITOR],prefs.rules,COUNT(prefs.rules));
    return read_address(URL,prefs.url);
}
static int savepref(void){
    if(!getpref())return 0;
    Blob plain={sizeof prefs,(byte*)&prefs},enc={0};
    if(!CryptProtectData(&plain,L"Brisa DNS",0,0,0,1,&enc))return 0;
    int ok=putval(HKCU,L"Preferencias1",enc.ptr,enc.n,0);LocalFree(enc.ptr);return ok;
}
static int loadpref(void){
    byte temp[100000];U size=sizeof temp;
    if(RegGetValueW(HKCU,APPKEY,L"Preferencias1",8,0,temp,&size))return 0;
    Blob enc={size,temp},plain={0};
    if(!CryptUnprotectData(&enc,0,0,0,0,1,&plain))return 0;
    int ok=plain.n==sizeof prefs;
    if(ok)bytes(&prefs,plain.ptr,sizeof prefs);
    LocalFree(plain.ptr);
    prefs.url[COUNT(prefs.url)-1]=prefs.ips[COUNT(prefs.ips)-1]=prefs.rules[COUNT(prefs.rules)-1]=0;
    return ok && prefs.version==1 && prefs.idx<(U)COUNT(presets);
}
static void reset_test(void){
    latency=-1;*testText=0;invalidate();
}
static void update_controls(void);
static void setpreset(void){
    int idx=current(PROFILE);if(idx<0 || idx>=COUNT(presets))return;
    const Preset *p=presets+idx;
    W s[250];wide(s,COUNT(s),p->url);fill_address(URL,s);
    wide(s,COUNT(s),p->ips);SetWindowTextW(ctrl[IPS],s);
    reset_test();update_controls();
    if(idx==NEXTDNS_PRESET){
        fill_address(URL,L"");say(nextdns_help(),0);SetFocus(ctrl[URL]);
    }else if(idx==10)say(L"Substitua SEU-ID pelo ID do seu perfil no endereço HTTPS.",0);
    else if(idx==CD_OPEN_PRESET)say(L"Control D p0 não filtra. Para bloqueios, escolha p2 ou o modelo com ID do perfil.",0);
    else if(idx==CD_ADS_PRESET)say(L"Control D p2 filtra anúncios e rastreadores. As regras da sua conta exigem o modelo com ID.",0);
    else if(idx==11)say(L"DNS comum envia os nomes consultados sem criptografia.",1);
    else say(L"Confira os campos e teste o servidor antes de conectar.",0);
}
#include "login.h"
#include "geo.h"
#include "services.h"
#include "tray.h"
static void switch_labels(void);
static int selected_lan(void){
    int item=current(LAN);return item>=0 && item<lanCount?lanMap[item]:-1;
}
static int select_saved_lan(Str guid){
    for(int j=0;j<lanCount;j++)if(same_path(cards[lanMap[j]].guid,guid)){sel(LAN,j);return 1;}
    sel(LAN,-1);return 0;
}
static void refresh(void){
    SendMessageW(ctrl[LAN],CB_RESET,0,0);lanCount=0;
    Rect *g=geometry+ADAPTER;g->r=two_links(options.mode)?252:514;
    MoveWindow(ctrl[ADAPTER],ox+px(g->l),oy+px(g->t),px(g->r),px(g->b),1);
    SendMessageW(ctrl[ADAPTER],CB_RESET,0,0);
    readcards();
    for(int i=0;i<cardcount;i++){
        W b[220];wsprintfW(b,L"%s%s   ·   %s",cards[i].label,cards[i].tunnel?L"   [virtual]":L"",cards[i].mask==3?L"IPv4 + IPv6":cards[i].mask==1?L"IPv4":L"IPv6");
        add(ADAPTER,b);
        if(cards[i].lan){
            lanMap[lanCount++]=i;add(LAN,cards[i].label);
        }
    }
    add(ADAPTER,L"Somente proxy local   ·   127.0.0.1:5354");
    int idx=0;
    sel(LAN,lanCount==1?0:-1);
    if(options.mode==GAME_SINGLE){
        idx=lanCount==1?lanMap[0]:-1;
    }else if(options.mode>=VPN_FULL){
        idx=-1;
        for(int i=0;i<cardcount;i++)if(cards[i].tunnel && (cards[i].mask&1)){
            if(contains_ci(cards[i].label,"x-vpn") || contains_ci(cards[i].label,"xvpn")){idx=i;break;}
        }
    }
    sel(ADAPTER,idx);
}
static int can_resume(void){
    return state==NEEDS_RESTORE && !readyOnce && loginEnabled && profileSaved && last.valid &&
        !last.local && !loginPending && !loginLaunching && !guard && !geoThread && !diagThread;
}
static void update_controls(void){
    sync_active();quick_labels();
    int editable=state==IDLE || (state==NEEDS_RESTORE && !readyOnce);
    for(int i=1;i<LASTID;i++)if(ctrl[i]){
        int ok=1;
        if(i>=DEVICE && i<=CLEARPC)ok=editable && !changeDNS.active;
        else if(i>=SVDEVICE && i<=SVCLEARPC)ok=!bookLocked && !changeDNS.active;
        else if(i>=QUICK1 && i<=QUICK4)ok=can_change() && i-QUICK1+quickOffset!=activeService;
        else if(i==SVUSE)ok=editing>=0 && editing!=activeService && can_change();
        else if(i==SVDELETE)ok=!bookLocked && editing>=0;
        else if(i==SVSAVE || i==SVNEW || i==SVNEXT)ok=!bookLocked;
        else if(i==CONNECT)ok=!diagThread && !geoThread && (state==IDLE || state==ONLINE || can_resume());
        else if(i==GAME_PREP || i==GAME_IPV4)ok=(i==GAME_PREP || game_filter(engine.plan.mode)) && !leaving && state==ONLINE && !localOnly && !is_paused() &&
            !diagThread && !changeDNS.active && !geoThread && !pathRequired;
        else if(i==MARK_PAGE)ok=state==ONLINE && !changeDNS.active;
        else if(i==MODE || i==CACHEBTN || i==IMPORTFILE)ok=state==IDLE;
        else if(i==EDGE_DNS)ok=state==IDLE && options.mode!=GAME_PAIR;
        else if(i==DIAG)ok=state==ONLINE && engine.plan.mode && !diagThread && !retryingPath;
        else if(i==GEO || i==EGRESS)ok=options.mode<VPN_FULL && !is_paused() && (state==IDLE || state==ONLINE);
        else if(i==EXPORTFILE)ok=state==IDLE || state==ONLINE;
        else if(i==STARTUP || i==FAST_LOGIN || i==FIX_LOGIN || i==TRY_LOGIN || i==AUTO_OPEN){
            ok=(state==IDLE || state==ONLINE) && !loginPending && !loginLaunching &&
                !loginBusy && !diagThread && !geoThread && !changeDNS.active;
            if(i==TRY_LOGIN)ok=ok && state==IDLE && loginEnabled && last.valid && profileSaved;
        }
        else if(i==RECOVER)ok=editable || state==NEEDS_RESTORE;
        else if(i==REFRESH || i==ADAPTER || i==LAN || (i>=PROFILE && i<=SAVERULES) || i==TYPE) ok=editable;
        if(changeDNS.active && ((i>=SAVEDLIST && i<=SVNEXT) || i==CONNECT || i==DIAG || i==GEO || i==EGRESS || i==STARTUP || i==FAST_LOGIN || i==EXPORTFILE))ok=0;
        if(loginPending && i!=THEME && i!=FULL && i!=CONNECT && i!=HOME && i!=LOG && i!=RANK && i!=SETTINGS && i!=ALERTS && i!=BACKGROUND)ok=0;
        EnableWindow(ctrl[i],ok);
        int visible=vis[i]==page || vis[i]==PAGE_ALL;
        if(i>=QUICK1 && i<=QUICK4 && i-QUICK1+quickOffset>=(int)book.count)visible=0;
        if(i==FAST_LOGIN && (!loginEnabled || fastLogin || loginMoved))visible=0;
        if(i==FIX_LOGIN && !loginEnabled && !loginMoved)visible=0;
        if((i==TRY_LOGIN || i==AUTO_OPEN) && !loginEnabled)visible=0;
        if(i==MOREQUICK && book.count<=QUICK_COUNT)visible=0;
        if(i==GAME_IPV4 && !game_filter(options.mode))visible=0;
        if(i==LAN && !two_links(options.mode))visible=0;
        if(i>=DEVICE && i<=CLEARPC && !address_mode(URL))visible=0;
        if(i>=SVDEVICE && i<=SVCLEARPC && !address_mode(SVURL))visible=0;
        ShowWindow(ctrl[i],visible?5:0);
        if(isCombo[i] || i<=RECOVER || i==CONNECT || i==RECORD || i==RANK || i==SETTINGS || i>=SECURITY)InvalidateRect(ctrl[i],0,1);
    }
    switch_labels();
    SetWindowTextW(ctrl[EDGE_DNS],options.mode==GAME_PAIR?L"Edge livre":!edgeFound?L"Sem Edge":edgeEnabled?L"Edge próprio":L"Edge restrito");
    SetWindowTextW(ctrl[THEME],options.dark?L"Modo claro":L"Modo escuro");
    SetWindowTextW(ctrl[FULL],full?L"Sair da tela cheia":L"Tela cheia   F11");
    SetWindowTextW(ctrl[CACHEBTN],options.cache?L"Cache ligado":L"Cache desligado");
    SetWindowTextW(ctrl[GAME_IPV4],game_ipv4()?L"IPv4 ativo · Desligar":L"Preferir IPv4");
    SetWindowTextW(ctrl[DIAG],diagThread?L"Verificando...":is_paused()?L"Retestar rota":L"Verificar proteção");
    SetWindowTextW(ctrl[CONNECT],can_resume()?L"Retomar":loginPending && state==IDLE?L"Cancelar":state==ONLINE?L"Desconectar":state==IDLE?L"Conectar":L"Aguarde...");
    invalidate();tray_sync();
}
static void goto_page(int p){page=p;update_controls();}
static int prepare(Plan *p,int onlyRules){
    if(!getpref() && !onlyRules){goto_page(1);device_error(URL);return 0;}
    if(!onlyRules){
        if(prefs.idx==NEXTDNS_PRESET && !loginPending && state==IDLE){
            if(!nextdns_url(prefs.url)){
                goto_page(1);say(nextdns_help(),1);SetFocus(ctrl[URL]);return 0;
            }
            if(!prefs.ips[0])wide(prefs.ips,150,presets[NEXTDNS_PRESET].ips);
            fill_address(URL,prefs.url);SetWindowTextW(ctrl[IPS],prefs.ips);
            sync_active();
        }
        char url[770],ips[150];
        if(!to_ascii_text(url,sizeof url,prefs.url) || !to_ascii_text(ips,sizeof ips,prefs.ips) ||
           !endpoint(&p->primary,url,ips) ||
           (p->primary.proto==PLAIN && p->primary.port==5354)){
            goto_page(1);say(L"Revise o endereço, o ID e os IPs. Para udp:// use só o endereço e deixe os IPs vazios.",1);
            return 0;
        }
        wide(selectedHost,COUNT(selectedHost),p->primary.host);
    }
    char text[MAXTEXT+1];
    if(!to_ascii_text(text,sizeof text,prefs.rules)){
        goto_page(2);say(L"Use texto ASCII nas regras. Para nomes com acentos, use Punycode.",1);return 0;
    }
    int err=rules(p,text);
    if(err){
        W msg[180];wsprintfW(msg,L"Linha %d inválida ou limite de 1.024 regras excedido. Confira a ação e o domínio.",err);
        goto_page(2);say(msg,1);return 0;
    }
    return 1;
}
static void create_control(int id,int p,Str type,Str text,U style,int x,int y,int w,int h,int f){
    vis[id]=p;geometry[id]=(Rect){x,y,w,h};face[id]=f;
    H c=CreateWindowExW(0,type,text,0x40010000u|style,px(x),px(y),px(w),px(h),mainwin,(H)(Q)id,instance,0);
    if(!c){MessageBoxW(mainwin,L"Não foi possível criar a interface.",TITLE,16);ExitProcess(1);}
    ctrl[id]=c;SendMessageW(c,0x30,(Q)font[f],1);
    isCombo[id]=weq(type,L"COMBOBOX");
    if(isCombo[id] || weq(type,L"BUTTON")){
        SetWindowSubclass(c,component,id,0);
        if(isCombo[id])size_combo(id);
    }
}
static void btn(int id,int pageid,Str s,int x,int y,int w,int h){
    create_control(id,pageid,L"BUTTON",s,11,x,y,w,h,1);
}
static void edit(int id,int p,Str text,int x,int y,int w,int h,int limit,int multi){
    U style=multi?0x3000c4|0x1000|(id==HIST?0x800:0):0x80;
    create_control(id,p,L"EDIT",text,style,x,y,w,h,multi?6:2);
    SendMessageW(ctrl[id],0xc5,limit,0);
}
static void combo(int id,int p,int x,int y,int w){
    create_control(id,p,L"COMBOBOX",L"",0x200103,x,y,w,340,7);
}
#include "activity.h"
#include "dashboard.h"
#include "service_panel.h"
static void controls(void){
    btn(HOME,PAGE_ALL,L"Conexão",14,110,176,43);
    btn(SERVERS,PAGE_ALL,L"Servidores",14,204,176,43);
    btn(RULES,PAGE_ALL,L"Regras",14,251,176,43);
    btn(LOG,PAGE_ALL,L"Atividade",14,338,176,43);
    btn(SECURITY,PAGE_ALL,L"Proteção",14,472,176,43);
    btn(RECOVER,PAGE_ALL,L"Restaurar DNS",16,604,172,42);
    btn(THEME,PAGE_ALL,L"Modo escuro",844,22,151,39);
    btn(FULL,PAGE_ALL,L"Tela cheia   F11",1007,22,41,39);
    btn(CONNECT,0,L"Conectar",266,228,160,45);
    btn(CHOOSE,0,L"Configurar",438,228,128,45);
    btn(BOOK_LINK,0,L"Meus DNS",932,314,116,40);
    btn(MODE_LINK,0,L"Ver proteção",844,485,186,40);
    combo(ADAPTER,0,256,486,514);combo(LAN,0,518,486,252);
    btn(REFRESH,0,L"Atualizar",778,485,40,40);
    combo(PROFILE,1,262,147,482);
    for(int k=0;k<COUNT(presets);k++){W s[96];wide(s,96,presets[k].name);add(PROFILE,s);}
    edit(URL,1,L"",274,232,736,24,769,0);
    edit(IPS,1,L"",274,310,736,24,149,0);
    edit(DEVICE,1,L"",274,388,407,24,DEVICE_CAP-1,0);
    btn(PCNAME,1,L"Usar nome do PC",706,380,193,39);
    btn(CLEARPC,1,L"Limpar",911,380,111,39);
    edit(DOMAIN,1,L"example.com",274,549,383,24,253,0);
    combo(TYPE,1,684,542,118);add(TYPE,L"A");add(TYPE,L"AAAA");sel(TYPE,0);
    btn(TEST,1,L"Testar",816,541,206,39);btn(SAVE,1,L"Salvar",688,22,130,39);
    edit(EDITOR,2,L"",276,253,732,293,MAXTEXT,1);
    btn(CHECKRULES,2,L"Validar regras",262,588,170,41);
    btn(SAVERULES,2,L"Salvar",688,22,130,39);
    setup_panels();
    combo(MODE,6,262,158,462);
    add(MODE,L"Compatibilidade   /   Permitir outros DNS");
    add(MODE,L"Exclusivo   /   DNS do Brisa");
    add(MODE,L"X-VPN   /   Túnel completo");
    add(MODE,L"Jogos   /   X-VPN com túnel dividido");
    add(MODE,L"Jogos   /   Compatibilidade");
    add(MODE,L"Jogos   /   X-VPN sem placa virtual");sel(MODE,options.mode);
    btn(EDGE_DNS,6,L"DNS do Edge",833,280,189,40);
    btn(GAME_IPV4,6,L"Preferir IPv4",618,22,214,39);
    btn(GAMECHECK,6,L"Diagnóstico de jogos",590,386,224,41);
    btn(DIAG,6,L"Verificar proteção",741,157,281,40);
    btn(CACHEBTN,6,L"Cache",590,489,224,41);
    btn(EMPTYCACHE,6,L"Limpar cache",827,489,195,41);
    btn(GAME_PREP,6,L"Preparar jogo",827,386,195,41);
    btn(IMPORTFILE,6,L"Importar",663,589,171,41);
    btn(EXPORTFILE,6,L"Exportar",847,589,175,41);
    int hasPrefs=loadpref();
    if(hasPrefs){
        sel(PROFILE,prefs.idx);fill_address(URL,prefs.url);SetWindowTextW(ctrl[IPS],prefs.ips);
        SetWindowTextW(ctrl[EDITOR],prefs.rules);
    }else{sel(PROFILE,0);setpreset();}
    setup_services(hasPrefs);
    refresh();say(options.mode==GAME_SINGLE?L"Confira o Wi-Fi ou Ethernet em uso e mantenha o Brisa dentro da X-VPN.":two_links(options.mode)?L"Confira o adaptador da X-VPN e a rede direta usada pelo jogo.":options.mode==VPN_FULL?L"Conecte a X-VPN e confirme o adaptador virtual.":L"Escolha o serviço e o adaptador de rede para conectar.",0);
    if(bookLocked)say(L"Lista salva inacessível. Os atalhos padrão estão disponíveis em modo leitura.",1);
    Backup b;
    if(original(&b)!=0){
        state=NEEDS_RESTORE;say(L"Há uma restauração pendente. Use Restaurar DNS antes de conectar.",1);
    }
    update_controls();
}
#include "appearance.h"
#include "interface.h"
static void redraw(H w){
    Paint ps;H real=BeginPaint(w,&ps);
    // Clip repaints to the dirty area. Counter-only ticks do not rescale the
    // panoramic artwork or allocate a display-sized bitmap.
    Rect r=ps.area,bounds=rect(236,562,812,94);
    int width=r.r-r.l,height=r.b-r.t;
    if(width<=0 || height<=0){EndPaint(w,&ps);return;}
    int metrics=page==0 && r.l>=bounds.l && r.r<=bounds.r && r.t>=bounds.t && r.b<=bounds.b;
    H dc=CreateCompatibleDC(real),b=CreateCompatibleBitmap(real,width,height);
    if(!dc || !b){
        if(b)DeleteObject(b);
        if(dc)DeleteDC(dc);
        paint_body(real);EndPaint(w,&ps);return;
    }
    H old=SelectObject(dc,b);
    SetViewportOrgEx(dc,-r.l,-r.t,0);
    if(metrics){fillbox(dc,r,BG);panel_metrics(dc);}else paint_body(dc);
    BitBlt(real,r.l,r.t,width,height,dc,r.l,r.t,0xcc0020);
    SelectObject(dc,old);DeleteObject(b);DeleteDC(dc);EndPaint(w,&ps);
}
