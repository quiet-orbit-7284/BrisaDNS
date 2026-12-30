// Require both the current numeric interface index and its persistent local
// identity. A missing tunnel never causes automatic selection of a LAN.
static int vpn_path(const Endpoint *e,int mode){
    if(!resolver_route(e,mode))return 0;
    if(two_links(mode) || mode==GAME_SINGLE)return 1;
    // Route-table lookups only. No packets are sent to these addresses.
    // Sample both halves of IPv4 to catch partial/full tunnel differences.
    const char *samples[]={"23.0.0.1","93.184.216.34","151.101.1.69","208.80.154.224"};
    Endpoint sample={.port=443,.pin=e->pin,.luid=e->luid};
    for(int i=0;i<COUNT(samples);i++){
        COPY(sample.ip[0],samples[i]);
        if(!route_matches(&sample,0))return 0;
    }
    return 1;
}
static void set_paused(int on){
    if(__atomic_exchange_n(&trafficPaused,on,__ATOMIC_ACQ_REL)!=on)flush_cache();
}
static int protect_plan(Plan *p,int card,int applying){
    p->cache=0;p->mode=options.mode;
    if(card==cardcount && applying && options.mode<VPN_FULL){
        if(options.mode && !loginLaunching &&
            MessageBoxW(mainwin,L"O proxy local é um teste sem filtros e sem alteração do DNS do Windows. Continuar sem proteção exclusiva?",TITLE,0x124)!=6)return 0;
        p->mode=0;
    }
    if(p->mode && p->primary.proto==PLAIN){
        say(L"O modo protegido exige HTTPS ou TLS. Selecione um servidor criptografado.",1);return 0;
    }
    if(p->mode>=VPN_FULL){
        if(p->mode==GAME_SINGLE){
            if(card<0 || card>=cardcount || !cards[card].lan || !cards[card].idx || !cards[card].luid){
                say(L"Selecione o Wi-Fi ou Ethernet em uso. Este modo aceita uma rede com IPv4.",1);return 0;
            }
        }else if(card<0 || card>=cardcount || !cards[card].tunnel || !(cards[card].mask&1)){
            if(two_links(p->mode)){
                say(L"Sem placa virtual? Em Proteção, escolha Jogos / X-VPN sem placa virtual.",1);return 0;
            }
            say(L"Conecte a X-VPN, atualize e selecione o adaptador virtual IPv4 na tela Conexão.",1);return 0;
        }
        if(two_links(p->mode) && applying){
            lanChosen=selected_lan();
            if(lanChosen<0 || lanChosen>=cardcount || !cards[lanChosen].lan ||
               cards[card].luid==cards[lanChosen].luid || !cards[lanChosen].idx || !cards[card].idx){
                say(L"Em Conexão, selecione o Wi-Fi ou Ethernet usado pelo jogo na segunda lista.",1);return 0;
            }
        }
        p->primary.systemRoute=p->mode==GAME_SINGLE;
        p->primary.pin=cards[card].idx;p->primary.luid=cards[card].luid;
        if(!vpn_path(&p->primary,p->mode)){
            say(p->mode==GAME_SINGLE?L"A rede escolhida não tem rota para os IPs do DNS. Confira o Wi-Fi ou Ethernet.":two_links(p->mode)?L"O DNS precisa sair pela X-VPN. Mantenha o Brisa no túnel e confira os IPs IPv4.":L"Rota da X-VPN não confirmada. Confira o túnel completo e os IPs IPv4 do DNS.",1);return 0;
        }
    }
    set_paused(0);return 1;
}
static int session_matches(void){
    Backup b;W value[1024];
    int count=two_links(engine.plan.mode)?2:1;
    if(!guard || original(&b)!=count)return 0;
    for(int i=0;i<count;i++){
        int k=i?lanChosen:chosen;
        const Snapshot *net=b.net+i;
        if(k<0 || k>=cardcount || !same_path(cards[k].guid,net->guid) || net->mask!=cards[k].mask)return 0;
        if(count==2 || engine.plan.mode==GAME_SINGLE){
            u64 luid=0;
            if(ConvertInterfaceIndexToLuid(cards[k].idx,&luid) || luid!=cards[k].luid)return 0;
        }
        for(int f=0;f<2;f++)if(net->mask&(1u<<f)){
            if(!readstatic(net,f,value) || !weq(value,loopip(f)))return 0;
        }
    }
    return engine.plan.mode<VPN_FULL || vpn_path(&engine.plan.primary,engine.plan.mode);
}
// A route or link may disappear while X-VPN reconnects. Only retest the
// already configured pair. No new settings or elevation from this timer.
typedef struct {u64 next,again;int consecutive;} RouteWatch;
static RouteWatch watch;
static int probe_due(RouteWatch *w,u64 tick,int valid){
    if(!valid){w->consecutive=0;return 0;}
    if(w->consecutive<2)w->consecutive++;
    if(w->consecutive<2 || tick<w->again)return 0;
    w->again=tick+15000;w->consecutive=0;
    return 1;
}
static void start_path_test(void);
static void monitor_session(void){
    if(state!=ONLINE || !engine.plan.mode || leaving || !guard){
        watch=(RouteWatch){0};return;
    }
    u64 t=now();
    if(t<watch.next)return;
    watch.next=t+1500;
    if(is_paused()){
        if(engine.plan.mode>=VPN_FULL && pathRequired && !diagThread && !retryingPath &&
           !changeDNS.active && WaitForSingleObject(guard,0)==258 && probe_due(&watch,t,session_matches())){
            start_path_test();
        }
        return;
    }
    watch.again=0;watch.consecutive=0;
    if(session_matches())return;
    set_paused(1);pathRequired=1;
    say(engine.plan.mode==GAME_SINGLE?L"Rede ou DNS mudou. Consultas suspensas até confirmar a placa e o DNS.":engine.plan.mode>=VPN_FULL?
        L"Rota ou DNS mudou. Consultas suspensas até a VPN e as placas serem confirmadas.":
        L"DNS alterado. Consultas suspensas. Use Proteção e Retestar rota.",1);
    update_controls();
}
static int stats_changed(void){
    static U prev;U total;
    AcquireSRWLockExclusive(&statslock);total=stats.count;ReleaseSRWLockExclusive(&statslock);
    if(total==prev)return 0;
    prev=total;return 1;
}
typedef struct {struct Rec *next;W *name;u16 type,dataLen;U flags,ttl,reserved;byte a[4];} ARecord;
_Static_assert(offsetof(ARecord,a)==32,"DNS_RECORDW ABI");
typedef struct {U version;Str name;u16 type;u64 options;H servers;U index;H callback,ctx;} QueryRequest;
typedef struct {U version,status;u64 options;H records,reserved;} QueryResult;
_Static_assert(sizeof(QueryRequest)==64 && offsetof(QueryRequest,index)==40 && sizeof(QueryResult)==32,"DnsQueryEx ABI");
static struct {Plan plan;int path,signedOK,bogus,cd;U vpn,lan;int failure;} diag;
static int check_path_on(U index){
    U nonce=0;
    if(BCryptGenRandom(0,(byte*)&nonce,4,2) || !nonce)return 0;
    char host[64];W fqdn[66];canary_name(host,nonce);
    int n=len(host);host[n]='.';host[n+1]=0;wide(fqdn,66,host);
    __atomic_store_n(&canarySeen,0,__ATOMIC_RELEASE);
    __atomic_store_n(&canaryId,nonce,__ATOMIC_RELEASE);
    void *list=0;int found=0;
    // DNS_QUERY_BYPASS_CACHE | DNS_QUERY_NO_HOSTS_FILE | DNS_QUERY_WIRE_ONLY | DNS_QUERY_TREAT_AS_FQDN
    int rc;
    if(index){
        QueryRequest q={.version=1,.name=fqdn,.type=1,.options=0x1148,.index=index};
        QueryResult r={.version=1};
        rc=DnsQueryEx(&q,&r,0);
        if(!rc)rc=r.status;
        list=r.records;
    }else rc=DnsQuery_W(fqdn,1,0x1148,0,&list,0);
    if(!rc)for(ARecord *v=list;v;v=(ARecord*)v->next){
        if(v->type==1 && v->dataLen==4 && v->a[0]==192 && !v->a[1] && v->a[2]==2 && v->a[3]==42)found=1;
    }
    if(list)DnsFree(list,1);
    __atomic_store_n(&canaryId,0,__ATOMIC_RELEASE);
    return found && __atomic_load_n(&canarySeen,__ATOMIC_ACQUIRE)==nonce;
}
static void prepare_path_test(void){
    diag.vpn=diag.lan=0;diag.failure=0;
    if(engine.plan.mode==GAME_SINGLE)diag.lan=cards[chosen].idx;
    else if(two_links(engine.plan.mode)){
        diag.vpn=cards[chosen].idx;diag.lan=cards[lanChosen].idx;
    }
}
static int check_path(void){
    diag.failure=0;
    if(!check_path_on(0))diag.failure=1;
    else if(diag.vpn && !check_path_on(diag.vpn))diag.failure=2;
    else if(diag.lan && !check_path_on(diag.lan))diag.failure=3;
    return !diag.failure;
}
static Str path_message(void){
    return diag.failure==2?L"DNS da interface virtual não confirmado. Sessão suspensa. Confira a X-VPN.":
           diag.failure==3?L"DNS da rede direta não confirmado. Confira o adaptador e reteste em Proteção.":
           L"Windows não confirmado. Consultas suspensas. Abra Proteção para retestar.";
}
static U path_worker(void *unused){
    (void)unused;diag.path=check_path();return 0;
}
// The adapter can be visible before Windows has propagated the new DNS.
static int defer_login_check(void){
    if(state!=ONLINE || !firstPath || !pathRequired || !loginLaunching ||
       !pathRetryUntil || now()>=pathRetryUntil || leaving || !guard)return 0;
    retryingPath=1;pathRetryAt=now()+2000;
    say(L"Aguardando a confirmação do DNS pelo Windows. Consultas continuam suspensas.",0);
    return 1;
}
static void start_path_test(void){
    if(state!=ONLINE || !engine.plan.mode || diagThread || !pathRequired || leaving)return;
    pathOnly=1;diag.path=0;prepare_path_test();
    if(session_matches())diagThread=thread(path_worker,0);
    if(!diagThread){
        pathOnly=0;
        if(defer_login_check()){update_controls();return;}
        loginLaunching=loginPending=0;
    }
    say(diagThread?L"Verificando se o Windows consulta o Brisa...":L"Rota ou DNS indisponível. Verifique a conexão e use Proteção para retestar.",!diagThread);
    update_controls();
}
static void finish_path_test(void){
    CloseHandle(diagThread);diagThread=0;pathOnly=0;
    if(state!=ONLINE)return;
    if(diag.path && guard && WaitForSingleObject(guard,0)==258 && session_matches()){
        retryingPath=0;pathRetryUntil=pathRetryAt=0;
        int resumed=!firstPath;
        pathRequired=0;set_paused(0);
        if(resumed)DnsFlushResolverCache();
        say(engine.plan.mode==GAME_SINGLE?L"DNS confirmado no Windows e na placa. Confira a conexão no app da X-VPN.":diag.lan?L"DNS confirmado no Windows, na VPN e na rede direta. Agora abra o jogo.":L"Consulta de teste do Windows recebida pelo Brisa. Confira também o navegador.",0);
        if(firstPath){firstPath=0;connected();}
    }else{
        if(defer_login_check()){update_controls();return;}
        retryingPath=0;say(path_message(),1);
        loginLaunching=loginPending=0;
    }
    update_controls();
}
static U diagnostic_worker(void *ignored){
    (void)ignored;diag.path=check_path();
    byte q[320],a[MAXMSG];Result r;
    for(int i=0;i<3 && !is_paused();i++){
        int n=makequery(q,i?"dnssec-failed.org":"cloudflare.com",1,0x2914+i);
        q[3]=i==2?0x10:0x20;q[11]=1;
        byte opt[]={0,0,41,4,208,0,0,128,0,0,0};bytes(q+n,opt,11);n+=11;
        int m=resolve(&diag.plan,q,n,a,1,&r);
        if(m<12 || r.block || r.code<0)continue;
        if(!i){diag.signedOK=r.code==0 && *r.ip && (a[3]&32);}
        if(i==1)diag.bogus=r.code==2;
        if(i==2)diag.cd=r.code==0 && *r.ip && !(a[3]&32);
    }
    return 0;
}
static void begin_diagnostic(void){
    if(state!=ONLINE || !engine.plan.mode || diagThread || !session_matches() || is_paused()){
        say(L"Conecte no modo exclusivo ou X-VPN com a rota ativa para verificar.",1);return;
    }
    if(MessageBoxW(mainwin,L"O teste envia ao Windows nomes aleatórios sob example.com. Se houver desvio ele poderá chegar a outro DNS. O servidor escolhido receberá consultas a cloudflare.com e dnssec-failed.org.\n\nContinuar?",TITLE,0x124)!=6)return;
    pathOnly=0;zero(&diag,sizeof diag);diag.plan.primary=engine.plan.primary;diag.plan.mode=engine.plan.mode;prepare_path_test();
    diagThread=thread(diagnostic_worker,0);
    say(diagThread?L"Verificando o caminho do Windows e o comportamento DNSSEC...":L"Não foi possível iniciar o teste.",!diagThread);
    update_controls();
}
static void finish_diagnostic(void){
    CloseHandle(diagThread);diagThread=0;update_controls();
    if(state!=ONLINE || is_paused() || !session_matches()){say(L"Sessão alterada. Diagnóstico descartado.",1);return;}
    if(!diag.path){pathRequired=1;set_paused(1);update_controls();}
    int sec=diag.signedOK && diag.bogus && diag.cd;
    W report[850];
    wsprintfW(report,L"Windows → Brisa    %s\nRota do servidor    %s\n\nDNSSEC do provedor    %s\nDomínio assinado com AD    %s\nAssinatura inválida com SERVFAIL    %s\nResposta com validação desativada (CD)    %s\n\nO teste cobre estas consultas. Navegadores, outros apps e a VPN podem usar DNS próprio. Confira também o IP público e os resolvedores em dnscheck.tools.",
        diag.path?(diag.plan.mode==GAME_SINGLE?L"Windows e placa confirmados":diag.lan?L"Windows e duas interfaces confirmados":L"Confirmado para uma consulta"):diag.failure==3?L"Falha na rede direta":diag.failure==2?L"Falha na interface virtual":L"Não confirmado",
        diag.plan.mode==GAME_SINGLE?L"Rede selecionada. Túnel não verificado":diag.plan.mode>=VPN_FULL?L"Interface virtual selecionada":L"Definida pelo Windows",
        sec?L"Comportamento compatível":L"Inconclusivo",
        diag.signedOK?L"Sim":L"Não",diag.bogus?L"Sim":L"Não",diag.cd?L"Sim":L"Não");
    if(edgeEnabled){
        int n=0;while(report[n])n++;
        wcopy(report+n,COUNT(report)-n,L"\n\nA exceção para o Edge está ativa. Este teste não verifica o navegador. Se o Edge não abrir sites, confira o endereço do DNS seguro e procure o nome desse servidor em Atividade. O provedor ou a VPN também podem bloqueá-lo.");
    }
    say(!diag.path?path_message():sec?L"Consulta do Windows recebida. Testes DNSSEC compatíveis.":L"Consulta recebida. Resultado DNSSEC inconclusivo.",!diag.path || !sec);
    MessageBoxW(mainwin,report,L"Brisa DNS   /   Diagnóstico",diag.path && sec?64:48);
}
