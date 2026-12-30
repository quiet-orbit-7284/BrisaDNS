static void apply_palette(void){
    DwmSetWindowAttribute(mainwin,20,&options.dark,4);
    SendMessageW(ctrl[HIST],0x1001,0,PAPER);SendMessageW(ctrl[HIST],0x1026,0,PAPER);
    SendMessageW(ctrl[HIST],0x1024,0,INK);
    for(int i=1;i<LASTID;i++)if(ctrl[i])InvalidateRect(ctrl[i],0,1);
    invalidate();
}
static int save_options(void){
    int ok=putval(HKCU,L"Protecao3",&options,sizeof options,0);
    say(ok?L"Preferências salvas neste computador.":L"Falha ao salvar. Preferências válidas apenas nesta sessão.",!ok);
    return ok;
}
static void change_mode(void){
    int i=current(MODE);
    if(state!=IDLE || loginPending || geoThread || i<0 || i>GAME_SINGLE){sel(MODE,options.mode);return;}
    modeMissing=0;options.mode=i;
    if(save_options() && i>=VPN_FULL)say(i==GAME_SINGLE?L"Em Conexão, escolha o Wi-Fi ou Ethernet em uso. O túnel depende da X-VPN.":two_links(i)?L"Em Conexão, escolha a X-VPN e a rede direta do jogo.":L"Conecte a X-VPN e confira o adaptador virtual em Conexão.",0);
    refresh();reset_test();update_controls();
}
static void set_theme(int dark){
    options.dark=dark;
    H brush=CreateSolidBrush(PAPER);
    if(brush){DeleteObject(white);white=brush;}
    apply_palette();
}
static void toggle_theme(void){
    set_theme(!options.dark);save_options();update_controls();
}
static void toggle_full(void){
    typedef struct {U size;Rect screen,work;U flags;} Monitor;
    Monitor m={.size=sizeof m};
    Rect target;
    if(!full){
        if(!GetWindowRect(mainwin,&windowed) || !GetMonitorInfoW(MonitorFromWindow(mainwin,2),&m))return;
        normalScale=scale;target=m.screen;
        int width=target.r-target.l,height=target.b-target.t;
        scale=MIN(width*100/WIDTH,height*100/HEIGHT);
        ox=(width-px(WIDTH))/2;oy=(height-px(HEIGHT))/2;
    }else{scale=normalScale;ox=oy=0;target=windowed;}
    full=!full;
    SetWindowLongW(mainwin,-16,full?0x92000000u:(STYLE|0x10000000u));
    SetWindowPos(mainwin,0,target.l,target.t,target.r-target.l,target.b-target.t,0x24);
    H prev[COUNT(font)];
    for(int i=0;i<COUNT(font);i++){
        prev[i]=font[i];
        H f=make_font(i);
        if(f)font[i]=f;
    }
    for(int i=1;i<LASTID;i++)if(ctrl[i]){
        Rect g=geometry[i];
        SendMessageW(ctrl[i],0x30,(Q)font[face[i]],0);
        if(isCombo[i])size_combo(i);
        MoveWindow(ctrl[i],ox+px(g.l),oy+px(g.t),px(g.r),px(g.b),1);
    }
    for(int i=0;i<COUNT(font);i++)if(prev[i]!=font[i])DeleteObject(prev[i]);
    int widths[]={75,195,101,119,54,77,190,70,101,65};
    for(int j=0;j<COUNT(widths);j++)SendMessageW(ctrl[HIST],0x101e,j,px(widths[j]));
    update_controls();
}
