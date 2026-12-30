// Strict, bounded ASCII profile. No paths, executable actions or startup
// registration in exported files. Registry storage uses DPAPI separately.
typedef struct {
    U size;H owner,inst;Str filter;W *custom;U maxCustom,index;W *file;U max;
    W *name;U nameMax;Str dir,title;U flags;u16 offset,ext;Str suffix;
    I data;H hook;Str tpl;H reserved;U dw,flagsEx;
} FileDialog;
_Static_assert(sizeof(FileDialog)==152 && offsetof(FileDialog,flags)==96,"OPENFILENAMEW ABI");
typedef struct {char head[12],url[770],ips[150],text[MAXTEXT+1];} Transfer;
#define PROFILE_CAP (MAXTEXT+1200)
static int encode_profile(char *out,int mode,int cache,int dark,int cap,Str url,Str ips,Str editor){
    char h[]="BRISA1 0000\n";
    h[7]+=mode;h[8]+=cache;h[9]+=dark;h[10]+=cap;
    int at=sizeof h-1;bytes(out,h,at);
    if(!to_ascii_text(out+at,770,url))return 0;
    at+=len(out+at);out[at++]='\n';
    if(!to_ascii_text(out+at,150,ips))return 0;
    at+=len(out+at);out[at++]='\n';
    if(!to_ascii_text(out+at,MAXTEXT+1,editor))return 0;
    return at+len(out+at);
}
static int decode_profile(char *data,int n,Transfer *t,Plan *p){
    if(n<15 || n>=PROFILE_CAP)return 0;
    for(int i=0;i<n;i++)if((data[i]<32 && data[i]!='\n' && data[i]!='\r' && data[i]!='\t') || (byte)data[i]>126)return 0;
    data[n]=0;
    char *parts[]={t->head,t->url,t->ips};
    int limits[]={12,770,150},at=0;
    for(int i=0;i<3;i++){
        int from=at;
        while(at<n && data[at]!='\n' && data[at]!='\r')at++;
        if(!slice(parts[i],limits[i],data+from,at-from))return 0;
        if(data[at]=='\r')at++;
        if(at>=n || data[at++]!='\n')return 0;
    }
    if(len(t->head)!=11 || !begins(t->head,"BRISA1 ") || !COPY(t->text,data+at))return 0;
    int max[]={GAME_SINGLE,1,1,COUNT(capacities)-1};
    for(int j=0;j<4;j++)if(t->head[7+j]<'0' || t->head[7+j]>'0'+max[j])return 0;
    if(!endpoint(&p->primary,t->url,t->ips) || (p->primary.proto==PLAIN && (p->primary.port==5354 || t->head[7]!='0')))return 0;
    return !rules(p,t->text);
}
static int choose_path(W *path,int importing){
    FileDialog d={.size=sizeof d,.owner=mainwin,.filter=L"Perfil do Brisa DNS (*.brisa)\0*.brisa\0",
       .index=1,.file=path,.max=1024,.title=importing?L"Importar perfil":L"Exportar perfil",
       .flags=0x80000|0x800|8|4|(importing?0x1000:2),.suffix=L"brisa"};
    return importing?GetOpenFileNameW(&d):GetSaveFileNameW(&d);
}
static void transfer_profile(int importing){
    if(loginPending || (state!=IDLE && (importing || state!=ONLINE)))return;
    W path[1024]={0};char data[PROFILE_CAP];Transfer t;
    static Plan check;
    int size=0;
    if(!importing){
        if(!prepare(&check,0))return;
        if(options.mode && check.primary.proto==PLAIN){say(L"Escolha um DNS criptografado ou o modo Compatibilidade.",1);return;}
        size=encode_profile(data,options.mode,options.cache,options.dark,choices.index,prefs.url,prefs.ips,prefs.rules);
        if(!size){say(L"Perfil inválido.",1);return;}
        if(MessageBoxW(mainwin,L"O arquivo contém servidor, IPs, regras, modo de proteção, cache, tema e limite. O ID do DNS e o nome do dispositivo podem aparecer em texto simples. Guarde em local privado. Continuar?",TITLE,0x124)!=6)return;
        wcopy(path,1024,L"Meu-DNS.brisa");
    }
    if(!choose_path(path,importing))return;
    int z=0;while(path[z])z++;
    if(z<7 || !weq(path+z-6,L".brisa")){say(L"Use a extensão .brisa em letras minúsculas.",1);return;}
    H file=CreateFileW(path,importing?0x80000000u:0x40000000u,0,0,importing?3:2,0x80,0);
    if(file==(H)-1){say(L"Não foi possível abrir o arquivo.",1);return;}
    U done=0;
    if(!importing){
        int ok=WriteFile(file,data,size,&done,0) && done==(U)size && FlushFileBuffers(file);
        CloseHandle(file);say(ok?L"Perfil exportado. Guarde o arquivo em local privado.":L"Erro de gravação. Descarte a cópia incompleta.",!ok);return;
    }
    I total=0;
    int ok=GetFileSizeEx(file,&total) && total>0 && total<(I)sizeof data &&
        ReadFile(file,data,(U)total,&done,0) && done==(U)total;
    CloseHandle(file);
    if(!ok || !decode_profile(data,(int)total,&t,&check)){
        say(L"Arquivo inválido ou versão desconhecida. O perfil foi mantido.",1);return;
    }
    W host[256],url[770],ips[150],editor[MAXTEXT+1],prompt[850];
    wide(host,256,check.primary.host);wide(url,770,t.url);wide(ips,150,t.ips);wide(editor,COUNT(editor),t.text);
    int mode=t.head[7]-'0',idx=t.head[10]-'0';
    wsprintfW(prompt,L"Importar o servidor %s (%s) e %d regras?\nIPs    %s\nModo    %s\n\nVerifique se a URL inclui um nome de dispositivo antes de conectar. As preferências serão substituídas. O limite pode cortar entradas antigas. A inicialização e o último DNS conectado não mudam. Conecte uma vez para atualizar o perfil de login.",
      host,protocol(check.primary.proto),check.count,ips,mode==GAME_SINGLE?L"Jogos / X-VPN sem placa virtual, túnel não verificado":mode==GAME_PAIR?L"Jogos / Compatibilidade, duas placas sem filtros globais":mode==VPN_SPLIT?L"Jogos com túnel dividido":mode==VPN_FULL?L"X-VPN":mode?L"Exclusivo":L"Compatibilidade, sem filtros");
    if(MessageBoxW(mainwin,prompt,TITLE,0x124)!=6)return;
    if(!resize_history(idx)){say(L"Memória insuficiente. Perfil mantido.",1);return;}
    int preset=CUSTOM_PRESET;
    for(int i=0;i<COUNT(presets);i++)if(same(t.url,presets[i].url)&&same(t.ips,presets[i].ips))preset=i;
    W testURL[770];wcopy(testURL,770,url);
    if(check.primary.proto==DOH && same(check.primary.host,"dns.nextdns.io") && nextdns_url(testURL))preset=NEXTDNS_PRESET;
    sel(PROFILE,preset);fill_address(URL,url);SetWindowTextW(ctrl[IPS],ips);SetWindowTextW(ctrl[EDITOR],editor);
    choices.index=idx;sel(CAPACITY,idx);sel(MODE,mode);
    modeMissing=0;options.mode=mode;options.cache=t.head[8]-'0';set_theme(t.head[9]-'0');
    ok=save_options();ok=settings_save() && ok;ok=savepref() && ok;
    refresh();reset_test();update_controls();
    say(ok?L"Perfil importado. Confira o servidor e o adaptador antes de conectar.":L"Perfil carregado. Algumas preferências não foram salvas.",!ok);
}
