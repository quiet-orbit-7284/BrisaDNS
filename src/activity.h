static int displayed=0,stickEnd=1,loadingRows;
static U displayRev=(U)-1;
static u64 firstSerial;
static const W *country_label(int country){
    static const W *const labels[]={L"Sem dados",L"Estados Unidos",L"Brasil",L"França",L"Alemanha",L"Reino Unido",L"China",L"Coreia do Sul",L"Japão",L"Canadá",L"Israel",L"Países Baixos",L"Rússia",L"Índia",L"Suécia",L"Irlanda",L"Espanha",L"Dinamarca",L"Polônia",L"Suíça",L"Austrália",L"Singapura"};
    return country>=0 && country<COUNT(labels)?labels[country]:labels[0];
}
static Str status_text(const Result *r){
    if(r->block==LOCAL_BLOCK)return L"Regra local";
    if(r->block==DNS_BLOCK)return L"Bloq. DNS";
    if(r->block==LIKELY_BLOCK)return L"Provável";
    if(r->v4hint)return L"Pref. IPv4";
    return rcode(r->code);
}
static void type_text(W *out,int type){
    Str s=type==1?L"A":type==28?L"AAAA":type==65?L"HTTPS":type==5?L"CNAME":type==12?L"PTR":type==15?L"MX":type==16?L"TXT":type==33?L"SRV":0;
    if(s)wcopy(out,16,s);else wsprintfW(out,L"%d",type);
}
static void dest_text(W *d,const Result *r){
    if(r->cached)wcopy(d,40,L"Cache");
    else if(r->dest>0)wide(d,40,presets[r->dest-1].key);
    else wcopy(d,40,r->dest<0?L"Local":protocol(r->proto));
}
static int entry_for(int row,Entry *out){
    if(row<0 || row>=displayed)return 0;
    int found=0;
    AcquireSRWLockExclusive(&statslock);
    if(stats.saved){
        u64 serial=firstSerial+(u64)row,oldest=stats.next-stats.saved+1;
        if(serial>=oldest && serial<=stats.next){
            *out=stats.ring[logindex(&stats,(int)(serial-oldest))];found=1;
        }
    }
    ReleaseSRWLockExclusive(&statslock);
    return found;
}
static void cell_text(DisplayInfo *info){
    LVItem *it=&info->item;
    if(!(it->mask&1) || !it->text || it->cap<=0)return;
    it->text[0]=0;
    Entry e;if(!entry_for(it->item,&e))return;
    Result *r=&e.r;W text[320]={0};
    switch(it->sub){
        case 0:wsprintfW(text,L"%02u:%02u:%02u",e.when.hour,e.when.min,e.when.sec);break;
        case 1:wide(text,320,r->name);break;
        case 2:wcopy(text,320,status_text(r));break;
        case 3:wide(text,320,owners[e.owner].name);break;
        case 4:wide(text,320,countries[owners[e.owner].country].iso);break;
        case 5:wide(text,320,e.geo[0]?e.geo:"--");break;
        case 6:wide(text,320,r->ip);break;
        case 7:type_text(text,r->type);break;
        case 8:dest_text(text,r);break;
        case 9:wsprintfW(text,L"%d",r->ms);break;
    }
    wcopy(it->text,it->cap,text);
}
static void init_list(void){
    create_control(HIST,3,L"SysListView32",L"",0x100d,260,207,764,365,7);
    H list=ctrl[HIST];
    SendMessageW(list,0x2005,1,0);
    SendMessageW(list,0x1036,0,0x10020);
    Str headers[]={L"Hora",L"Domínio",L"Resposta",L"Empresa",L"Ref.",L"IP país",L"IP de resposta",L"Tipo",L"Via",L"ms"};
    int widths[]={75,195,101,119,54,77,190,70,101,65};
    for(int i=0;i<COUNT(headers);i++){
        LVColumn c={.mask=14,.width=px(widths[i]),.text=(W*)headers[i],.sub=i};
        SendMessageW(list,0x1061,i,(I)&c);
    }
}
static int selected_row(void){return (int)SendMessageW(ctrl[HIST],0x100c,(Q)-1,2);}
static void history(void){
    H list=ctrl[HIST];
    AcquireSRWLockExclusive(&statslock);
    int count=stats.saved;U rev=stats.revision;
    u64 serial=stats.next-stats.saved+1;
    ReleaseSRWLockExclusive(&statslock);
    if(rev==displayRev)return;
    loadingRows=1;
    int chosenRow=selected_row(),top=(int)SendMessageW(list,0x1027,0,0),shown=(int)SendMessageW(list,0x1028,0,0);
    int follow=stickEnd && chosenRow<0 && (!displayed || top+shown+1>=displayed);
    u64 old=firstSerial;
    firstSerial=serial;displayed=count;displayRev=rev;
    SendMessageW(list,0x102f,count,2);
    if(chosenRow>=0 && old!=serial){
        LVItem mark={.maskstate=3};
        SendMessageW(list,0x102b,(Q)-1,(I)&mark);
        if(old+chosenRow>=serial && old+chosenRow<serial+(u64)count){
            mark.state=3;SendMessageW(list,0x102b,old+chosenRow-serial,(I)&mark);
        }
    }
    if(follow && count)SendMessageW(list,0x1013,count-1,0);
    InvalidateRect(list,0,0);loadingRows=0;
    Rect caption=rect(236,141,660,39);InvalidateRect(mainwin,&caption,0);
}
static void details(int iponly){
    Entry e;
    if(!entry_for(selected_row(),&e)){say(L"Selecione uma consulta na lista.",1);return;}
    Result *r=&e.r;
    W domainW[256],ip[64],company[40],geo[4],via[40],type[16],text[1000];
    wide(domainW,256,r->name);wide(ip,64,r->ip);wide(company,40,owners[e.owner].name);
    wide(geo,4,e.geo[0]?e.geo:"--");dest_text(via,r);type_text(type,r->type);
    if(!iponly){
        W ede[44]={0};
        if(r->ede)wsprintfW(ede,L"  (EDE %d)",r->ede);
        else if(r->sign==NEXT_PAGE)wcopy(ede,44,L"  (página de bloqueio do NextDNS)");
        else if(r->sign==EMPTY_NEGATIVE)wcopy(ede,44,L"  (negativa vazia do Control D)");
        else if(r->sign==KNOWN_PAGE)wcopy(ede,44,L"  (IP marcado nesta sessão)");
        else if(r->sign==NULL_IP)wcopy(ede,44,L"  (endereço nulo)");
        wsprintfW(text,L"%s\n%02u/%02u/%04u   %02u:%02u:%02u    ·    %s    ·    %d ms\n\nOrigem da consulta    Este computador\nVia    %s%s\nResultado    %s%s\nResposta DNS    %s\nPrimeiro IP    %s\nPaís estimado do IP    %s\n\nEmpresa associada    %s\nPaís de referência    %s\n\nO país da empresa é uma estimativa por domínio. Para localizar um IP público, use País do IP.",
            domainW,e.when.day,e.when.month,e.when.year,e.when.hour,e.when.min,e.when.sec,type,r->ms,via,r->backup?L"  (reserva)":L"",
            status_text(r),ede,rcode(r->code),*ip?ip:L"—",geo,company,country_label(owners[e.owner].country));
        MessageBoxW(mainwin,text,L"Detalhes da consulta",64);return;
    }
    if(geoThread){say(L"Aguarde a localização do IP anterior.",0);return;}
    if(!public_ip(r->ip) || r->block){say(L"Sem IP público disponível. Domínios bloqueados não são consultados de novo.",1);return;}
    if(e.geo[0]){wsprintfW(text,L"País estimado de %s   ·   %s",ip,geo);say(text,0);return;}
    wsprintfW(text,L"Enviar o IP %s a api.country.is para estimar o país?\n\nO serviço recebe o IP escolhido e vê o seu IP de saída. O Brisa não envia o domínio nem a lista de consultas. O resultado pode indicar um servidor de distribuição de conteúdo.",ip);
    if(MessageBoxW(mainwin,text,L"Localizar o IP de resposta",0x124)!=6)return;
    Entry currentRow;if(!entry_for(selected_row(),&currentRow)||currentRow.serial!=e.serial)return;
    zero(&lookup,sizeof lookup);COPY(lookup.ip,r->ip);lookup.epoch=stats.epoch;
    geoThread=thread(lookup_worker,&lookup);
    say(geoThread?L"Consultando o país do IP selecionado...":L"Falha ao iniciar a consulta.",!geoThread);
}
static void egress_country(void){
    if(geoThread){say(L"Aguarde a verificação de país em andamento.",0);return;}
    if(MessageBoxW(mainwin,L"Verificar o país estimado da sua saída atual para a internet?\n\nO serviço api.country.is verá seu IP público. Nenhum domínio do histórico será enviado. Uma VPN ou uma rota específica do DNS pode mudar o resultado.",L"País de saída",0x124)!=6)return;
    zero(&lookup,sizeof lookup);lookup.self=1;lookup.epoch=stats.epoch;
    geoThread=thread(lookup_worker,&lookup);
    say(geoThread?L"Consultando o país da saída atual...":L"Falha ao iniciar a consulta.",!geoThread);
}
static void geo_finished(void){
    CloseHandle(geoThread);geoThread=0;
    if(lookup.epoch!=stats.epoch){zero(&lookup,sizeof lookup);return;}
    if(!lookup.out[0])say(L"País indisponível. Confira se o DNS permite api.country.is.",1);
    else if(lookup.self){
        W cc[4],msg[480];wide(cc,4,lookup.out);
        Str country=cc;
        for(int i=1;i<NATIONS;i++)if(same(lookup.out,countries[i].iso))country=country_label(i);
        wsprintfW(msg,L"País de saída estimado agora    %s  (%s)\n\nO Brisa recebe as consultas deste PC. Esta estimativa usa o IP público visto pelo serviço Country.is. A rota até o provedor DNS pode ser diferente.",country,cc);
        MessageBoxW(mainwin,msg,L"País de saída",64);
        wsprintfW(msg,L"Última verificação de saída   ·   %s   ·   Dados de Country.is",cc);say(msg,0);
    }
    else{
        AcquireSRWLockExclusive(&statslock);
        for(int i=0;i<stats.saved;i++){
            Entry *e=&stats.ring[logindex(&stats,i)];
            if(!e->r.block && same(e->r.ip,lookup.ip))COPY(e->geo,lookup.out);
        }
        stats.revision++;ReleaseSRWLockExclusive(&statslock);
        W msg[180],ip[64],cc[4];wide(ip,64,lookup.ip);wide(cc,4,lookup.out);
        wsprintfW(msg,L"País estimado de %s   ·   %s   ·   Dados de Country.is",ip,cc);say(msg,0);
    }
    zero(&lookup,sizeof lookup);
}

static void mark_page(void){
    Entry e;
    if(state!=ONLINE || changeDNS.active || !entry_for(selected_row(),&e) || page_slot(&e.r)<0){
        say(L"Selecione uma resposta A ou AAAA com o IP da página de bloqueio do Control D ou NextDNS.",1);return;
    }
    W ip[64],msg[560];wide(ip,64,e.r.ip);
    wsprintfW(msg,L"Você confirmou no painel do provedor que %s é o IP da página de bloqueio?\n\nRespostas futuras com esse primeiro IP contarão como prováveis até mudar o DNS ou zerar a sessão. Um IP compartilhado pode gerar falsos positivos. Isso só muda o ranking e a identificação na atividade.",ip);
    if(MessageBoxW(mainwin,msg,TITLE,0x124)!=6)return;
    Entry cur;
    if(state!=ONLINE || changeDNS.active || !entry_for(selected_row(),&cur) || cur.serial!=e.serial){
        say(L"A consulta mudou. Selecione novamente.",1);return;
    }
    AcquireSRWLockExclusive(&statslock);
    COPY(stats.pageIP[page_slot(&e.r)],e.r.ip);
    ReleaseSRWLockExclusive(&statslock);
    say(L"IP marcado para esta sessão. Para remover, use Rankings e Zerar sessão.",0);
}
