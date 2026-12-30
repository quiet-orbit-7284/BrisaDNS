// Only the UI thread owns the shell icon. Selected profiles, test probes,
// and retries are separate from a working DNS session.
typedef struct {U version,alerts,background;} TrayPrefs;
static TrayPrefs trayPrefs={1,1,1};
#define TRAY_VALUE L"Bandeja1"
static void load_tray_prefs(void){
    TrayPrefs p={0};U size=sizeof p;
    if(!RegGetValueW(HKCU,APPKEY,TRAY_VALUE,8,0,&p,&size) &&
       size==sizeof p && p.version==1 && p.alerts<=1 && p.background<=1)trayPrefs=p;
}
static void toggle_tray_pref(int id){
    TrayPrefs p=trayPrefs;
    if(id==ALERTS)p.alerts^=1;else p.background^=1;
    if(!putval(HKCU,TRAY_VALUE,&p,sizeof p,0)){
        say(L"Não foi possível salvar esta opção. A configuração anterior foi mantida.",1);return;
    }
    trayPrefs=p;
    if(id==ALERTS)say(p.alerts?L"Notificações ativadas. Confira também as permissões de notificações do Windows.":
        L"Notificações desativadas. O ícone de estado continuará na bandeja.",0);
    else say(p.background?L"Com o início automático ativo, o Brisa abrirá na bandeja ao entrar no Windows.":
        L"A janela ficará visível ao iniciar com o Windows.",0);
}
static void tray_notice(Str title,Str message,int warning){
    if(!trayon || !trayPrefs.alerts)return;
    Tray info=tray;
    info.flags=0x10; // NIF_INFO
    info.flags2=0x80|(warning?2:1); // NIIF_RESPECT_QUIET_TIME | NIIF_WARNING / NIIF_INFO
    wcopy(info.title,COUNT(info.title),title);wcopy(info.info,COUNT(info.info),message);
    Shell_NotifyIconW(1,&info);
}
enum {TS_OFF,TS_ON,TS_WAIT,TS_PAUSE,TS_LOCAL,TS_REPAIR,TS_END};
static struct {
    int painted,stable,attempting;
    Str provider;
    u64 retry;
} indicator;
static int session_view(void){
    if(state==NEEDS_RESTORE)return TS_REPAIR;
    if(state==STOPPING && loginPending)return TS_WAIT;
    if(state==REVERTING || state==STOPPING || state==RECOVERING)return TS_END;
    if(state==ONLINE){
        if(pathRequired || is_paused() || firstPath)return (pathOnly && diagThread) || retryingPath?TS_WAIT:TS_PAUSE;
        return localOnly?TS_LOCAL:TS_ON;
    }
    if(loginPending || state==CHECKING || state==APPLYING)return TS_WAIT;
    return TS_OFF;
}
static int tray_icon_id(int phase){
    static const int icon[]={2,3,4,5,6,7,4};
    return icon[phase];
}
// Derive a public name from the actual session. Never copy a custom host,
// device label, profile ID, query or URL into a state notification.
static Str public_provider(void){
    const char *host=engine.plan.primary.host;
    if(same(host,"dns.nextdns.io"))return L"NextDNS";
    if(same(host,"cloudflare-dns.com") || same(host,"one.one.one.one"))return L"Cloudflare";
    if(same(host,"dns.adguard-dns.com"))return L"AdGuard";
    if(same(host,"dns.quad9.net"))return L"Quad9";
    if(same(host,"dns.google"))return L"Google";
    if(same(host,"dns.controld.com") || same(host,"freedns.controld.com"))return L"Control D";
    return protocol(engine.plan.primary.proto);
}
static Str tray_caption(int phase){
    switch(phase){
    case TS_ON:return L"DNS conectado";
    case TS_LOCAL:return L"Proxy local ativo";
    case TS_WAIT:return L"Conectando";
    case TS_PAUSE:return L"DNS suspenso";
    case TS_END:return L"Finalizando";
    case TS_REPAIR:return L"Restauração pendente";
    default:return L"DNS desconectado";
    }
}
static void tray_paint(int phase,Str provider){
    if(trayon && indicator.painted==phase && indicator.provider==provider)return;
    if(!trayon && now()<indicator.retry)return;
    tray.icon=LoadIconW(instance,WINID(tray_icon_id(phase)));
    if(!tray.icon)tray.icon=LoadIconW(instance,WINID(1));
    if(!tray.icon)tray.icon=LoadIconW(0,WINID(32512));
    if(provider)wsprintfW(tray.tip,L"Brisa DNS  ·  %s  ·  %s",tray_caption(phase),provider);
    else wsprintfW(tray.tip,L"Brisa DNS  ·  %s",tray_caption(phase));
    tray.flags=7;
    int prev=trayon;
    trayon=Shell_NotifyIconW(prev?1:0,&tray);
    if(!trayon)trayon=Shell_NotifyIconW(prev?0:1,&tray);
    if(!trayon){
        indicator.retry=now()+3000;
        if(!leaving && !IsWindowVisible(mainwin))ShowWindow(mainwin,9);
    }
    indicator.painted=phase;indicator.provider=provider;
}
static void tray_sync(void){
    if(!tray.cb)return;
    int phase=session_view(),old=indicator.stable;
    Str provider=phase==TS_ON || phase==TS_LOCAL?public_provider():0;
    tray_paint(phase,provider);
    // Intermediate transitions never generate a false offline/online pair.
    if(phase==TS_END)return;
    if(phase==TS_WAIT){
        if(!old)indicator.attempting=1;
        return;
    }
    int attempted=indicator.attempting;
    indicator.attempting=0;indicator.stable=phase;
    if(old==phase){
        if(phase==TS_OFF && attempted && errorText && !leaving)
            tray_notice(L"Brisa DNS · Falha ao conectar",L"O DNS não foi ativado. Abra o Brisa para conferir o motivo.",1);
        return;
    }
    if(phase==TS_ON){
        W msg[170];
        wsprintfW(msg,L"%s  ·  %s",provider,engine.plan.mode==GAME_SINGLE?L"Uma placa · VPN não verificada":engine.plan.mode==GAME_PAIR?L"Jogos · Compatibilidade":engine.plan.mode==VPN_SPLIT?L"VPN e rede do jogo":
            engine.plan.mode==VPN_FULL?L"DNS pelo túnel da VPN":engine.plan.mode?L"Modo exclusivo":L"Modo de compatibilidade");
        tray_notice(old==TS_PAUSE?L"Brisa DNS · Conexão retomada":L"Brisa DNS · DNS conectado",msg,0);
    }else if(phase==TS_LOCAL){
        tray_notice(L"Brisa DNS · Proxy local conectado",L"Escutando em 127.0.0.1:5354. O DNS do Windows foi mantido.",0);
    }else if(phase==TS_PAUSE){
        tray_notice(L"Brisa DNS · DNS suspenso",L"A rota de DNS não foi confirmada. Abra Proteção e clique em Retestar rota.",1);
    }else if(phase==TS_REPAIR){
        tray_notice(L"Brisa DNS · Restauração pendente",L"Abra o Brisa e confira o adaptador antes de usar Restaurar DNS.",1);
    }else if(old==TS_LOCAL){
        tray_notice(L"Brisa DNS · Proxy local desconectado",L"O proxy local foi encerrado. O DNS do Windows foi mantido.",0);
    }else if(old==TS_ON || old==TS_PAUSE){
        tray_notice(L"Brisa DNS · DNS desconectado",errorText?L"A sessão terminou com um aviso. Confira a conexão no Brisa.":
            L"O Brisa encerrou a sessão de DNS no adaptador.",errorText);
    }
}
static void tray_add(void){
    tray.cb=sizeof tray;tray.win=mainwin;tray.id=1;tray.msg=0x8020;
    // When Explorer restarts, refresh the drawing, not the session history.
    trayon=0;indicator.retry=0;tray_sync();
}
static int start_hidden(void){
    return loginArgument && loginEnabled && loginPending && trayPrefs.background && trayon;
}
