static void display_service(int row){
    if(row<0 || row>=(int)book.count)row=-1;
    editing=row;SendMessageW(ctrl[SAVEDLIST],0x186,(Q)row,0);
    Service empty={.preset=CUSTOM_PRESET};
    const Service *s=row<0?&empty:book.rows+row;
    sel(SVTEMPLATE,s->preset);
    SetWindowTextW(ctrl[SVNAME],s->name);fill_address(SVURL,s->url);SetWindowTextW(ctrl[SVIPS],s->ips);
}
static void list_services(int row){
    SendMessageW(ctrl[SAVEDLIST],0x184,0,0);
    for(U i=0;i<book.count;i++)SendMessageW(ctrl[SAVEDLIST],0x180,0,(I)book.rows[i].name);
    display_service(row);
}
static void nextdns_name(void){
    W name[33]=L"NextDNS";
    for(int n=2;n<=SERVICE_LIMIT+2;n++){
        int used=0;
        for(int i=0;i<(int)book.count;i++)
            if(i!=editing && same_label(name,book.rows[i].name)){used=1;break;}
        if(!used)break;
        wsprintfW(name,L"NextDNS %d",n);
    }
    SetWindowTextW(ctrl[SVNAME],name);
}
static void service_template(void){
    int k=current(SVTEMPLATE);if(k<0 || k>=COUNT(presets))return;
    W b[256];wide(b,256,presets[k].url);fill_address(SVURL,b);
    wide(b,256,presets[k].ips);SetWindowTextW(ctrl[SVIPS],b);
    update_controls();
    if(k==NEXTDNS_PRESET){
        W name[33];GetWindowTextW(ctrl[SVNAME],name,33);
        if(!name[0])nextdns_name();
        fill_address(SVURL,L"");SetFocus(ctrl[SVURL]);say(nextdns_help(),0);
    }else if(k==10)say(L"Substitua SEU-ID pelo identificador do seu perfil antes de salvar.",0);
    else if(k==CD_OPEN_PRESET)say(L"Control D p0 não filtra. Use p2 para anúncios e rastreadores ou informe o ID do perfil.",0);
    else if(k==CD_ADS_PRESET){
        W name[33];GetWindowTextW(ctrl[SVNAME],name,33);
        if(!name[0])SetWindowTextW(ctrl[SVNAME],L"Control D p2");
        say(L"Filtro público de anúncios e rastreadores. Para usar suas regras, escolha ID do perfil.",0);
    }
    else if(k==11)say(L"DNS sem criptografia só pode ser usado em Compatibilidade ou no proxy local.",1);
    else say(L"Confira o nome e os dados do serviço antes de salvar.",0);
}
static void new_nextdns(void){
    if(bookLocked || changeDNS.active)return;
    if(book.count>=SERVICE_LIMIT){say(L"Exclua um atalho para incluir um perfil NextDNS.",1);return;}
    display_service(-1);sel(SVTEMPLATE,NEXTDNS_PRESET);
    goto_page(7);service_template();
}
static void copy_active_service(void){
    sync_active();
    if(activeService>=0)display_service(activeService);
    else{
        if(!getpref()){device_error(URL);return;}
        display_service(-1);sel(SVTEMPLATE,prefs.idx);
        if(prefs.idx==NEXTDNS_PRESET)nextdns_name();
        fill_address(SVURL,prefs.url);SetWindowTextW(ctrl[SVIPS],prefs.ips);
    }
    goto_page(7);
    say(activeService<0?L"Dê um nome ao serviço e salve para criar um atalho.":L"Este serviço já está na lista. Você pode alterar o nome.",0);
    SetFocus(ctrl[current(SVTEMPLATE)==NEXTDNS_PRESET?SVURL:SVNAME]);
}
static int service_fields(Service *s){
    zero(s,sizeof *s);s->preset=current(SVTEMPLATE);
    GetWindowTextW(ctrl[SVNAME],s->name,33);
    GetWindowTextW(ctrl[SVIPS],s->ips,150);
    return read_address(SVURL,s->url);
}
static int saved_unchanged(void){
    if(editing<0 || editing>=(int)book.count)return 0;
    Service fields;if(!service_fields(&fields))return 0;
    const Service *s=book.rows+editing;
    return weq(fields.name,s->name) && weq(fields.url,s->url) && weq(fields.ips,s->ips);
}
static void change_list(int removing){
    if(bookLocked || changeDNS.active)return;
    ServiceList next=book;int target=0;
    if(removing){
        if(editing<0 || editing>=(int)book.count)return;
        W prompt[290];wsprintfW(prompt,L"Excluir o atalho “%s”? A seleção atual e a última conexão de login serão mantidas.",book.rows[editing].name);
        if(MessageBoxW(mainwin,prompt,TITLE,0x124)!=6)return;
        if(!remove_service(&next,editing))return;
        target=MIN(editing,(int)next.count-1);
    }else{
        Service s;Endpoint e;if(!service_fields(&s)){device_error(SVURL);return;}
        if(s.preset==NEXTDNS_PRESET){
            if(!nextdns_url(s.url)){say(nextdns_help(),1);SetFocus(ctrl[SVURL]);return;}
            if(!s.ips[0])wide(s.ips,150,presets[NEXTDNS_PRESET].ips);
        }
        if(!valid_label(s.name)){say(L"Use um nome com até 32 caracteres, sem & nem espaços nas pontas.",1);return;}
        if(!service_endpoint(&s,&e)){say(L"Confira endereço, ID e IPs. Use um nome TLS válido ou um IP para udp://.",1);return;}
        if(editing<0 && book.count>=SERVICE_LIMIT){say(L"Limite de 24 serviços. Exclua um atalho para adicionar outro.",1);return;}
        if(!place_service(&next,editing,&s)){say(L"Este nome ou conjunto de endereço e IPs já está na lista.",1);return;}
    }
    if(!store_book(&next)){say(L"Não foi possível gravar a lista. Os atalhos anteriores foram mantidos.",1);return;}
    quickOffset=0;list_services(target);update_controls();
    say(removing?L"Atalho removido. A conexão foi mantida.":L"Salvo no primeiro atalho. Clique em Usar agora para torná-lo principal.",0);
}
static void setup_services(int hasPrefs){
    init_book(hasPrefs);
    btn(MYDNS,PAGE_ALL,L"Meus DNS",14,157,176,43);
    for(int i=0;i<QUICK_COUNT;i++)btn(QUICK1+i,0,L"",236+193*i,362,181,65);
    btn(MOREQUICK,0,L"Mais serviços",1009,372,39,45);
    btn(SVFROM,1,L"Salvar em Meus DNS",760,146,262,39);
    btn(SVNEXT,7,L"+ NextDNS",521,22,138,39);
    btn(SVNEW,7,L"+ Novo DNS",671,22,147,39);
    create_control(SAVEDLIST,7,L"LISTBOX",L"",0x200101,257,162,220,398,2);
    edit(SVNAME,7,L"",548,145,462,24,32,0);
    combo(SVTEMPLATE,7,536,224,486);
    for(int k=0;k<COUNT(presets);k++){W name[96];wide(name,96,presets[k].name);add(SVTEMPLATE,name);}
    edit(SVURL,7,L"",548,315,462,24,769,0);
    edit(SVIPS,7,L"",548,400,462,24,149,0);
    edit(SVDEVICE,7,L"",548,494,264,24,DEVICE_CAP-1,0);
    btn(SVPCNAME,7,L"Usar nome do PC",837,486,185,39);
    btn(SVCLEARPC,7,L"Limpar",934,446,88,30);
    btn(SVDELETE,7,L"Excluir",257,590,220,41);
    btn(SVSAVE,7,L"Salvar",536,590,229,41);
    btn(SVUSE,7,L"Usar agora",778,590,244,41);
    sync_active();
    list_services(activeService>=0?activeService:book.count?0:-1);
    if(activeService>=0)quickOffset=activeService/QUICK_COUNT*QUICK_COUNT;
}
static void panel_services(H dc){
    W title[75];wsprintfW(title,L"Serviços    %u / 24",book.count);
    card(dc,236,84,262,572);card(dc,514,84,534,572);
    TXT(258,106,221,33,3,INK,title);
    fillbox(dc,rect(257,148,220,1),LINE);
    TXT(536,105,486,26,1,INK,L"Nome do atalho");
    field(dc,536,137,486);
    TXT(536,191,486,26,1,INK,L"Modelo de serviço");
    int next=address_mode(SVURL);
    TXT(536,275,486,26,1,INK,next?L"ID do NextDNS   ·   6 caracteres ou URL DoH":L"Endereço do DNS");
    field(dc,536,307,486);
    TXT(536,360,486,26,1,INK,L"IPs do servidor   ·   separados por espaço");
    field(dc,536,392,486);
    if(next){
        TXT(536,448,393,26,1,INK,L"Nome enviado ao NextDNS   ·   opcional");
        field(dc,536,486,289);
    }else{
        TXT(536,468,486,26,1,INK,editing<0?L"Salvar cria um atalho na tela de conexão.":L"Salvar move o atalho para o início da lista.");
        TXT(536,498,486,26,7,SUB,L"Regras e proteção são compartilhadas por todos os serviços.");
    }
    fillbox(dc,rect(536,564,486,1),LINE);
}
