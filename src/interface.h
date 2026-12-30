// Shared interaction states and presentation. Network and startup state
// come from the existing controllers, never from sample dashboard data.
static Str mode_label(void){
    return options.mode==GAME_SINGLE?L"Jogos · Uma placa":options.mode==GAME_PAIR?L"Jogos · Compatível":options.mode==VPN_SPLIT?L"Jogos · X-VPN":
        options.mode==VPN_FULL?L"X-VPN":options.mode?L"Exclusivo":L"Compatibilidade";
}
static int nav_page(int id){
    if(id>=HOME && id<=LOG)return id-1;
    return id==MYDNS?7:id==SETTINGS?5:id==RANK?4:id==SECURITY?6:-1;
}
static void quick_button(Draw *d,Str text,int hover,int dis){
    H dc=d->dc;Rect r=d->r;
    int k=(int)d->id-QUICK1+quickOffset;
    int selected=k==activeService;
    U c=selected?SOFT:hover?HOVER:PAPER;
    fillbox(dc,r,BG);
    shape(dc,r,24,c,selected?GREEN:hover?FIELD:LINE);
    if(k<0 || k>=(int)book.count)return;
    int p=book.rows[k].preset;
    int cloud=p==0||p==5,guarded=p==1||p==6;
    int glyph=cloud?IC_CLOUD:guarded?IC_SHIELD:p==9?IC_LAYERS:p==10||p==4||p==13?IC_TUNE:IC_GLOBE;
    U ink=cloud?GOLD:guarded?GREEN:p==2||p==7?LAV:BLUE;
    U bg=cloud?GOLDBG:guarded?SOFT:p==2||p==7?LAVBG:BLUEBG;
    if(dis && !selected){ink=MUTED;bg=BG;}
    if(selected){ink=GREEN;bg=PAPER;}
    int cy=r.b/2;
    shape(dc,(Rect){px(12),cy-px(17),px(46),cy+px(17)},18,bg,bg);
    draw_glyph(dc,glyph,px(19),cy-px(10),px(20),ink,bg);
    if(selected){
        int x=r.r-px(22);
        shape(dc,(Rect){x-px(9),cy-px(9),x+px(9),cy+px(9)},-1,BRAND,BRAND);
        draw_glyph(dc,IC_CHECK,x-px(6),cy-px(6),px(12),WHITE,BRAND);
    }
    r.l=px(55);r.r-=px(selected?35:9);
    label(dc,r,1,selected?GREEN:dis?SUB:INK,text,0);
}
static void draw_button(Draw *di){
    H dc=di->dc;Rect r=di->r;int id=di->id;W s[100];
    GetWindowTextW(di->win,s,100);
    int down=di->state&1,dis=di->state&4,hover=!dis && (hot[id] || down);
    int tab=nav_page(id),cy=r.b/2;
    if(tab>=0){
        int icons[]={IC_HOME,IC_SERVER,IC_RULES,IC_PULSE,IC_CHART,IC_SETTINGS,IC_SHIELD,IC_GRID};
        int active=tab==page;
        U bg=active?SOFT:hover?HOVER:NAV,ink=dis?MUTED:active?GREEN:hover?INK:SUB;
        fillbox(dc,r,NAV);
        if(active || hover)shape(dc,r,20,bg,bg);
        draw_glyph(dc,icons[tab],px(14),cy-px(10),px(20),ink,bg);
        r.l=px(47);label(dc,r,1,ink,s,0);
    }else if(id>=QUICK1 && id<=QUICK4)quick_button(di,s,hover,dis);
    else if(id==MODE_LINK || id==BOOK_LINK){
        int isMode=id==MODE_LINK;
        U base=isMode?PAPER:BG,bg=hover?SOFT:base,fg=dis?MUTED:isMode?INK:GREEN;
        fillbox(dc,r,base);if(hover)shape(dc,r,16,bg,bg);
        if(isMode)draw_glyph(dc,IC_SHIELD,px(4),cy-px(10),px(20),dis?MUTED:GREEN,bg);
        draw_glyph(dc,IC_ARROW,r.r-px(19),cy-px(7),px(14),dis?MUTED:GREEN,bg);
        r.l+=px(isMode?33:2);r.r-=px(24);
        label(dc,r,1,fg,isMode?mode_label():s,isMode?0:2);
    }else if((id==STARTUP && (loginEnabled || !loginMoved)) || id==ALERTS || id==BACKGROUND || id==RESUME){
        int on=id==STARTUP?(U)loginEnabled:id==ALERTS?trayPrefs.alerts:id==BACKGROUND?trayPrefs.background:choices.resume;
        U base=hover?HOVER:PAPER;
        fillbox(dc,r,PAPER);if(hover)shape(dc,r,18,base,base);
        U track=dis?FIELD:on?BRAND:MUTED;
        int x=r.r-px(57);
        shape(dc,(Rect){x,cy-px(12),x+px(46),cy+px(12)},26,track,track);
        x+=px(on?34:12);
        shape(dc,(Rect){x-px(9),cy-px(9),x+px(9),cy+px(9)},-1,WHITE,WHITE);
        r.r-=px(70);label(dc,r,7,on&&!dis?GREEN:SUB,on?L"Ativado":L"Desativado",2);
    }else{
        int hero=id==CONNECT || id==CHOOSE;
        int primary=id==SAVE || id==SAVERULES || id==TEST || id==DIAG || id==SVUSE || id==GAME_PREP || id==TRY_LOGIN;
        int top=id==GAME_IPV4 || id==SAVE || id==SAVERULES || id==RANK_RESET || id==SVNEW || id==SVNEXT || id==THEME || id==FULL || id==MOREQUICK;
        int on=(id==GAME_IPV4 && game_ipv4()) || (id==EDGE_DNS && edgeEnabled && has_filters(options.mode)) ||
               (id==CACHEBTN && options.cache) || (id==RECORD && stats.record) || (id==AUTO_OPEN && reconnectOpen);
        int icon=id==FULL?(full?IC_SHRINK:IC_FULL):id==REFRESH?IC_REFRESH:id==MOREQUICK?IC_ARROW:
                 id==THEME?(options.dark?IC_SUN:IC_MOON):id==RECOVER?IC_RESTORE:
                 id==CONNECT?(loginPending && state==IDLE?IC_CANCEL:can_resume()?IC_RESTORE:IC_HOME):-1;
        U base=hero?HERO:id==RECOVER?NAV:top?BG:PAPER;
        U color=hover?HOVER:PAPER,edge=hover?MUTED:LINE,fg=INK;
        if(primary){color=edge=hover?RGBX(0x00695e):BRAND;fg=WHITE;}
        if(on || id==SVNEXT){color=hover?blend(SOFT,GREEN,32):SOFT;edge=color;fg=GREEN;}
        if(id==SVDELETE || (id==RECOVER && state==NEEDS_RESTORE)){fg=RED;edge=color=hover?blend(DANGER,RED,28):DANGER;}
        if(id==CONNECT){color=edge=hover?RGBX(0xb0ffe0):MINT;fg=RGBX(0x092f31);}
        if(id==CHOOSE){color=hover?RGBX(0x325961):HERO;edge=RGBX(0x639195);fg=WHITE;}
        if(dis){color=edge=hero?blend(HERO,WHITE,25):BG;fg=hero?RGBX(0xa5c4c7):MUTED;}
        if(down&&!dis){color=edge=blend(color,fg,42);}
        fillbox(dc,r,base);shape(dc,r,hero?24:18,color,edge);
        int single=id==FULL || id==REFRESH || id==MOREQUICK;
        if(icon>=0){
            int x=single?(r.r-px(18))/2:px(id==CONNECT?(state==ONLINE?16:24):14);
            draw_glyph(dc,icon,x,cy-px(9),px(18),fg,color);
            r.l+=px(id==CONNECT?24:28);
        }
        if(!single)label(dc,r,id==CONNECT?9:1,fg,s,1);
    }
    if(di->state&16){r=di->r;r.l+=3;r.t+=3;r.r-=3;r.b-=3;DrawFocusRect(dc,&r);}
}
static void shell(H dc){
    Rect area;GetClientRect(mainwin,&area);fillbox(dc,area,BG);
    area.r=ox+px(204);fillbox(dc,area,NAV);
    area.l=area.r-1;fillbox(dc,area,LINE);
    shape(dc,rect(24,22,40,40),24,RGBX(0x008273),RGBX(0x008273));
    symbol(dc,IC_WIND,31,29,26,WHITE,RGBX(0x008273));
    TXT(75,19,64,42,4,INK,L"Brisa");TXT(139,25,52,36,9,GREEN,L"DNS");
    TXT(28,81,162,21,0,MUTED,L"REDE");
    TXT(28,309,165,21,0,MUTED,L"MONITORAMENTO");
    TXT(28,443,165,21,0,MUTED,L"SISTEMA");
    fillbox(dc,rect(24,585,156,1),LINE);
    TXT(28,676,166,31,10,SUB,L"v0.21.0   ·   Beta");
    Str titles[]={L"Conexão",L"Servidores",L"Regras por domínio",L"Atividade",L"Rankings",L"Opções",L"Proteção",L"Meus DNS"};
    TXT(236,15,396,48,5,INK,titles[page]);
    if(page && page!=7){
        int status=session_view();
        U color=status==TS_ON || status==TS_LOCAL?GREEN:status==TS_REPAIR||status==TS_PAUSE?RED:SUB;
        TXT(237,54,398,21,10,color,tray_caption(status));
    }
}
static void status_line(H dc){
    fillbox(dc,rect(236,673,812,1),LINE);
    symbol(dc,errorText?IC_ALERT:IC_INFO,237,689,17,errorText?RED:MUTED,BG);
    Rect bounds=rect(264,679,783,37);
    H prev=SelectObject(dc,font[7]);SetBkMode(dc,1);SetTextColor(dc,errorText?RED:SUB);
    Rect measured=bounds;
    int h=DrawTextW(dc,note,-1,&measured,0x400|0x10|0x800);
    if(h>0 && h<bounds.b-bounds.t)bounds.t+=(bounds.b-bounds.t-h)/2;
    DrawTextW(dc,note,-1,&bounds,0x10|0x800|0x8000);SelectObject(dc,prev);
}
static void panel_metrics(H dc){
    W s[32];
    card(dc,236,562,812,94);
    U counts[4];AcquireSRWLockExclusive(&statslock);
    counts[0]=stats.count;counts[1]=stats.blocked;counts[2]=stats.failed;counts[3]=stats.hits;
    ReleaseSRWLockExclusive(&statslock);
    int icons[]={IC_PULSE,IC_SHIELD,IC_ALERT,IC_BOLT};
    Str labels[]={L"Consultas",L"Bloq. e prováveis",L"Falhas",L"Via cache"};
    U ink[]={BLUE,GREEN,RED,LAV},bg[]={BLUEBG,SOFT,DANGER,LAVBG};
    for(int i=0;i<4;i++){
        int x=236+i*203;
        if(i)fillbox(dc,rect(x,586,1,46),LINE);
        badge(dc,x+20,590,icons[i],ink[i],bg[i]);
        TXT(x+70,574,129,26,7,SUB,labels[i]);
        wsprintfW(s,L"%u",counts[i]);
        TXT(x+70,598,129,40,counts[i]>9999999?3:4,INK,s);
    }
}
static void panel_home(H dc){
    landscape(dc);
    int phase=session_view();
    U tone=phase==TS_REPAIR || phase==TS_PAUSE?RGBX(0xffb5a2):phase==TS_ON || phase==TS_LOCAL?MINT:phase==TS_WAIT?RGBX(0xffd292):RGBX(0xe4eff0);
    shape(dc,rect(267,114,10,10),-1,tone,tone);
    TXT(287,105,339,28,1,tone,changeDNS.active?L"Testando novo DNS":tray_caption(phase));
    int idx=current(PROFILE);
    Str title=activeService>=0?book.rows[activeService].name:state==ONLINE?public_provider():
        idx==NEXTDNS_PRESET?L"NextDNS":idx==10 || idx==13?L"Control D":L"DNS personalizado";
    TXT(264,134,371,49,8,WHITE,title);
    W url[770],info[200];GetWindowTextW(ctrl[URL],url,COUNT(url));
    int proto=state==ONLINE?engine.plan.primary.proto:contains_ci(url,"https://")||idx==NEXTDNS_PRESET?DOH:
        contains_ci(url,"tls://")?DOT:contains_ci(url,"udp://")?PLAIN:0;
    Str desc=proto==DOH?L"DNS sobre HTTPS":proto==DOT?L"DNS sobre TLS":proto==PLAIN?L"DNS sem criptografia":L"Configure o servidor";
    if(state==ONLINE && latency>=0)wsprintfW(info,L"%s    ·    %d ms no teste",desc,latency);
    else wcopy(info,COUNT(info),desc);
    TXT(267,184,355,26,2,RGBX(0xd1e8e9),info);
    TXT(236,316,200,35,3,INK,L"Troca rápida");
    W s[120];
    if(book.count>QUICK_COUNT){
        wsprintfW(s,L"%d / %d",1+quickOffset/QUICK_COUNT,(book.count+QUICK_COUNT-1)/QUICK_COUNT);
        TXT(371,318,100,32,7,SUB,s);
    }
    if(!book.count)TXT(237,363,719,59,2,SUB,L"Adicione um serviço em Meus DNS para criar o primeiro atalho.");
    card(dc,236,447,812,96);
    TXT(257,456,options.mode==GAME_SINGLE?514:248,26,10,SUB,options.mode==GAME_SINGLE?L"Wi-Fi ou Ethernet   ·   Túnel da VPN não verificado":two_links(options.mode)?L"Adaptador da X-VPN":L"Adaptador de rede");
    if(two_links(options.mode))TXT(519,456,261,26,10,SUB,L"Rede direta do jogo");
    fillbox(dc,rect(831,466,1,57),LINE);
    TXT(849,456,181,26,10,SUB,L"Modo de proteção");
    panel_metrics(dc);
}
static void panel_servers(H dc){
    card(dc,236,84,812,367);
    TXT(262,104,481,33,3,INK,L"Servidor principal");
    TXT(262,194,750,28,1,INK,current(PROFILE)==NEXTDNS_PRESET?
        L"ID do NextDNS   ·   6 caracteres ou endereço HTTPS completo":L"Endereço do servidor   ·   https://, tls:// ou udp://");
    field(dc,262,224,760);
    TXT(262,272,760,28,1,INK,L"IPs do servidor TLS   ·   separe o principal e o reserva com um espaço");
    field(dc,262,302,760);
    if(address_mode(URL)){
        TXT(262,350,737,27,1,INK,L"Nome do dispositivo enviado ao NextDNS   ·   opcional");
        field(dc,262,380,431);
    }else{
        badge(dc,262,374,IC_GRID,GREEN,SOFT);
        TXT(316,366,691,27,1,INK,L"Quer alternar entre servidores?");
        TXT(316,394,702,25,7,SUB,L"Clique em Salvar em Meus DNS para criar um atalho de troca rápida.");
    }
    card(dc,236,471,812,185);
    TXT(262,490,646,33,3,INK,L"Consulta de teste");
    field(dc,262,541,408);
    TXT(262,598,760,34,1,!*testText?SUB:latency==-2?RED:GREEN,*testText?testText:L"O teste usa suas regras e mantém a configuração de rede.");
}
static void panel_rules(H dc){
    card(dc,236,84,812,572);
    TXT(262,102,754,35,3,INK,L"Uma regra por linha");
    TXT(262,141,750,26,2,SUB,L"A primeira regra vale. Use + para permitir, - para bloquear e *. para subdomínios.");
    shape(dc,rect(262,177,760,43),18,SOFT,SOFT);
    TXT(278,181,728,35,6,GREEN,L"+ loja.exemplo.com      - exemplo.com      quad9 *.empresa.com");
    shape(dc,rect(262,239,760,321),18,PAPER,FIELD);
    TXT(457,580,565,28,1,INK,L"Salve as regras junto com o servidor.");
    TXT(457,609,556,26,7,SUB,options.mode?L"As regras de redirecionamento usam o DNS principal neste modo.":L"Destinos incluem adguard, cloudflare, controld e google.");
}
static void panel_activity(H dc){
    card(dc,236,84,812,572);
    TXT(590,109,81,37,1,SUB,L"Limite");
    W count[220];wsprintfW(count,L"%d consultas    ·    Ref. indica o país da empresa. Selecione uma linha para ver detalhes.",displayed);
    TXT(261,159,754,34,7,SUB,count);
    fillbox(dc,rect(260,199,764,1),LINE);
}
static void panel_security(H dc){
    card(dc,236,84,812,262);
    badge(dc,262,103,IC_SHIELD,GREEN,SOFT);
    TXT(314,104,621,32,3,INK,L"Modo de proteção");
    TXT(262,205,765,27,1,two_links(options.mode) || options.mode==GAME_SINGLE?RED:INK,
        options.mode==GAME_SINGLE?L"Escolha Wi-Fi ou Ethernet. O Brisa não consegue confirmar o túnel.":
        two_links(options.mode)?L"O jogo fora da VPN expõe seu IP. Mantenha Brisa e Edge dentro do túnel.":
        options.mode==VPN_FULL?L"Ative o Kill Switch do sistema na X-VPN e desligue o túnel dividido.":
        options.mode?L"Use o servidor escolhido via HTTPS ou TLS.":L"Permite DNS comum e roteamento por domínio, sem filtros de saída.");
    TXT(262,234,765,25,7,SUB,options.mode==GAME_SINGLE?L"Deixe o Brisa na X-VPN. O jogo excluído usa seu IP real. DNS externo e IPv6 público restritos.":
        two_links(options.mode) && current(ADAPTER)<0?L"Se a X-VPN não aparece, use Jogos / X-VPN sem placa virtual e escolha sua rede em Conexão.":
        options.mode==GAME_PAIR?L"As duas placas usam o Brisa pela VPN. Outros apps podem usar DNS próprio. O IPv6 fica livre.":
        two_links(options.mode)?L"Em Conexão, escolha o adaptador virtual e a rede direta. O IPv6 público fica restrito.":
        options.mode==VPN_FULL?L"Selecione o adaptador virtual. O Brisa restringe o IPv6 público durante a sessão.":
        options.mode?L"Restringe as portas 53 e 853 e IPs DoH conhecidos para o computador durante a sessão.":L"Para limitar saídas de DNS, selecione Exclusivo ou X-VPN.");
    fillbox(dc,rect(262,267,760,1),LINE);
    TXT(262,276,544,23,1,INK,L"DNS do Microsoft Edge");
    TXT(262,299,557,25,7,SUB,!has_filters(options.mode)?L"Neste modo, o Edge pode usar o próprio servidor.":
        edgeEnabled?L"O DNS próprio do Edge fica fora dos rankings. Desconecte para alterar.":
        !edgeFound?L"Edge estável não localizado. Sem exceções.":L"Para permitir outro DNS no Edge, desconecte e escolha Edge restrito.");
    for(int i=0;i<3;i++){
        int y=362+i*103;card(dc,236,y,812,88);
        badge(dc,262,y+25,i==0?IC_PULSE:i==1?IC_BOLT:IC_FILE,i==0?BLUE:i==1?LAV:GREEN,i==0?BLUEBG:i==1?LAVBG:SOFT);
        TXT(315,y+14,255,30,9,INK,i==0?L"Jogos e X-VPN":i==1?L"Cache DNS":L"Perfil e configurações");
        TXT(315,y+44,i==2?341:270,25,7,SUB,i==0?(game_filter(options.mode)?(game_ipv4()?L"Preferência IPv4 nesta sessão.":L"Erro 2100? Teste Preferir IPv4."):L"Confira a rota antes de jogar."):i==1?L"Até 512 respostas por 2 minutos.":L"O arquivo pode incluir seu ID privado.");
    }
}
static void paint_body(H dc){
    shell(dc);
    switch(page){
    case 0:panel_home(dc);break;
    case 1:panel_servers(dc);break;
    case 2:panel_rules(dc);break;
    case 3:panel_activity(dc);break;
    case 4:rank_panel(dc);break;
    case 5:panel_settings(dc);break;
    case 6:panel_security(dc);break;
    case 7:panel_services(dc);break;
    }
    status_line(dc);
}
