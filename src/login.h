// Per-user startup runs with the normal user token. Only the one-shot adapter
// helper requests elevation via the standard Windows prompt.
#include "logon_task.h"
#define RUNKEY L"Software\\Microsoft\\Windows\\CurrentVersion\\Run"
#define LOGIN_VALUE L"Brisa DNS"
#define LAST_VALUE L"UltimaConexao2"
typedef struct {Pref data; U valid,local; W guid[40],adapter[130],lanGuid[40];} Last;
#define LEGACY_LAST offsetof(Last,lanGuid)
static Last last,attempt;
static int loginEnabled,loginPending,loginLaunching,loginArgument;
static u64 retryAt,retryEnd,fastTimerEnd;
static int loginAttempts,fastLogin,loginHealth,loginMoved;
static int profileSaved,profileLocked,loginTried,loginBusy;
static U reconnectOpen=1;
#define OPEN_PREF L"ReconectarAoAbrir1"
static void read_open_pref(void){
    U v=0,n=sizeof v;
    int rc=RegGetValueW(HKCU,APPKEY,OPEN_PREF,8,0,&v,&n);
    reconnectOpen=rc==2 || rc==3 || (!rc && n==sizeof v && v==1);
}
static void toggle_open_pref(void){
    U v=!reconnectOpen;
    if(!putval(HKCU,OPEN_PREF,&v,sizeof v,0)){
        say(L"Não foi possível salvar a preferência de reconexão.",1);return;
    }
    reconnectOpen=v;
    say(v?L"Também reconectar ao abrir o Brisa pelo atalho. Use Cancelar para interromper.":
        L"Abertura comum sem conexão. A tarefa de login continua ativa.",0);
}
static u64 pathRetryAt,pathRetryUntil;
static int retryingPath;

static U login_backoff(void){
    if(loginAttempts>=25)return 10000;
    return loginAttempts>=5?4000:400u<<(loginAttempts?loginAttempts-1:0);
}
static int start_command(W out[300]){
    W path[256];U n=GetModuleFileNameW(0,path,COUNT(path));
    if(!n || n>=COUNT(path) || n+10>=260)return 0;
    return wsprintfW(out,L"\"%s\" --login",path)>0;
}
static int login_record(int task){
    W val[300]={0},expected[300];U cb=sizeof val;
    if(RegGetValueW(HKCU,task?APPKEY:RUNKEY,task?LOGIN_TASK:LOGIN_VALUE,2,0,val,&cb))return 0;
    val[299]=0;
    if(!start_command(expected))return -1;
    if(same_path(val,expected))return 1;
    // A plain Run shortcut to the very same file can also launch the app.
    // Do not accept a prefix, a different path or extra switches.
    if(!task){
        W exe[256];U k=GetModuleFileNameW(0,exe,COUNT(exe));
        if(k && k<COUNT(exe)){
            expected[k+2]=0;
            if(same_path(val,expected) || same_path(val,exe))return 1;
        }
    }
    return -1;
}
static int registration(void){
    int task=login_record(1),run=login_record(0);
    fastLogin=task==1;loginMoved=(task<0 || run<0);
    return fastLogin || run==1?1:loginMoved?-1:0;
}
static int write_login(int task,int enable){
    H key=0;W cmd[300];Str value=task?LOGIN_TASK:LOGIN_VALUE;
    if(enable && !start_command(cmd))return 0;
    if(RegCreateKeyExW(HKCU,task?APPKEY:RUNKEY,0,0,0,2,0,&key,0))return 0;
    int rc;
    if(enable){
        U chars=0;while(cmd[chars])++chars;
        rc=RegSetValueExW(key,value,0,1,cmd,(chars+1)*2);
    }else rc=RegDeleteValueW(key,value);
    RegCloseKey(key);
    return (!rc || (!enable && rc==2)) && login_record(task)==enable;
}
static int prioritize_login(void){
    // Install the replacement before removing the original Run entry.
    if(login_record(0)!=1 || login_record(1) || !schedule_login(TASK_ADD))return 0;
    loginHealth=schedule_login(TASK_CHECK);
    if(loginHealth==TASK_VALID && write_login(1,1) && write_login(0,0)){
        fastLogin=1;return 1;
    }
    if(schedule_login(TASK_REMOVE))write_login(1,0);
    else write_login(1,1);
    if(!login_record(0))write_login(0,1);
    registration();return 0;
}
static int change_registration(int enable){
    if(enable){
        if(!write_login(0,1))return 0;
        prioritize_login();
    }else{
        if(login_record(1) && (!schedule_login(TASK_REMOVE) || !write_login(1,0)))return 0;
        if(login_record(0) && !write_login(0,0))return 0;
    }
    return registration()==enable;
}
static void check_registration(void){
    int registered=registration();
    loginEnabled=registered==1;
    loginHealth=fastLogin?schedule_login(TASK_CHECK):TASK_UNKNOWN;
}
// Invoked only by the explicit repair action. Keep a verified Run command
// until the replacement is readable and enabled. Do not discard the profile.
static int repair_registration(void){
    if(!write_login(0,1))return 0;
    if(login_record(1)){
        if(!schedule_login(TASK_REMOVE) || !write_login(1,0)){
            // Keep a working task as the sole startup mechanism on failure.
            if(login_record(1)==1 && schedule_login(TASK_CHECK)==TASK_VALID)write_login(0,0);
            check_registration();return 0;
        }
    }
    prioritize_login();check_registration();
    return loginEnabled && (!fastLogin || loginHealth==TASK_VALID);
}
static int store_last(void){
    if(!last.valid)return 0;
    profileSaved=0;
    Blob plain={last.data.version>=5?sizeof last:LEGACY_LAST,(byte*)&last},cipher={0};
    if(!CryptProtectData(&plain,TITLE,0,0,0,1,&cipher))return 0;
    int ok=putval(HKCU,LAST_VALUE,cipher.ptr,cipher.n,0);
    LocalFree(cipher.ptr);
    profileSaved=ok;if(ok)profileLocked=0;return ok;
}
static int load_last(void){
    byte temp[100000];U size=sizeof temp;
    profileLocked=profileSaved=0;
    int rc=RegGetValueW(HKCU,APPKEY,LAST_VALUE,8,0,temp,&size);
    if(rc){profileLocked=rc!=2 && rc!=3 && rc!=234;return 0;}
    Blob enc={size,temp},plain={0};
    if(!CryptUnprotectData(&enc,0,0,0,0,1,&plain)){profileLocked=1;return 0;}
    int ok=plain.n==sizeof last || plain.n==LEGACY_LAST;
    zero(&last,sizeof last);
    if(ok)bytes(&last,plain.ptr,plain.n);
    LocalFree(plain.ptr);
    if(!ok || last.valid!=1 || (last.data.version<1 || last.data.version>GAME_SINGLE+2) || last.data.idx>=(U)COUNT(presets) ||
       (last.data.version==GAME_SINGLE+2 && (plain.n!=sizeof last || last.local || *last.lanGuid)) ||
       (last.data.version>=5 && last.data.version<=6 && (plain.n!=sizeof last || last.local || !*last.lanGuid || last.lanGuid[38] || same_path(last.lanGuid,last.guid))) ||
       last.local>1 || (!last.local && (!*last.guid || last.guid[38])) ||
       last.adapter[129] || last.data.url[769] || last.data.ips[149] || last.data.rules[MAXTEXT]){
        zero(&last,sizeof last);return 0;
    }
    profileSaved=1;return 1;
}
static void remember_attempt(void){
    zero(&attempt,sizeof attempt);
    attempt.data=prefs;attempt.valid=1;attempt.local=localOnly;
    if(!localOnly){
        attempt.data.version=2+options.mode;
        if(two_links(options.mode))wcopy(attempt.lanGuid,40,cards[lanChosen].guid);
        wcopy(attempt.guid,40,cards[chosen].guid);wcopy(attempt.adapter,130,cards[chosen].label);
    }else wcopy(attempt.adapter,130,L"Somente proxy local");
}
static int match_card(const Last *saved,const Card *list,int count){
    if(!saved->valid)return -1;
    if(saved->local)return count;
    for(int i=0;i<count;i++)if(same_path(saved->guid,list[i].guid))return i;
    // Only re-identify an explicitly named X-VPN tunnel in a VPN mode.
    // A new GUID must still pass the route, index and LUID checks. Never
    // guess a physical adapter, another VPN, or a duplicate virtual name.
    if(saved->data.version<4 || saved->data.version>6 ||
       (!contains_ci(saved->adapter,"x-vpn") && !contains_ci(saved->adapter,"xvpn")))return -1;
    int found=-1;
    for(int i=0;i<count;i++){
        const Card *c=list+i;
        if(!same_path(c->label,saved->adapter))continue;
        if(found>=0 || !c->tunnel || c->lan || !c->idx || !c->luid || !(c->mask&1) ||
           !*c->guid || same_path(c->guid,saved->lanGuid))return -1;
        found=i;
    }
    return found;
}
static void connected(void){
    session_reset();
    // Do not rewrite a verified, unchanged DPAPI profile at every startup.
    // In particular, an early write error must not uninstall auto-start.
    int sameSaved=profileSaved && last.valid && last.data.version==attempt.data.version &&
        last.data.idx==attempt.data.idx && last.local==attempt.local &&
        same_path(last.guid,attempt.guid) && same_path(last.lanGuid,attempt.lanGuid) &&
        weq(last.adapter,attempt.adapter) && weq(last.data.url,attempt.data.url) &&
        weq(last.data.ips,attempt.data.ips) && weq(last.data.rules,attempt.data.rules);
    last=attempt;
    if(loginEnabled && !sameSaved && !store_last()){
        // Never silently resume a previous provider if a change failed to save.
        if(!putval(HKCU,LAST_VALUE,0,0,0)){change_registration(0);loginEnabled=0;}
        say(L"Conectado. Perfil não salvo. Confira Opções e repare o início antes de sair.",1);
        loginLaunching=0;
    }
    loginLaunching=loginPending=0;
}
static void change_login(void){
    if(loginEnabled || registration()!=0){
        if(!change_registration(0)){say(L"O Windows não permitiu remover a inicialização.",1);return;}
        loginEnabled=0;loginPending=profileSaved=profileLocked=0;
        putval(HKCU,LAST_VALUE,0,0,0);
        say(L"Inicialização automática desativada. A conexão atual foi mantida.",0);
    }else{
        if(MessageBoxW(mainwin,L"Iniciar o Brisa ao entrar no Windows e reconectar o último DNS e adaptador usados com sucesso?\n\nO Brisa tentará criar uma tarefa de login sem atraso para esta conta. Se o Agendador recusar, será usada a inicialização padrão. A prioridade alta dura só durante a abertura.\n\nO perfil será salvo com proteção do Windows. A opção Ao abrir também reconecta pelo atalho comum. O mesmo modo de proteção e seus filtros serão reaplicados após o login. Para alterar o adaptador, o Windows pode pedir permissão no login. Não mova esta pasta depois de ativar.",TITLE,0x124)!=6)return;
        if(last.valid && !store_last()){say(L"Falha ao guardar o perfil. Inicialização não ativada.",1);return;}
        if(!last.valid)putval(HKCU,LAST_VALUE,0,0,0);
        if(!change_registration(1)){
            putval(HKCU,LAST_VALUE,0,0,0);
            say(L"Não foi possível iniciar com o Windows. Confira permissões e o tamanho do caminho.",1);return;
        }
        loginEnabled=1;
        say(!last.valid?L"Ativado. Conecte uma vez para salvar o DNS e a placa usados na entrada.":!fastLogin?L"Agendamento indisponível. Início padrão ativado com prioridade alta durante a abertura.":
            L"Início prioritário ativo. A reconexão começará no login.",0);
    }
}
