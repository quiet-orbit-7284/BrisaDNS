// Diagnostics never change the proxy or inspect a game process. Do not print
// proxy URLs, credentials or the DNS profile. Nothing is uploaded.
typedef struct {int discover;W *script,*manual,*bypass;} UserProxy;
typedef struct {U type;W *proxy,*bypass;} MachineProxy;
_Static_assert(sizeof(UserProxy)==32 && sizeof(MachineProxy)==24,"WinHTTP proxy ABI");
typedef struct {int manual,pac,discover,machine;} ProxyStatus;
static ProxyStatus proxy_status(void){
    UserProxy u={0};MachineProxy m={0};
    ProxyStatus s={-1,-1,-1,-1};
    if(WinHttpGetIEProxyConfigForCurrentUser(&u)){
        s.manual=u.manual && *u.manual;s.pac=u.script && *u.script;s.discover=!!u.discover;
    }
    if(WinHttpGetDefaultProxyConfiguration(&m)){
        if(m.type==1)s.machine=0;
        else if(m.type==3 && m.proxy && *m.proxy)s.machine=1;
    }
    W *allocs[]={u.script,u.manual,u.bypass,m.proxy,m.bypass};
    for(int i=0;i<COUNT(allocs);i++)if(allocs[i])GlobalFree(allocs[i]);
    return s;
}
// The proxy sees domain names, not process identity. Suffixes below only
// prioritize information already present in opt-in history. No routing rules.
static int game_domain(const char *name){
    static const char *bases[]={"marvelrivals.com","netease.com","neteasegames.com",
        "easebar.com","steamserver.net","steampowered.com","steamcommunity.com",
        "epicgames.com","epicgames.dev"};
    for(int k=0;k<COUNT(bases);k++)if(within_name(name,bases[k]))return 1;
    return 0;
}
static int game_global6(const Result *r){
    // firstip() renders the first IPv6 hextet as four hex digits.
    return r->type==28 && !r->block && !r->code && !r->v4hint &&
        (r->ip[0]=='2' || r->ip[0]=='3') && r->ip[4]==':';
}
typedef struct {
    int total,blocked,failure,nx,record,related,public6,hints;
    Result latest,issue;
} GameStats;
static GameStats recent_results(const Stats *s,u64 tick){
    GameStats g={.record=s->record};
    if(!s->record || !s->ring)return g;
    for(int i=s->saved-1;i>=0;i--){
        const Entry *e=&s->ring[logindex(s,i)];const Result *r=&e->r;
        if(e->stamp>tick || tick-e->stamp>120000)continue;
        g.total++;
        int related=game_domain(r->name);
        if(related){
            g.related++;g.public6+=game_global6(r);g.hints+=!!r->v4hint;
        }
        if(r->block)g.blocked++;
        else if(r->code==3)g.nx++;
        else if(r->code!=0)g.failure++;
        else continue;
        if(!g.latest.name[0])g.latest=*r;
        if(related && !g.issue.name[0])g.issue=*r;
    }
    return g;
}
static Str flag_text(int v){return v<0?L"sem dados":v?L"sim":L"não";}
static void game_diagnostic(void){
    ProxyStatus s=proxy_status();
    AcquireSRWLockExclusive(&statslock);
    GameStats g=recent_results(&stats,now());
    ReleaseSRWLockExclusive(&statslock);
    W activity[512],report[1024],name[136]={0};
    int split=state==ONLINE && game_filter(engine.plan.mode);
    if(!g.record)wcopy(activity,512,L"Ative Registrar consultas em Atividade, repita o login e volte em até dois minutos.");
    else{
        const Result *event=g.issue.name[0]?&g.issue:&g.latest;
        wide(name,136,event->name);
        wsprintfW(activity,L"Total    %d     Bloqueios e prováveis    %d     Erros    %d     NXDOMAIN    %d\n\nDomínios do jogo, editora ou lojas    %d\nIPv6 público retornado    %d     Preferência IPv4 aplicada    %d\n%s    %s   %s",
            g.total,g.blocked,g.failure,g.nx,g.related,g.public6,g.hints,
            g.issue.name[0]?L"Ocorrência nesse grupo":L"Ocorrência geral",*name?name:L"Nenhuma",*name?status_text(event):L"");
    }
    Str route=state!=ONLINE?L"Brisa desconectado":is_paused()?L"Encaminhamento suspenso":
        engine.plan.mode==GAME_PAIR?L"Jogos / Compatibilidade. Duas placas, sem bloqueios globais.":
        engine.plan.mode==GAME_SINGLE?(game_ipv4()?L"Uma placa. VPN não verificada. Preferência IPv4 ativa.":L"Uma placa. VPN não verificada. Preferência IPv4 desligada."):
        split?(game_ipv4()?L"Túnel dividido. Preferência IPv4 ativa.":L"Túnel dividido. Preferência IPv4 desligada."):
        engine.plan.mode==VPN_FULL?L"Túnel completo. Para jogo excluído use Jogos.":L"Uma placa. Para jogo excluído, confira os modos Jogos.";
    Str hint=state==ONLINE && is_paused()?L"Confira a X-VPN e a rede selecionada. Use Retestar rota.":
        g.issue.block?L"Confira o domínio e o horário em Atividade e no provedor antes de mudar regras.":
        g.issue.code==3?L"NXDOMAIN pode indicar nome inexistente. Confira o registro do provedor.":
        g.issue.code?L"Há uma falha DNS nesse grupo. Confira a rota e a resposta do provedor.":
        (s.manual>0 || s.pac>0 || s.machine>0)?L"Há proxy ou script configurado. Confira a configuração de rede do Windows.":
        split && g.public6 && !game_ipv4()?L"O filtro restringe IPv6 público. Feche o jogo e o inicializador e teste Preferir IPv4.":
        split && g.hints?L"A preferência foi aplicada. Se o erro persistir, teste a rede com o CapturePro do jogo.":
        L"Confira se jogo e inicializador usam a mesma rota na X-VPN. Mantenha o Brisa no túnel.";
    wsprintfW(report,L"%s\n\nProxy manual    %s     Script    %s     Detecção automática    %s\nProxy padrão do WinHTTP    %s\n\nÚltimos dois minutos no Brisa\n%s\n\n%s\n\nAgrupamento por domínio. O Brisa não identifica o aplicativo ou a saída real do jogo.",
        route,flag_text(s.manual),flag_text(s.pac),flag_text(s.discover),flag_text(s.machine),activity,hint);
    MessageBoxW(mainwin,report,L"Brisa DNS   /   Diagnóstico de jogos",64);
}

// Explicit preflight. Use the Brisa data path, never a public fallback,
// and never add an exception to a local rule or a provider's block list.
#define GAME_SITE "www.marvelrivals.com"
static struct {int active,flushed,alternate,test6;Result site,site6;} gameTest;
static Str site_result(const Result *r,int alternate){
    if(alternate)return L"Regra de outro provedor. Teste omitido.";
    if(r->block==LOCAL_BLOCK)return L"Bloqueado por regra local";
    if(r->block==DNS_BLOCK)return L"Bloqueio informado pelo provedor";
    if(r->block)return L"Bloqueio provável. Confira o painel do DNS.";
    if(r->code==3)return L"NXDOMAIN. Nome não encontrado.";
    if(r->code || !*r->ip)return L"Sem resposta IPv4 utilizável";
    return L"Resolução IPv4 confirmada";
}
static U game_worker(H unused){
    (void)unused;
    flush_cache();
    gameTest.flushed=DnsFlushResolverCache();
    diag.path=check_path();
    if(diag.path && !is_paused() && !gameTest.alternate){
        byte q[300],answerBuf[MAXMSG];
        int n=makequery(q,GAME_SITE,1,0x6512);
        resolve(&diag.plan,q,n,answerBuf,1,&gameTest.site);
        if(game_filter(diag.plan.mode) && !is_paused()){
            n=makequery(q,GAME_SITE,28,0x6513);
            gameTest.test6=client_resolve(&diag.plan,q,n,answerBuf,1,&gameTest.site6)>0;
        }
    }
    return 0;
}
static int game_ready(void){
    return state==ONLINE && !localOnly && !is_paused() && !diagThread && !changeDNS.active &&
        !geoThread && !pathRequired && !leaving && guard && WaitForSingleObject(guard,0)==258;
}
static void toggle_game_ipv4(void){
    if(!game_ready() || !game_filter(engine.plan.mode))return;
    int on=!game_ipv4();
    if(on && MessageBoxW(mainwin,L"Preferir IPv4 nesta conexão?\n\nFeche o jogo e o inicializador. O filtro atual já restringe o IPv6 público. Quando o mesmo DNS confirmar uma alternativa IPv4 pública, o Brisa poderá omitir esses endereços IPv6 em consultas comuns.\n\nVale para todos os apps que usam o Brisa. Pode gerar consultas extras no mesmo provedor. Os filtros e a rota da X-VPN ficam iguais. A opção desliga ao desconectar ou trocar de DNS. O Brisa solicitará a limpeza do cache DNS do Windows.",TITLE,0x124)!=6)return;
    if(!game_ready() || !game_filter(engine.plan.mode) || !session_matches()){
        say(L"A conexão mudou. Confira a X-VPN antes de tentar de novo.",1);return;
    }
    if(!TryAcquireSRWLockExclusive(&replyLock)){
        say(L"Há consultas em andamento. A preferência não mudou. Tente de novo em instantes.",1);return;
    }
    set_game_ipv4(on);
    flush_cache();
    ReleaseSRWLockExclusive(&replyLock);
    int clear=DnsFlushResolverCache();
    say(!clear?L"Preferência alterada. O Windows não confirmou a limpeza do cache. Use Preparar jogo.":
        on?L"Preferência IPv4 ativada nesta conexão. Use Preparar jogo e abra o inicializador.":
        L"Preferência IPv4 desligada. Reinicie o jogo e o inicializador.",!clear);
    update_controls();
}
static void prepare_game(void){
    if(!game_ready())return;
    if(MessageBoxW(mainwin,L"Preparar a rede para o Marvel Rivals?\n\nFeche o jogo e o inicializador primeiro. O teste limpa o cache DNS do Brisa e solicita a limpeza do cache do Windows. Envia nomes aleatórios sob example.com pelo Windows e testa www.marvelrivals.com no DNS selecionado. Nos modos Jogos com filtros, inclui IPv4 e IPv6. Se houver desvio, o nome de teste do Windows pode chegar a outro DNS.\n\nO Brisa não altera o proxy, a VPN nem as regras do provedor. Continuar?",TITLE,0x124)!=6 || !game_ready())return;
    if(!session_matches()){
        say(L"O DNS do adaptador mudou. Reconecte o Brisa depois de conectar a X-VPN.",1);return;
    }
    zero(&gameTest,sizeof gameTest);zero(&diag,sizeof diag);
    diag.plan=engine.plan;diag.plan.cache=0;
    gameTest.alternate=diag.plan.mode==COMPAT && route(&diag.plan,GAME_SITE)>0;
    pathOnly=0;prepare_path_test();
    diagThread=thread(game_worker,0);gameTest.active=!!diagThread;
    say(diagThread?L"Verificando o DNS antes do jogo...":L"Não foi possível iniciar o teste do jogo.",!diagThread);
    update_controls();
}
static void finish_game_test(void){
    CloseHandle(diagThread);diagThread=0;gameTest.active=0;
    if(!game_ready() || !session_matches()){
        say(L"A conexão mudou durante o teste do jogo. Confira a VPN.",1);update_controls();return;
    }
    if(!diag.path && engine.plan.mode){pathRequired=1;set_paused(1);}
    ProxyStatus s=proxy_status();
    int proxy=s.manual>0 || s.pac>0 || s.machine>0;
    int unknown=s.manual<0 || s.pac<0 || s.machine<0;
    Result *r=&gameTest.site;
    int success=diag.path && !gameTest.alternate && !r->block && !r->code && r->ip[0];
    Str where=diag.path?(engine.plan.mode==GAME_SINGLE?L"Windows e placa confirmados. VPN não verificada":diag.lan?L"Windows e duas placas confirmados":L"Consulta padrão recebida pelo Brisa"):
        diag.failure==3?L"Falha na rede direta do jogo":diag.failure==2?L"Falha na placa da VPN":L"O Windows não confirmou o Brisa";
    Str suggestion=!diag.path?(engine.plan.mode?L"Confira a rede e a rota. Consultas suspensas.":L"Confira a placa escolhida. Com X-VPN, teste Jogos / Compatibilidade."):
        !success?L"Confira o provedor e as regras em Atividade e Diagnóstico de jogos.":
        proxy?L"Confira o proxy do Windows. Com VPN dividida, verifique também a rota do inicializador.":
        L"Reabra o inicializador e o jogo. Se o erro 2100 persistir, confira se ambos usam a mesma rota.";
    Result *v=&gameTest.site6;
    Str check6=!gameTest.test6?L"":v->v4hint?L"\nIPv6 do site    Omitido após confirmar IPv4":
        v->block?L"\nIPv6 do site    Indício de bloqueio DNS":v->code?L"\nIPv6 do site    Falha na consulta":
        !v->ip[0]?L"\nIPv6 do site    Sem endereço":game_global6(v)?L"\nIPv6 do site    Endereço restrito pelo filtro da sessão":L"\nIPv6 do site    Outra faixa";
    W out[930];
    wsprintfW(out,L"Cache do Brisa    Limpo\nCache DNS do Windows    %s\nCaminho DNS    %s\nwww.marvelrivals.com    %s%s\nProxy manual ou script    %s\n\n%s\n\nEste teste não verifica o servidor de autenticação, o IP do jogo ou a comunicação UDP da partida.",
        gameTest.flushed?L"Limpo":L"Limpeza não confirmada",where,
        diag.path?site_result(r,gameTest.alternate):L"Teste omitido",check6,proxy?L"Detectado":unknown?L"Sem dados":L"Não detectado",suggestion);
    say(suggestion,!success);update_controls();
    MessageBoxW(mainwin,out,L"Brisa DNS   /   Preparar jogo",success && !proxy?64:48);
}
