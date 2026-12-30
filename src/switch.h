// A candidate is never visible to the listeners until it passes a direct
// query and all previous replies have left the shared section.
static void switch_notice(Str msg,int problem){
    say(msg,problem);
    if(!IsWindowVisible(mainwin))tray_notice(TITLE,msg,problem);
}
static void select_endpoint(const Service *s){
    sel(PROFILE,s->preset);fill_address(URL,s->url);SetWindowTextW(ctrl[IPS],s->ips);
    reset_test();sync_active();
    if(activeService>=0)quickOffset=activeService/QUICK_COUNT*QUICK_COUNT;
}
static int valid_candidate(const Plan *p){
    if(p->mode && p->primary.proto==PLAIN)return 0;
    if(p->mode>=VPN_FULL && !vpn_path(&p->primary,p->mode))return 0;
    return 1;
}
static U test_change(void *unused){
    (void)unused;
    byte q[320],a[MAXMSG];Result r;
    int n=makequery(q,"example.com",1,0x4b72);
    int m=resolve(&changeDNS.candidate,q,n,a,1,&r);
    changeDNS.ok=m>0 && r.code==0 && !r.block && *r.ip && !r.cached;
    changeDNS.ms=r.ms;return 0;
}
static int session_ready(void){
    return state==ONLINE && !leaving && !is_paused() && !pathRequired && !diagThread &&
        !__atomic_load_n(&engine.broken,__ATOMIC_ACQUIRE) &&
        (localOnly || (guard && WaitForSingleObject(guard,0)==258 && (!engine.plan.mode || session_matches())));
}
static void use_service(int index){
    if(index<0 || index>=(int)book.count || !can_change())return;
    const Service *s=book.rows+index;
    sync_active();
    if(index==activeService){switch_notice(L"Este já é o serviço principal.",0);return;}
    Plan *p=&changeDNS.candidate;
    p->count=0;p->cache=0;p->mode=state==ONLINE?engine.plan.mode:(int)options.mode;
    if(!service_endpoint(s,&p->primary)){switch_notice(L"Endereço inválido. Confira o serviço em Meus DNS.",1);return;}
    if(p->mode && p->primary.proto==PLAIN){
        switch_notice(L"Troca recusada. A proteção exige um serviço com HTTPS ou TLS.",1);return;
    }
    if(state==IDLE){
        select_endpoint(s);
        int ok=savepref();update_controls();
        W message[160];wsprintfW(message,L"%s selecionado. Clique em Conectar para ativar.",s->name);
        switch_notice(ok?message:L"Selecionado só nesta sessão. Não foi possível salvar a preferência.",!ok);return;
    }
    if(p->mode>=VPN_FULL){
        p->primary.systemRoute=engine.plan.primary.systemRoute;
        p->primary.pin=engine.plan.primary.pin;p->primary.luid=engine.plan.primary.luid;
    }
    if(!session_ready() || !valid_candidate(p)){
        switch_notice(L"Troca cancelada. Confira a rota do DNS e o adaptador selecionado.",1);return;
    }
    if(p->primary.proto==PLAIN && engine.plan.primary.proto!=PLAIN){
        if(MessageBoxW(mainwin,L"Este serviço envia consultas sem criptografia. Continuar?",TITLE,0x124)!=6 || !session_ready())return;
    }
    changeDNS.item=*s;changeDNS.ok=0;changeDNS.deadline=0;
    changeDNS.thread=thread(test_change,0);
    if(!changeDNS.thread){switch_notice(L"Falha ao iniciar o teste. O DNS anterior foi mantido.",1);return;}
    changeDNS.active=1;
    W message[200];wsprintfW(message,L"Testando %s. O DNS atual continua atendendo.",s->name);
    say(message,0);update_controls();
}
static void release_switch(void){
    __atomic_store_n(&switchingGate,0,__ATOMIC_RELEASE);
    changeDNS.active=0;
}
static void cancel_switch(Str reason){
    release_switch();update_controls();
    if(state==ONLINE && !is_paused())switch_notice(reason,1);
}
static void change_tick(void){
    if(!changeDNS.active)return;
    if(changeDNS.thread){
        if(WaitForSingleObject(changeDNS.thread,0)!=0)return;
        CloseHandle(changeDNS.thread);changeDNS.thread=0;
        if(!changeDNS.ok){
            cancel_switch(L"O novo DNS não passou no teste de example.com. O anterior foi mantido.");return;
        }
    }
    if(!session_ready() || !valid_candidate(&changeDNS.candidate)){
        cancel_switch(L"A conexão ou a rota mudou durante o teste. Troca cancelada.");return;
    }
    if(!TryAcquireSRWLockExclusive(&replyLock)){
        if(!changeDNS.deadline){
            changeDNS.deadline=now()+1400;
            __atomic_store_n(&switchingGate,1,__ATOMIC_RELEASE);
        }else if(now()>=changeDNS.deadline)cancel_switch(L"Consultas antigas ainda em andamento. O DNS foi mantido. Tente novamente.");
        return;
    }
    set_game_ipv4(0);
    engine.plan.primary=changeDNS.candidate.primary;
    flush_cache();session_reset();
    ReleaseSRWLockExclusive(&replyLock);release_switch();
    int cleared=localOnly || DnsFlushResolverCache();
    select_endpoint(&changeDNS.item);
    wide(selectedHost,COUNT(selectedHost),engine.plan.primary.host);
    latency=changeDNS.ms;
    int saved=savepref();remember_attempt();last=attempt;
    int resumed=!loginEnabled || store_last();
    if(!resumed){
        if(!putval(HKCU,LAST_VALUE,0,0,0)){change_registration(0);loginEnabled=0;}
    }
    update_controls();
    W message[200];wsprintfW(message,L"%s agora é o principal. Teste em %d ms. Nova sessão de estatísticas.",changeDNS.item.name,latency);
    if(!resumed)switch_notice(L"DNS alterado. Falha ao atualizar o perfil do login. Confira a inicialização.",1);
    else if(!saved)switch_notice(L"DNS alterado. Não foi possível salvar a preferência de abertura.",1);
    else if(!cleared)switch_notice(L"DNS alterado. O Windows não confirmou a limpeza do cache do sistema.",1);
    else switch_notice(message,0);
}
static void menu_services(H menu){
    sync_active();
    if(!book.count)return;
    AppendMenuW(menu,0x800,0,0);
    AppendMenuW(menu,1,0,changeDNS.active?L"Testando serviço...":state==ONLINE?L"Trocar DNS principal":L"Selecionar para conectar");
    for(U i=0;i<book.count;i++){
        int active=(int)i==activeService;
        AppendMenuW(menu,(active?8:0)|((!can_change() || active)?1:0),MENU_BASE+i,book.rows[i].name);
    }
    AppendMenuW(menu,0x800,0,0);
}
