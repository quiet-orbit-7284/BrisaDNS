typedef struct {U version,index,resume;} Choices;
static Choices choices={1,2,0};
static U rankRevision;
static int settings_save(void){return putval(HKCU,L"Painel2",&choices,sizeof choices,0);}
static void settings_load(void){
    W edgeFile[320];U allowEdge=0,cb=sizeof allowEdge;
    edgeFound=edge_path(edgeFile);
    int err=RegGetValueW(HKCU,APPKEY,L"EdgeDoH1",8,0,&allowEdge,&cb);
    edgeEnabled=edgeFound && (err==2 || (!err && cb==sizeof allowEdge && allowEdge==1));
    Choices c={0};U n=sizeof c;
    if(!RegGetValueW(HKCU,APPKEY,L"Painel2",8,0,&c,&n) && n==sizeof c &&
       c.version==1 && c.index<(U)COUNT(capacities) && c.resume<=1)choices=c;
    if(choices.resume && !resize_history(choices.index)){choices.index=0;resize_history(0);}
    if(choices.resume && stats.ring)stats.record=1;
    read_open_pref();loginEnabled=registration()==1;
    if(loginEnabled || loginMoved)load_last();
}
static void set_capacity(void){
    int idx=current(CAPACITY);if(idx<0 || idx>=COUNT(capacities))return;
    if(idx<(int)choices.index){
        AcquireSRWLockExclusive(&statslock);int loss=stats.saved-capacities[idx];ReleaseSRWLockExclusive(&statslock);
        if(loss>0 && MessageBoxW(mainwin,L"Reduzir o limite remove as consultas mais antigas sem afetar os rankings. Continuar?",TITLE,0x124)!=6){
            sel(CAPACITY,choices.index);return;
        }
    }
    if(!resize_history(idx)){sel(CAPACITY,choices.index);say(L"Memória insuficiente. O limite anterior foi mantido.",1);return;}
    choices.index=idx;
    if(settings_save())say(L"Limite salvo. O ranking continua contando a sessão inteira.",0);
    else say(L"Limite alterado apenas nesta sessão. Não foi possível salvar.",1);
    history();
}
static void setup_panels(void){
    settings_load();load_tray_prefs();
    btn(RANK,PAGE_ALL,L"Rankings",14,385,176,43);
    btn(SETTINGS,PAGE_ALL,L"Opções",14,519,176,43);
    btn(RECORD,3,stats.record?L"Parar registro":L"Registrar consultas",260,108,221,41);
    combo(CAPACITY,3,685,109,134);
    add(CAPACITY,L"200");add(CAPACITY,L"1.000");add(CAPACITY,L"5.000");add(CAPACITY,L"10.000");add(CAPACITY,L"50.000");
    sel(CAPACITY,choices.index);
    btn(CLEAR,3,L"Limpar",837,108,187,41);
    init_list();
    btn(DETAIL,3,L"Detalhes",260,593,135,40);
    btn(GEO,3,L"País do IP",406,593,141,40);
    btn(EGRESS,3,L"País de saída",558,593,168,40);
    btn(MARK_PAGE,3,L"Marcar IP",737,593,135,40);
    btn(LATEST,3,L"Ir à última",883,593,141,40);
    combo(RANKFILTER,4,743,117,281);
    add(RANKFILTER,L"Todas as fontes");add(RANKFILTER,L"DNS principal");add(RANKFILTER,L"Regras locais");
    add(RANKFILTER,L"DNS por regra");add(RANKFILTER,L"Só confirmados");add(RANKFILTER,L"Só prováveis");sel(RANKFILTER,0);
    btn(RANK_RESET,4,L"Zerar sessão",659,22,159,39);
    btn(AUTO_OPEN,5,L"Ao abrir",262,240,242,42);
    btn(FIX_LOGIN,5,L"Reparar início",518,240,204,42);
    btn(TRY_LOGIN,5,L"Testar agora",736,240,286,42);
    btn(FAST_LOGIN,5,L"Priorizar",716,109,128,40);
    btn(STARTUP,5,L"Ativar",857,109,165,40);
    btn(BACKGROUND,5,L"Ativar",857,366,165,40);
    btn(ALERTS,5,L"Ativar",857,471,165,40);
    btn(RESUME,5,L"Ativar",857,576,165,40);
}
static void switch_labels(void){
    SetWindowTextW(ctrl[AUTO_OPEN],reconnectOpen?L"Ao abrir · Conectar":L"Ao abrir · Aguardar");
    SetWindowTextW(ctrl[STARTUP],loginEnabled?L"Desativar":loginMoved?L"Remover antigo":L"Ativar");
    SetWindowTextW(ctrl[ALERTS],trayPrefs.alerts?L"Desativar":L"Ativar");
    SetWindowTextW(ctrl[BACKGROUND],trayPrefs.background?L"Desativar":L"Ativar");
    SetWindowTextW(ctrl[RESUME],choices.resume?L"Desativar":L"Ativar");
}
static void rank_bar(H dc,int x,int y,int w,Str text,int amount,int max,U color){
    W num[24];wsprintfW(num,L"%d",amount);
    TXT(x,y,w-64,21,7,INK,text);label(dc,rect(x+w-64,y,64,21),1,INK,num,2);
    fillbox(dc,rect(x,y+24,w,4),BG);
    int span=(int)(((u64)w*amount+max-1)/max);
    fillbox(dc,rect(x,y+24,span,4),color);
}
// Prefer a user-chosen label. Never display DNS profile IDs or device
// path segments in the session header, including when the service was removed.
static Str session_label(void){
    if(!last.valid)return L"Nenhuma conexão registrada";
    int row=service_index(&book,last.data.url,last.data.ips);
    if(row>=0)return book.rows[row].name;
    if(weq(last.data.url,L"https://freedns.controld.com/p2"))return L"Control D p2";
    Service service={.preset=last.data.idx};Endpoint e;
    wcopy(service.url,COUNT(service.url),last.data.url);
    wcopy(service.ips,COUNT(service.ips),last.data.ips);
    if(!service_endpoint(&service,&e))return L"Perfil personalizado";
    if(provider_id(&e)==CD_OPEN)return L"Control D p0";
    if(provider_id(&e)==CONTROLD_DNS)return L"Control D";
    if(provider_id(&e)==NEXT_DNS)return L"NextDNS";
    if(within_name(e.host,"adguard-dns.com"))return L"AdGuard DNS";
    return protocol(e.proto);
}
static void rank_panel(H dc){
    Ranking r;int filter=current(RANKFILTER);
    if(filter<0||filter>=FILTERS)filter=0;
    AcquireSRWLockExclusive(&statslock);r=stats.rank[filter];rankRevision=stats.count;
    int samples=stats.count;ReleaseSRWLockExclusive(&statslock);
    W b[380];
    card(dc,236,84,812,102);
    badge(dc,261,115,IC_SHIELD,GREEN,SOFT);
    TXT(313,96,409,24,10,SUB,session_label());
    wsprintfW(b,L"%d confirmados   ·   %d prováveis",r.total-r.possible,r.possible);
    TXT(313,121,413,28,3,INK,b);
    wsprintfW(b,L"%d consultas na sessão    ·    %d sem empresa",samples,r.unknown);
    TXT(313,152,411,21,7,SUB,b);
    for(int j=0;j<2;j++){
        int x=236+416*j,top[7];card(dc,x,204,396,412);
        const int *freq=j?r.nation:r.company;
        int n=top_items(freq,j?NATIONS:COUNT(owners),top,COUNT(top));
        badge(dc,x+21,223,j?IC_GLOBE:IC_LAYERS,j?BLUE:GREEN,j?BLUEBG:SOFT);
        TXT(x+72,222,300,40,9,INK,j?L"Países das empresas":L"Empresas mais bloqueadas");
        for(int k=0;k<n;k++){
            int idx=top[k];
            if(j)wcopy(b,380,country_label(idx));else wide(b,380,owners[idx].name);
            rank_bar(dc,x+23,280+45*k,350,b,freq[idx],freq[top[0]],j?BLUE:GREEN);
        }
        if(!n){
            badge(dc,x+179,371,IC_CHART,MUTED,BG);
            label(dc,rect(x+12,423,372,30),1,INK,!r.total?L"Nenhum bloqueio neste filtro":L"Sem identificação disponível",1);
            label(dc,rect(x+12,454,372,26),7,SUB,r.total?L"Empresa fora do catálogo local.":L"Só entram consultas feitas pelo Brisa.",1);
        }
    }
    int noFilters=last.valid && (weq(last.data.url,L"https://freedns.controld.com/p0") ||
        weq(last.data.url,L"tls://p0.freedns.controld.com"));
    TXT(236,623,812,34,7,noFilters?RED:SUB,noFilters?L"Control D p0 não filtra. Em Meus DNS, use o modelo p2 ou o ID do seu perfil.":
        edgeEnabled && has_filters(options.mode)?L"O DNS próprio do Edge fica fora do ranking. O país é uma estimativa pela empresa.":L"País estimado pela empresa. Só entram consultas feitas pelo Brisa.");
}
static void settings_row(H dc,int y,int icon,Str title,Str subtitle,int enabled){
    badge(dc,262,y+10,icon,enabled?GREEN:SUB,enabled?SOFT:BG);
    TXT(316,y,516,27,9,INK,title);
    TXT(316,y+30,535,25,7,SUB,subtitle);
}
static Str login_status(void){
    if(loginMoved)return L"O caminho mudou. Abra a cópia instalada e use Reparar início.";
    if(!loginEnabled)return L"Desativado. Ative para reconectar o último DNS ao entrar na conta.";
    if(fastLogin && loginHealth==TASK_OFF)return L"Tarefa desativada no Windows. Use Reparar início para reativar.";
    if(fastLogin && loginHealth==TASK_ABSENT)return L"Tarefa ausente no Windows. Clique em Reparar início.";
    if(fastLogin && loginHealth==TASK_CHANGED)return L"Comando ou gatilho alterado. Confira a tarefa e use Reparar início.";
    if(fastLogin && loginHealth==TASK_UNKNOWN)return L"Agendador indisponível. Confira o início automático no Windows.";
    if(profileLocked && !last.valid)return L"O Windows ainda não liberou o perfil. Confira a conta e tente novamente.";
    if(!last.valid || !profileSaved)return L"Falta o perfil. Conecte ao servidor e à placa desejados uma vez.";
    if(loginPending)return L"Reconexão em andamento. Veja a mensagem na parte inferior da janela.";
    if(!last.local && last.data.version>=2 && last.data.version!=options.mode+2)
        return L"Modo alterado. Reconecte manualmente para salvar o novo modo de proteção.";
    if(last.local)return L"Somente proxy local. Conecte a uma placa para alterar o DNS do Windows.";
    return fastLogin?L"Tarefa de login verificada. O Windows pode pedir permissão para aplicar o DNS.":
        L"Início padrão. Em Inicialização do Windows, confira se o Brisa está ativo.";
}
static void panel_settings(H dc){
    card(dc,236,84,812,226);
    int issue=loginMoved || (loginEnabled && (!last.valid || !profileSaved ||
        (!last.local && last.data.version>=2 && last.data.version!=options.mode+2) ||
        (fastLogin && loginHealth!=TASK_VALID)));
    U color=issue?RED:loginEnabled?GREEN:SUB;
    badge(dc,262,108,IC_MONITOR,issue?RED:GREEN,issue?DANGER:SOFT);
    TXT(315,110,392,34,3,INK,L"Iniciar com o Windows");
    TXT(262,156,760,26,7,color,login_status());
    W b[470];
    if(last.valid)wsprintfW(b,L"%s   ·   %s",last.adapter,session_label());
    else wcopy(b,470,L"Conecte uma vez para definir o DNS e o adaptador.");
    TXT(262,188,760,29,1,INK,b);
    if(!loginEnabled && !loginMoved)TXT(262,239,751,41,2,SUB,L"Ative o início automático para testar e ajustar a reconexão.");
    card(dc,236,329,812,327);
    fillbox(dc,rect(262,440,760,1),LINE);fillbox(dc,rect(262,545,760,1),LINE);
    settings_row(dc,357,IC_MOON,L"Abrir em segundo plano",trayPrefs.background?
        L"Ao entrar no Windows, o Brisa vai direto para a bandeja.":
        L"A janela ficará visível no início automático.",trayPrefs.background);
    settings_row(dc,462,IC_BELL,L"Notificações de conexão",trayPrefs.alerts?
        L"O Windows pode avisar quando o estado do DNS mudar.":
        L"O ícone da bandeja continua mostrando o estado da conexão.",trayPrefs.alerts);
    settings_row(dc,567,IC_FILE,L"Registrar consultas ao abrir",choices.resume?
        L"Os domínios ficam na memória até limpar o histórico ou sair.":
        L"Para registrar apenas nesta sessão, abra Atividade.",choices.resume);
}
