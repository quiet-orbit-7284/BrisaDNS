#include "dns.h"
#include "win.h"
#include "net.h"
#include "check.h"
#include "server.h"
#include "windows_dns.h"
#include "engine.h"
#include "ui.h"
#include "profile.h"
#include "protection.h"
#include "games.h"
#include "switch.h"

static U perform_probe(void *param){
    (void)param;
    byte q[300],a[MAXMSG];
    int n=makequery(q,probe.name,probe.type,0x516a);
    int k=resolve(&probe.plan,q,n,a,1,&probe.result);
    probe.ok=k>0 && probe.result.code==0 && !probe.result.block && probe.result.ip[0];
    return 0;
}
static void begin_probe(int connectNow){
    if(readyOnce || diagThread || geoThread || (loginPending && !loginLaunching))return;
    if(connectNow && !loginLaunching)loginTried=1;
    if(state!=IDLE && (connectNow || state!=NEEDS_RESTORE))return;
    if(!prepare(&probe.plan,0))return;
    int card=current(ADAPTER);
    if(!protect_plan(&probe.plan,card,connectNow)){
        if(loginLaunching && options.mode>=VPN_FULL && now()<retryEnd){
            retryAt=now()+login_backoff()+600;
            say(options.mode==GAME_SINGLE?L"Aguardando a rota do DNS na rede salva.":L"Aguardando a rota do DNS pela X-VPN. Nenhuma consulta enviada.",0);
        }
        return;
    }
    probe.type=1;
    if(connectNow){
        chosen=current(ADAPTER);if(chosen<0 || chosen>cardcount)return;
        localOnly=chosen==cardcount;
        if(!localOnly && (!loginLaunching || (probe.plan.mode && last.data.version<2))){
            if(loginLaunching)loginPending=0;
            W prompt[1024];
            if(probe.plan.mode==GAME_SINGLE){
                wsprintfW(prompt,L"Usar %s em %s sem placa virtual?\n\nO Brisa usa apenas o DNS escolhido por HTTPS ou TLS. O Windows testa nomes aleatórios em example.com. Os filtros restringem DNS externo e IPv6 público no PC.\n\nA X-VPN controla o túnel por aplicativo. Mantenha o Brisa na VPN. Sem placa virtual, o Brisa não detecta a queda da VPN. Até na conexão automática, seu provedor de DNS poderá ver o IP da operadora se a VPN não proteger o Brisa. O jogo excluído usará a saída direta.\n\nContinuar?",selectedHost,cards[chosen].label);
            }else if(probe.plan.mode==GAME_PAIR){
                wsprintfW(prompt,L"Usar %s para as duas redes?\n\nVPN    %s\nRede direta do jogo    %s\n\nO Brisa usará o servidor escolhido pelo túnel, sem impor filtros globais de DNS ou IPv6. Outros apps podem usar DNS próprio. O jogo excluído pode ver seu IP da operadora. O Windows testará nomes aleatórios em example.com.\n\nContinuar?",selectedHost,cards[chosen].label,cards[lanChosen].label);
            }else if(probe.plan.mode==VPN_SPLIT){
                wsprintfW(prompt,L"Usar %s pelo túnel da X-VPN?\n\nAdaptador virtual    %s\nRede direta    %s\n\nAs duas interfaces usarão o DNS local do Brisa até desconectar. O jogo excluído na X-VPN poderá mostrar seu IP da operadora. Mantenha o Brisa dentro da VPN.\n\nOs filtros restringem DNS externo e IPv6 público em todo o PC. O Windows testará nomes aleatórios em example.com. Continuar?",selectedHost,cards[chosen].label,cards[lanChosen].label);
            }else{
                wsprintfW(prompt,L"O Brisa vai testar %s e direcionar o DNS de %s para o proxy local até você desconectar ou sair.\n\n%sContinuar?",
                selectedHost,cards[chosen].label,probe.plan.mode==VPN_FULL?L"X-VPN requer o Kill Switch do sistema e o túnel completo. O Brisa bloqueia saídas DNS comuns, IPs DoH conhecidos e IPv6 público no PC durante a sessão. Pode interromper conexões. O Windows testará um nome aleatório em example.com.\n\n":
                probe.plan.mode?L"Só o servidor escolhido será usado pelo Brisa. Filtros temporários restringem as portas 53 e 853 e IPs DoH conhecidos para o PC. O Windows testará um nome aleatório em example.com. HTTPS de outros apps pode escapar.\n\n":
                probe.plan.primary.proto==PLAIN?L"O protocolo selecionado não usa criptografia.\n\n":L"");
            }
            if(has_filters(probe.plan.mode) && edgeEnabled){
                int k=0;while(prompt[k])k++;
                wcopy(prompt+k,COUNT(prompt)-k,L"\n\nExceção ativa para o DNS próprio do Edge. Suas consultas diretas ficam fora do Brisa.");
            }
            if(MessageBoxW(mainwin,prompt,TITLE,0x124)!=6)return;
            if(loginLaunching)loginPending=1;
        }
        remember_attempt();engine.plan=probe.plan;engine.plan.cache=options.cache;
        // Test the primary independently of overrides, including any rule for example.com.
        probe.plan.count=0; COPY(probe.name,"example.com");state=CHECKING;
    }else{
        W domainText[256];GetWindowTextW(ctrl[DOMAIN],domainText,256);
        if(!to_ascii_text(probe.name,256,domainText)||!domain(probe.name)){
            say(L"Informe um domínio como example.com, sem protocolo nem barra.",1);return;
        }
        probe.type=current(TYPE)==0?1:28;
        state=PROBING;
    }
    reset_test();say(L"Consultando o servidor selecionado...",0);
    probeThread=thread(perform_probe,0);
    if(!probeThread){
        state=readyOnce?NEEDS_RESTORE:IDLE;
        if(loginLaunching && now()<retryEnd){
            retryAt=now()+login_backoff()+1000;say(L"Tentando iniciar o teste do servidor novamente.",0);
        }else say(L"Não foi possível iniciar o teste.",1);
    }
    update_controls();
}
static int pending(void){Backup b;return original(&b)!=0;}
// Track the exact machine journal observed at startup. A journal that
// appears or changes after this point belongs to a different operation.
static Backup resumeJournal;
static int resumeCount;
static int unchanged_for_login(void){
    Backup currentJournal;
    int n=original(&currentJournal);
    return n>=0 && n==resumeCount && identical(&currentJournal,&resumeJournal,n*sizeof(Snapshot));
}
static int match_for_login(int idx,int lan){
    if(!unchanged_for_login())return 0;
    if(!resumeCount)return 1;
    return idx>=0 && idx<cardcount && resumable(resumeJournal.net,cards+idx) &&
        (resumeCount==1 || (lan>=0 && lan<cardcount && resumable(resumeJournal.net+1,cards+lan)));
}
static void end_wait(void){
    loginPending=loginLaunching=0;
    state=pending()?NEEDS_RESTORE:IDLE;
}
static void refuse_resume(void){
    end_wait();
    say(L"O backup, a placa ou o DNS mudou. Confira a rede e use Restaurar DNS.",1);
    if(!leaving && trayon && !IsWindowVisible(mainwin))ShowWindow(mainwin,9);
    update_controls();
}
static void login_start(void){
    if(!loginEnabled || (state!=IDLE && state!=NEEDS_RESTORE) || readyOnce || guard ||
       loginBusy || leaving || loginPending || loginLaunching)return;
    loginTried=1;
    resumeCount=original(&resumeJournal);
    if(resumeCount<0){
        state=NEEDS_RESTORE;say(L"Backup de DNS ilegível. Confira os adaptadores no Windows antes de continuar.",1);
        update_controls();return;
    }
    state=resumeCount?NEEDS_RESTORE:IDLE;
    if(!last.valid && profileLocked){
        // A user profile or its DPAPI key can become available after logon.
        // No default endpoint or alternate profile is used during this wait.
        state=IDLE;loginPending=1;retryAt=now()+1000;retryEnd=now()+30000;
        say(L"Aguardando o Windows liberar o perfil de início...",0);
        update_controls();return;
    }
    if(!last.valid){
        say(resumeCount?L"Sem perfil de início. Use Restaurar DNS e conecte uma vez.":L"Conecte uma vez para definir o perfil de inicialização.",resumeCount!=0);
        return;
    }
    // A successful profile also records its mode. Restore it only when
    // there is no separate preference, never on a conflicting explicit mode.
    if(modeMissing && !last.local && last.data.version>=2 && last.data.version<=GAME_SINGLE+2){
        modeMissing=0;options.mode=last.data.version-2;sel(MODE,options.mode);refresh();
    }
    if(resumeCount && (!profileSaved || last.local || last.data.version!=options.mode+2 ||
       resumeCount!=(two_links(options.mode)?2:1) || !same_path(last.guid,resumeJournal.net[0].guid) ||
       (resumeCount==2 && !same_path(last.lanGuid,resumeJournal.net[1].guid)))){
        refuse_resume();return;
    }
    if(options.mode==GAME_SINGLE && (last.local || last.data.version!=GAME_SINGLE+2)){
        say(L"Conecte uma vez para confirmar a rede e o modo sem placa virtual.",1);return;
    }
    if(two_links(options.mode) && last.data.version!=options.mode+2){
        say(L"Conecte manualmente uma vez para salvar os dois adaptadores de Jogos.",1);return;
    }
    if(!last.local && last.data.version>=2){
        U mode=last.data.version-2;
        if(mode!=options.mode){
            say(L"O modo mudou. Confira Proteção e conecte uma vez para salvar sua escolha.",1);return;
        }
    }
    sel(PROFILE,last.data.idx);
    fill_address(URL,last.data.url);
    SetWindowTextW(ctrl[IPS],last.data.ips);
    SetWindowTextW(ctrl[EDITOR],last.data.rules);
    state=IDLE;loginPending=1;
    if(!prepare(&probe.plan,0)){end_wait();update_controls();return;}
    loginAttempts=0;retryAt=now();retryEnd=retryAt+600000;
    say(resumeCount?L"Conferindo o backup da sessão interrompida...":L"Verificando a disponibilidade do último adaptador...",0);
    update_controls();
}
static void login_tick(void){
    if(!loginPending || leaving || state!=IDLE || now()<retryAt)return;
    if(!last.valid && profileLocked){
        if(!loginEnabled || registration()!=1 || now()>=retryEnd || !load_last()){
            if(loginEnabled && profileLocked && now()<retryEnd && registration()==1){
                retryAt=now()+2000;return;
            }
            end_wait();
            say(L"Perfil de início indisponível. Confira Opções e conecte manualmente uma vez.",1);
            if(!IsWindowVisible(mainwin))ShowWindow(mainwin,9);
            update_controls();return;
        }
        if(!unchanged_for_login()){refuse_resume();return;}
        loginPending=0;refresh();login_start();
        if(!loginPending){
            if(!IsWindowVisible(mainwin))ShowWindow(mainwin,9);
            update_controls();return;
        }
    }
    if(now()>=retryEnd){
        end_wait();sel(ADAPTER,-1);
        say(state==NEEDS_RESTORE?L"Tempo esgotado. Confira a placa e a VPN. Use Retomar ou Restaurar DNS.":L"Sem conexão após 10 min. Confira a placa, a VPN e o servidor em Conexão.",1);
        if(!IsWindowVisible(mainwin))ShowWindow(mainwin,9);
        update_controls();return;
    }
    if(loginAttempts++)refresh();
    if(!last.valid || !loginEnabled || !unchanged_for_login()){
        refuse_resume();return;
    }
    int idx=match_card(&last,cards,cardcount);
    sel(ADAPTER,idx);
    if(idx<0 || (two_links(options.mode) && !select_saved_lan(last.lanGuid))){
        retryAt=now()+login_backoff();
        if(loginAttempts==1 || loginAttempts==6 || loginAttempts==25)
            say(idx>=0?L"Aguardando a placa de rede salva para Jogos. O DNS não foi alterado.":
                two_links(options.mode)?L"Sem placa da X-VPN? Cancele a espera e use Jogos / X-VPN sem placa virtual em Proteção.":
                options.mode>=VPN_FULL && options.mode!=GAME_SINGLE?L"Aguardando o adaptador da X-VPN. Mantenha a VPN conectada.":
                L"Aguardando a placa de rede salva. O Brisa tentará novamente.",0);
        return;
    }
    if(!match_for_login(idx,selected_lan())){refuse_resume();return;}
    loginLaunching=1;begin_probe(1);
    if(state!=CHECKING && !(loginPending && retryAt>now())){
        end_wait();
        if(errorText && !IsWindowVisible(mainwin))ShowWindow(mainwin,9);
        update_controls();
    }
}
static void release_signals(void){
    if(guard)CloseHandle(guard);
    if(stopSignal)CloseHandle(stopSignal);
    if(readySignal)CloseHandle(readySignal);
    guard=stopSignal=readySignal=0;
}
static void stop_local(void){
    set_game_ipv4(0);
    retryingPath=0;pathRetryAt=pathRetryUntil=0;
    loginPending=loginLaunching=0;stop_engine();state=STOPPING;update_controls();
}
// A listener may still be held by a network component during logon.
// This branch runs before any change to the Windows adapter or UAC prompt.
static void login_listener_failed(Str reason){
    if(!loginLaunching || leaving || now()>=retryEnd || !unchanged_for_login()){
        say(reason,1);stop_local();return;
    }
    stop_engine();state=STOPPING;
    loginPending=1;retryAt=now()+login_backoff()+800;
    say(L"Porta local ainda indisponível. Nova tentativa automática sem mudar o DNS.",0);
    update_controls();
}
static void disconnect(void){
    retryingPath=0;pathRetryAt=pathRetryUntil=0;
    if(engine.plan.mode)set_paused(1);
    if(guard && stopSignal){
        SetEvent(stopSignal);state=REVERTING;say(L"Restaurando as configurações anteriores de DNS...",0);
        update_controls();
    }else{
        say(L"Encerrando o proxy local...",0);stop_local();
    }
}
static void probe_finished(void){
    int start=state==CHECKING;
    CloseHandle(probeThread);probeThread=0;
    Result *r=&probe.result;W ip[64];wide(ip,64,r->ip);
    latency=probe.ok?r->ms:-2;
    if(r->dest<0)wcopy(testText,COUNT(testText),L"Bloqueado por uma regra local.");
    else if(r->sign==NEXT_PAGE)wcopy(testText,COUNT(testText),L"Página de bloqueio do NextDNS detectada.");
    else if(r->sign==EMPTY_NEGATIVE)wcopy(testText,COUNT(testText),L"Bloqueio provável do Control D. A resposta negativa também pode ser um erro.");
    else if(r->block==DNS_BLOCK)wcopy(testText,COUNT(testText),L"Bloqueio informado pelo DNS.");
    else if(r->block==LIKELY_BLOCK)wcopy(testText,COUNT(testText),L"Bloqueio provável. O DNS retornou um endereço nulo.");
    else if(!probe.ok && r->code==0)wcopy(testText,COUNT(testText),L"Resposta válida, sem endereço do tipo solicitado.");
    else wsprintfW(testText,L"%s   ·   %s   ·   %d ms   %s%s",protocol(r->proto),rcode(r->code),r->ms,ip,
                  r->backup?L"  (reserva)":L"");
    if(r->dest>0){
        W msg[360],via[24];wide(via,24,presets[r->dest-1].key);wcopy(msg,360,testText);
        wsprintfW(testText,L"%s   ·   %s",via,msg);
    }
    if(start && probe.ok && probe.plan.mode>=VPN_FULL && !vpn_path(&probe.plan.primary,probe.plan.mode)){
        // Recheck between the upstream probe and the network helper.
        probe.ok=0;
    }
    if(start && loginLaunching && !leaving && !match_for_login(chosen,lanChosen)){
        refuse_resume();return;
    }
    if(start && loginLaunching && !probe.ok && !leaving && now()<retryEnd){
        state=IDLE;retryAt=now()+login_backoff()+600;
        say(L"O último DNS ainda não respondeu. Tentando novamente em instantes.",0);update_controls();return;
    }
    if(!start || !probe.ok || leaving){
        loginLaunching=loginPending=0;
        state=(pending()||readyOnce)?NEEDS_RESTORE:IDLE;
        if(start && !probe.ok)say(L"Falha no teste de example.com. O DNS foi mantido. Confira servidor, IPs e conexão.",1);
        else say(testText,!probe.ok);
        update_controls();return;
    }
    loginPending=0;readyOnce=0;
    // A retained adapter may already be sending to loopback. Allow the
    // local self-test only until the guard confirms the selected adapter.
    set_paused(engine.plan.mode!=0 || (loginLaunching && resumeCount));
    U listenerMask=localOnly?1:cards[chosen].mask;
    if(two_links(engine.plan.mode))listenerMask|=cards[lanChosen].mask;
    if(!start_engine(listenerMask,localOnly?5354:53)){
        login_listener_failed(localOnly?L"Não foi possível abrir 127.0.0.1:5354. Confira outros aplicativos.":
            L"A porta 53 não está disponível. Feche outros proxies DNS ou teste o modo local.");
        return;
    }
    if(!loopcheck(listenerMask,localOnly?5354:53)){
        login_listener_failed(L"O proxy falhou no teste de UDP ou TCP. O DNS da rede foi mantido.");return;
    }
    if(localOnly){
        state=ONLINE;readyOnce=1;say(L"Proxy em 127.0.0.1:5354. O DNS dos adaptadores não foi alterado.",0);connected();
    }else{
        state=APPLYING;say(L"Aguardando permissão do Windows para configurar o adaptador...",0);
        update_controls();
        guard=elevated(mainwin,cards+chosen,&stopSignal,&readySignal,engine.plan.mode,
            two_links(engine.plan.mode)?cards+lanChosen:0,loginLaunching && resumeCount);
        if(!guard){
            int show=loginLaunching && !leaving;
            release_signals();
            if(launchError==1223)say(loginLaunching && resumeCount?
                L"Permissão cancelada. Use Retomar para tentar de novo ou Restaurar DNS para sair do modo de recuperação.":
                L"Permissão cancelada. O DNS foi mantido. Tente conectar novamente quando quiser.",1);
            else if(launchError){
                W reason[150];wsprintfW(reason,L"O Windows não abriu o assistente de rede (erro %u). Tente conectar de novo.",launchError);
                say(reason,1);
            }else say(L"Não foi possível iniciar o assistente de rede. O DNS foi mantido.",1);
            if(show && !IsWindowVisible(mainwin))ShowWindow(mainwin,9);
            stop_local();return;
        }
    }
    update_controls();
}
static void restore_request(void){
    if(loginPending || (state!=IDLE && state!=NEEDS_RESTORE))return;
    if(!pending() && readyOnce){readyOnce=0;stop_local();return;}
    if(!pending()){say(L"Nenhum backup pendente. As configurações de rede foram mantidas.",0);state=IDLE;update_controls();return;}
    if(MessageBoxW(mainwin,L"Restaurar o DNS anterior nos adaptadores que ainda apontam para o Brisa?",TITLE,0x124)!=6)return;
    state=RECOVERING;update_controls();
    guard=elevated(mainwin,0,0,0,0,0,0);
    if(!guard){state=NEEDS_RESTORE;say(L"Restauração cancelada. O backup continua disponível.",1);update_controls();}
}
static void guard_finished(void){
    set_game_ipv4(0);
    U rc=999;GetExitCodeProcess(guard,&rc);release_signals();
    int recovery=state==RECOVERING;
    if(!recovery && engine.plan.mode)set_paused(1);
    if(rc==0 && !pending()){
        say(L"DNS anterior restaurado. O proxy foi desligado.",0);
    }else if(rc==11)say(L"Outra sessão já está gerenciando o DNS.",1);
    else if(rc==13)say(L"O adaptador mudou. Atualize a lista e tente novamente.",1);
    else if(rc==15)say(L"DNS anterior inacessível ou já local. Verifique as configurações do adaptador.",1);
    else if(rc==14 || rc==16)say(L"Não foi possível preparar a restauração. Nenhuma mudança aplicada.",1);
    else if(rc==18)say(L"Falha ao aplicar filtros. Confira a instalação do Edge se a exceção estiver ativa.",1);
    else if(rc==20)say(L"O backup ou o DNS mudou. Confira as placas e use Restaurar DNS.",1);
    else if(rc==19)say(L"Proteção interrompida. DNS anterior restaurado e sessão encerrada.",1);
    else if(rc==17)say(L"O Windows não confirmou a mudança. As configurações anteriores foram restauradas.",1);
    else say(L"Restauração pendente. Use Restaurar DNS ou verifique o adaptador no Windows.",1);
    if(loginLaunching && rc && !leaving && !IsWindowVisible(mainwin))ShowWindow(mainwin,9);
    if(pending() && (readyOnce || (!recovery && rc!=11 && rc!=13 && rc!=14 && rc!=15 && rc!=16 && rc!=18 && rc!=20))){
        readyOnce=1;
        // Preserve service when recovery failed, so loopback is still available.
        state=NEEDS_RESTORE;update_controls();
        if(leaving){
            leaving=0;ShowWindow(mainwin,9);
            MessageBoxW(mainwin,L"O Windows não confirmou a restauração. O proxy ainda está ativo. Use Restaurar DNS antes de sair.",TITLE,48);
        }
        return;
    }
    if(!recovery || readyOnce){readyOnce=0;stop_local();}
    else{state=pending()?NEEDS_RESTORE:IDLE;update_controls();}
}
static void tick(void){
    if(fastTimerEnd && (now()>=fastTimerEnd || (!loginPending && !loginLaunching))){
        SetTimer(mainwin,1,200,0);fastTimerEnd=0;
    }
    login_tick();monitor_session();
    if(retryingPath && state==ONLINE && !diagThread && !leaving && now()>=pathRetryAt){
        retryingPath=0;
        if(firstPath && pathRequired && loginLaunching)start_path_test();
    }
    if(diagThread && WaitForSingleObject(diagThread,0)==0){
        if(gameTest.active)finish_game_test();
        else if(pathOnly)finish_path_test();
        else finish_diagnostic();
    }
    if(geoThread && WaitForSingleObject(geoThread,0)==0){geo_finished();update_controls();}
    if(probeThread && WaitForSingleObject(probeThread,0)==0)probe_finished();
    if(guard && WaitForSingleObject(guard,0)==0)guard_finished();
    change_tick();
    if(state==APPLYING && readySignal && WaitForSingleObject(readySignal,0)==0){
        watch=(RouteWatch){0};
        state=ONLINE;readyOnce=1;
        W msg[400];wsprintfW(msg,L"%s  ·  %s  ·  teste inicial em %d ms. Minimize para continuar na bandeja.",
            cards[chosen].label,protocol(engine.plan.primary.proto),latency);
        if(engine.plan.mode){
            pathRequired=1;firstPath=1;retryingPath=0;
            pathRetryUntil=loginLaunching?now()+30000:0;
            start_path_test();
        }
        else{set_paused(0);say(msg,0);connected();update_controls();}
    }
    if(state==ONLINE && __atomic_load_n(&engine.broken,__ATOMIC_ACQUIRE)){
        disconnect();say(L"Falha no proxy. Desligando e restaurando a configuração anterior.",1);
    }
    if(state==STOPPING && !changeDNS.active && !diagThread && drained()){
        set_paused(0);pathRequired=firstPath=0;
        state=pending()?NEEDS_RESTORE:IDLE;readyOnce=0;
        if(loginPending){
            if(unchanged_for_login())state=IDLE;
            else refuse_resume();
        }
        if(!loginPending && localOnly && !errorText)say(L"Proxy local encerrado. O DNS da rede foi mantido.",0);
        update_controls();
    }
    if(!trayon && tray.cb && now()>=indicator.retry)tray_sync();
    if(leaving && (state==IDLE || (state==NEEDS_RESTORE && !readyOnce))){DestroyWindow(mainwin);return;}
    if(!IsWindowVisible(mainwin))return;
    if(page==3)history();
    if(page==4){
        AcquireSRWLockExclusive(&statslock);U rev=stats.count;ReleaseSRWLockExclusive(&statslock);
        if(rev!=rankRevision)invalidate();
    }
    if(page==0 && state==ONLINE && stats_changed()){
        for(int i=0;i<4;i++){
            Rect area=rect(306+i*203,598,129,40);InvalidateRect(mainwin,&area,0);
        }
    }
}
static void quit_request(void){
    if(changeDNS.active){say(L"Aguarde o teste do serviço para sair.",1);return;}
    if(diagThread){say(L"Aguarde o fim do diagnóstico para sair.",1);return;}
    if(state==NEEDS_RESTORE && readyOnce){
        if(MessageBoxW(mainwin,L"A restauração ainda está pendente. Se sair agora, a resolução de nomes pode parar. Sair mesmo assim?",TITLE,0x134)!=6)return;
        stop_local();
    }
    leaving=1;
    if(state==ONLINE || state==APPLYING)disconnect();
    if(state==IDLE || state==NEEDS_RESTORE)DestroyWindow(mainwin);
}
static void command(int id,int code){
    if(id==URL || id==SVURL){
        if(code==0x300)address_changed(id);
        if(code==0x200)finish_paste(id);
    }
    if(id==DEVICE && code==0x300){reset_test();return;}
    if(id==SVTEMPLATE && code==1){service_template();return;}
    if(id==SAVEDLIST && (code==1 || code==2)){
        int row=(int)SendMessageW(ctrl[SAVEDLIST],0x188,0,0);
        if(code==1){display_service(row);update_controls();}
        else if(saved_unchanged())use_service(row);
        return;
    }
    if(id==MODE && code==1){change_mode();return;}
    if(id==CAPACITY && code==1){set_capacity();return;}
    if(id==RANKFILTER && code==1){invalidate();return;}
    if(id==TYPE && code==1){reset_test();return;}
    if(id==PROFILE && code==1){setpreset();return;}
    if((id==URL||id==IPS||id==DOMAIN||id==EDITOR) && code==0x300){reset_test();return;}
    if(code || leaving)return;
    if(id>=QUICK1 && id<=QUICK4){use_service(quickOffset+id-QUICK1);return;}
    if(id>=MENU_BASE && id<MENU_BASE+SERVICE_LIMIT){use_service(id-MENU_BASE);return;}
    if(id>=HOME && id<=LOG){goto_page(id-1);if(id==LOG)history();return;}
    switch(id){
    case BOOK_LINK:case MYDNS:goto_page(7);say(bookLocked?L"Lista inacessível. Atalhos em modo leitura.":L"Escolha um serviço ou crie um novo. Salvar coloca o atalho em primeiro lugar.",bookLocked);break;
    case MOREQUICK:quickOffset+=QUICK_COUNT;update_controls();break;
    case SVNEW:display_service(-1);update_controls();SetFocus(ctrl[SVNAME]);say(L"Informe o nome e escolha um modelo ou cole o endereço do DNS.",0);break;
    case SVNEXT:new_nextdns();break;
    case PCNAME:case CLEARPC:case SVPCNAME:case SVCLEARPC:
        if(!loginPending && !changeDNS.active &&
           ((id>=SVPCNAME && !bookLocked) || (id<SVPCNAME && state==IDLE)))device_action(id);
        break;
    case SVFROM:copy_active_service();break;
    case SVDELETE:case SVSAVE:change_list(id==SVDELETE);break;
    case SVUSE:if(saved_unchanged())use_service(editing);else say(L"Salve as alterações do serviço antes de usá-lo.",1);break;
    case GAMECHECK:game_diagnostic();break;
    case GAME_PREP:prepare_game();break;
    case GAME_IPV4:toggle_game_ipv4();break;
    case MODE_LINK:case SECURITY:goto_page(6);break;
    case EDGE_DNS:
        if(state!=IDLE || loginPending || options.mode==GAME_PAIR)break;
        if(!edgeFound){say(L"Edge estável não localizado em Arquivos de Programas. A exceção está indisponível.",1);break;}
        {
            U next=!edgeEnabled;
            if(!putval(HKCU,L"EdgeDoH1",&next,sizeof next,0)){say(L"Não foi possível salvar a preferência do Edge.",1);break;}
            edgeEnabled=next;update_controls();invalidate();
            say(next?L"Exceção para o DNS próprio do Edge ativada. As consultas diretas ficam fora do Brisa.":
                L"Exceção removida. Para usar o Brisa, desative o DNS seguro próprio no Edge.",0);
        }
        break;
    case THEME:toggle_theme();break;
    case FULL:toggle_full();break;
    case CACHEBTN:
        if(state==IDLE){options.cache^=1;save_options();update_controls();}
        break;
    case EMPTYCACHE:flush_cache();say(L"Cache do Brisa esvaziado.",0);break;
    case IMPORTFILE:case EXPORTFILE:transfer_profile(id==IMPORTFILE);break;
    case DIAG:if(is_paused())start_path_test();else begin_diagnostic();break;
    case RANK:goto_page(4);break;
    case SETTINGS:
        if(!loginBusy){
            loginBusy=1;check_registration();
            if(!loginPending && !last.valid && (loginEnabled || loginMoved))load_last();
            loginBusy=0;
        }
        goto_page(5);break;
    case FIX_LOGIN:
        if(loginBusy || loginPending || loginLaunching || diagThread || geoThread ||
           changeDNS.active || (state!=IDLE && state!=ONLINE) || (!loginEnabled && !loginMoved))break;
        loginBusy=1;
        if(MessageBoxW(mainwin,L"Registrar esta cópia do Brisa para a sua conta e refazer a tarefa de entrada? O último perfil conectado será preservado. Se o Agendador recusar, o Brisa usará a inicialização padrão.",TITLE,0x124)==6){
            if(last.valid && !profileSaved && !store_last())say(L"Não foi possível guardar o perfil. A configuração de início foi mantida.",1);
            else if(!repair_registration())say(L"Reparo incompleto. Confira a tarefa Brisa DNS e as permissões da conta.",1);
            else if(profileLocked)say(L"Início reparado. O perfil está indisponível. Reconecte manualmente.",1);
            else if(!last.valid)say(L"Início reparado. Conecte uma vez para guardar o DNS e o adaptador.",0);
            else say(fastLogin?L"Tarefa verificada. Use Testar agora quando estiver desconectado.":
                L"Início padrão registrado. Confira Brisa DNS em Aplicativos de inicialização do Windows.",0);
        }
        loginBusy=0;update_controls();break;
    case TRY_LOGIN:
        if(loginBusy || !loginEnabled || !profileSaved || !last.valid || state!=IDLE ||
           loginPending || loginLaunching || diagThread || geoThread || changeDNS.active)break;
        loginBusy=1;
        if(MessageBoxW(mainwin,L"Conectar agora usando o perfil do login? Isso recarrega o último servidor, regras e adaptador salvos e substitui edições pendentes. O Windows pode pedir permissão.",TITLE,0x124)==6){
            loginBusy=0;goto_page(0);refresh();login_start();login_tick();
        }
        loginBusy=0;update_controls();break;
    case AUTO_OPEN:
        if(loginEnabled && !loginBusy && !loginPending && !loginLaunching && !changeDNS.active &&
           (state==IDLE || state==ONLINE)){toggle_open_pref();update_controls();}
        break;
    case BACKGROUND:case ALERTS:toggle_tray_pref(id);update_controls();break;
    case STARTUP:
        if(loginBusy || loginPending || loginLaunching || diagThread || geoThread || changeDNS.active ||
           (state!=IDLE && state!=ONLINE))break;
        loginBusy=1;change_login();loginBusy=0;update_controls();break;
    case FAST_LOGIN:
        if(loginEnabled && !loginBusy && !fastLogin && !loginPending && !loginLaunching && !changeDNS.active &&
           (state==IDLE || state==ONLINE)){
            loginBusy=1;int prioritized=prioritize_login();loginBusy=0;
            if(prioritized)say(L"Início prioritário ativado pelo Agendador de Tarefas desta conta.",0);
            else say(L"Não foi possível agendar. O início padrão com prioridade alta na abertura foi mantido.",1);
            update_controls();
        }
        break;
    case RESUME:
        choices.resume=!choices.resume;
        if(!settings_save()){choices.resume=!choices.resume;say(L"Falha ao salvar a preferência.",1);}
        else say(choices.resume?L"O registro será ligado na próxima abertura.":L"Nas próximas aberturas, o registro começará desligado.",0);
        switch_labels();break;
    case DETAIL:details(0);break;
    case MARK_PAGE:mark_page();break;
    case RANK_RESET:
        if(MessageBoxW(mainwin,L"Apagar o histórico, os IPs marcados e os totais da sessão? A conexão será mantida.",TITLE,0x124)==6){
            session_reset();history();invalidate();say(L"Histórico e estatísticas da sessão zerados.",0);
        }
        break;
    case GEO:if(options.mode<VPN_FULL)details(1);break;
    case EGRESS:if(options.mode<VPN_FULL)egress_country();break;
    case LATEST:{
        LVItem mark={.maskstate=3};
        SendMessageW(ctrl[HIST],0x102b,(Q)-1,(I)&mark);
        if(displayed)SendMessageW(ctrl[HIST],0x1013,displayed-1,0);
        break;
    }
    case EXITAPP:quit_request();break;
    case OPENAPP:ShowWindow(mainwin,9);SetForegroundWindow(mainwin);break;
    case CHOOSE:goto_page(1);break;
    case RECOVER:restore_request();break;
    case CONNECT:
        if(changeDNS.active){say(L"Aguarde o fim da troca de DNS.",1);break;}
        if(diagThread){say(L"Aguarde o fim do diagnóstico.",1);break;}
        if(loginPending && state==IDLE){
            end_wait();say(state==NEEDS_RESTORE?L"Retomada cancelada. O backup foi mantido.":L"Reconexão cancelada nesta sessão.",0);update_controls();
        }else if(can_resume()){
            if(MessageBoxW(mainwin,L"Retomar o último perfil salvo e conferir o backup dos adaptadores? As edições pendentes serão substituídas.",TITLE,0x124)==6){
                refresh();login_start();login_tick();
            }
        }else if(state==ONLINE)disconnect();
        else begin_probe(1);
        break;
    case TEST:begin_probe(0);break;
    case REFRESH:refresh();say(L"Lista de adaptadores atualizada.",0);break;
    case CHECKRULES:
        if(prepare(&probe.plan,1)){
            W m[100];wsprintfW(m,L"Regras válidas  ·  %d de %d.",probe.plan.count,MAXRULE);say(m,0);
        }break;
    case SAVE:case SAVERULES:
        if(prepare(&probe.plan,0)){
            if(savepref())say(L"Servidor e regras salvos para este usuário do Windows.",0);
            else say(L"Falha ao salvar. As configurações permanecem nesta sessão.",1);
        }break;
    case RECORD:
        if(!stats.ring && !resize_history(choices.index)){say(L"Memória insuficiente para o histórico.",1);break;}
        clear_history(!stats.record);SetWindowTextW(ctrl[RECORD],stats.record?L"Parar registro":L"Registrar consultas");
        say(stats.record?L"Registro em memória ativado. Parar o registro também limpa o histórico.":L"Registro desativado. Histórico apagado e totais da sessão mantidos.",0);
        history();break;
    case CLEAR:clear_history(stats.record);history();say(L"Histórico apagado. Para zerar os totais, abra Rankings.",0);break;
    }
}
static I window_proc(H w,U m,Q wp,I lp){
    if(traymsg && m==(U)traymsg){tray_add();return 0;}
    switch(m){
    case 0x8021:
        // A manual launch can win the single-instance mutex just before
        // Windows fires our logon action. Accept the event at most once.
        if(!loginTried && loginEnabled && !loginBusy && !loginArgument && !changeDNS.active &&
           !diagThread && !geoThread && !leaving && (state==IDLE || can_resume()) && registration()==1){
            refresh();login_start();login_tick();
        }
        return 0;
    case 0x55:return 2;
    case 0x4e:{
        Notice *h=(Notice*)lp;
        if(h && h->id==HIST && h->code==-177){cell_text((DisplayInfo*)lp);return 0;}
        if(h && h->id==HIST && h->code==-3 && !loadingRows){details(0);return 0;}
        break;
    }
    case 0x14:return 1;
    case 0xf:redraw(w);return 0;
    case 0x2b:draw_button((Draw*)lp);return 1;
    case 0x133:case 0x134:case 0x135:case 0x138:
        SetBkColor((H)wp,PAPER);SetTextColor((H)wp,INK);return (I)white;
    case 0x111:command((int)(wp&65535),(wp>>16)&65535);return 0;
    case 0x113:tick();return 0;
    case 0x5:
        if(wp==1 && trayon){ShowWindow(w,0);release_pixels();}
        return 0;
    case 0x8020:
        if(lp==0x202||lp==0x203||lp==0x405)command(OPENAPP,0);
        if(lp==0x205){
            Point pos;GetCursorPos(&pos);H menu=CreatePopupMenu();
            AppendMenuW(menu,1,0,tray_caption(session_view()));
            AppendMenuW(menu,0,OPENAPP,L"Abrir Brisa DNS");
            menu_services(menu);
            if(state==ONLINE)AppendMenuW(menu,changeDNS.active || diagThread?1:0,CONNECT,L"Desconectar");
            else if(state==IDLE)AppendMenuW(menu,geoThread?1:0,CONNECT,loginPending?L"Cancelar reconexão":L"Conectar");
            AppendMenuW(menu,trayPrefs.alerts?8:0,ALERTS,L"Notificações");
            AppendMenuW(menu,0,EXITAPP,L"Sair");SetForegroundWindow(w);
            TrackPopupMenu(menu,2,pos.x,pos.y,0,w,0);DestroyMenu(menu);PostMessageW(w,0,0,0);
        }
        return 0;
    case 0x10:quit_request();return 0;
    case 0x11:return 1; // WM_QUERYENDSESSION can still be cancelled.
    case 0x16: // WM_ENDSESSION
        if(wp){
            leaving=1;loginPending=loginLaunching=0;
            if(stopSignal)SetEvent(stopSignal);
            if(guard)WaitForSingleObject(guard,3000);
        }
        return 0;
    case 2:release_pixels();if(trayon)Shell_NotifyIconW(2,&tray);tray.cb=0;trayon=0;PostQuitMessage(0);return 0;
    }
    return DefWindowProcW(w,m,wp,lp);
}
uintptr_t __stack_chk_guard;
__attribute__((noreturn, no_stack_protector)) void __stack_chk_fail(void){ExitProcess(0xc0000409);}
__attribute__((no_stack_protector)) void start(void){
    if(BCryptGenRandom(0,(byte*)&__stack_chk_guard,sizeof __stack_chk_guard,2)!=0)ExitProcess(7);
    SetDefaultDllDirectories(0x800);
    int argc=0;W **argv=CommandLineToArgvW(GetCommandLineW(),&argc);
    int resume=argc>1 && weq(argv[1],L"--resume");
    int applying=resume || (argc>1 && weq(argv[1],L"--apply"));
    if((argc==7 || argc==9) && applying && weq(argv[argc-1],L"--edge")){
        edgeEnabled=1;argc--;
    }
    if(((argc==5 && !resume) || argc==6 || argc==8) && applying){
        U pid=decimal(argv[2]);if(!pid)ExitProcess(14);
        if(argc==6 && !weq(argv[5],L"0") && !weq(argv[5],L"1") && !weq(argv[5],L"2") && !weq(argv[5],L"5"))ExitProcess(14);
        if(argc==8 && !weq(argv[5],L"3") && (!weq(argv[5],L"4") || edgeEnabled))ExitProcess(14);
        ExitProcess(helper(argv[3],pid,decimal(argv[4]),argc>=6?decimal(argv[5]):0,
            argc==8?argv[6]:0,argc==8?decimal(argv[7]):0,resume));
    }
    if(applying)ExitProcess(14);
    if(argc==2 && weq(argv[1],L"--restore"))ExitProcess(helper(0,0,0,0,0,0,0));
    int quietTest=argc==2 && weq(argv[1],L"--autoteste-ci");
    byte wsa[512];
    if(WSAStartup(0x202,wsa)){if(quietTest)ExitProcess(2);MessageBoxW(0,L"Falha ao iniciar o Winsock.",TITLE,16);ExitProcess(2);}
    int line=selftest();
    if(quietTest && line)ExitProcess(3);
    if(!line && argc==2 && (quietTest || weq(argv[1],L"--autoteste"))){
        W id[770]=L"c2ke6y";
        int assets=nextdns_url(id) && weq(id,L"https://dns.nextdns.io/c2ke6y");
        W device[DEVICE_CAP];
        assets=assets && with_device(id,L"PC de João") &&
            weq(id,L"https://dns.nextdns.io/c2ke6y/PC%20de%20Jo%C3%A3o") &&
            extract_device(id,device) && weq(device,L"PC de João") &&
            with_device(id,L"") && weq(id,L"https://dns.nextdns.io/c2ke6y");
        H module=GetModuleHandleW(0);
        for(int j=1;j<=7;j++)if(!LoadIconW(module,WINID(j)))assets=0;
        if(quietTest){
            instance=module;
            if(!assets || !pixels(201,1624*432*3) || !pixels(202,1624*432*3) ||
               !pixels(201,1624*432*3) || !pixels(203,IC_COUNT*4096))ExitProcess(5);
            release_pixels();
            if(!pixels(202,1624*432*3) || !pixels(203,IC_COUNT*4096))ExitProcess(5);
            release_pixels();
        }
        if(!assets){
            MessageBoxW(0,L"Falha ao conferir os ícones ou o modelo NextDNS. Extraia novamente o aplicativo.",TITLE,16);
            ExitProcess(4);
        }
        int ok=start_engine(1,5354) && loopcheck(1,5354);
        stop_engine();
        for(int j=0;j<100 && !drained();j++)Sleep(20);
        if(quietTest)ExitProcess(ok?0:4);
        MessageBoxW(0,ok?L"Rankings, formato de nome no NextDNS, ícones e proxy local em 127.0.0.1:5354 aprovados (UDP e TCP). Nenhum adaptador alterado.":L"Falha no teste local. Confira se a porta 5354 está livre. Nenhum adaptador alterado.",TITLE,ok?64:16);
        ExitProcess(ok?0:4);
    }
    if(line){
        W s[200];wsprintfW(s,L"Falha no teste interno, linha %d. DNS preservado.",line);
        MessageBoxW(0,s,TITLE,16);ExitProcess(3);
    }
    int plainOpen=argc==1;
    loginArgument=argc==2 && same_path(argv[1],L"--login");
    if(argv)LocalFree(argv);
    H single=CreateMutexW(0,1,L"Local\\BrisaDNS.UI.v1");
    if(!single || GetLastError()==183){
        H previous=FindWindowW(L"BrisaDNS.Native",TITLE);
        if(loginArgument){
            for(int i=0;single && !previous && i<40;i++){
                Sleep(50);previous=FindWindowW(L"BrisaDNS.Native",TITLE);
            }
            if(single && previous)PostMessageW(previous,0x8021,0,0);
            ExitProcess(0);
        }
        if(previous){
            PostMessageW(previous,0x111,OPENAPP,0);SetForegroundWindow(previous);ExitProcess(0);
        }
        MessageBoxW(0,L"O Brisa DNS já está aberto. Confira o ícone ao lado do relógio.",TITLE,64);ExitProcess(0);
    }
    // Boost only synchronous initialization. Drop priority before UAC,
    // waiting for the network or processing any normal DNS traffic.
    int boosted=loginArgument && SetPriorityClass(GetCurrentProcess(),0x80);
    SetProcessDPIAware();
    U cc[2]={8,1};if(!InitCommonControlsEx(cc))ExitProcess(8);
    instance=GetModuleHandleW(0);
    H dc=GetDC(0);int dpi=GetDeviceCaps(dc,88);ReleaseDC(0,dc);
    int screenW=GetSystemMetrics(0),screenH=GetSystemMetrics(1);
    scale=MIN(dpi*100/96,MIN((screenW-34)*100/WIDTH,(screenH-102)*100/HEIGHT));
    if(scale<50)scale=50;
    load_options();
    for(int i=0;i<COUNT(font);i++)font[i]=make_font(i);
    white=CreateSolidBrush(PAPER);
    Class wc={.style=3,.proc=window_proc,.inst=instance,.icon=LoadIconW(instance,WINID(1)),.cursor=LoadCursorW(0,WINID(32512)),.name=L"BrisaDNS.Native"};
    if(!RegisterClassW(&wc))ExitProcess(4);
    Rect box=rect(0,0,WIDTH,HEIGHT);AdjustWindowRectEx(&box,STYLE,0,0);
    int width=box.r-box.l,height=box.b-box.t;
    mainwin=CreateWindowExW(0,wc.name,TITLE,STYLE,(screenW-width)/2,(screenH-height)/2-10,width,height,0,0,instance,0);
    if(!mainwin){MessageBoxW(0,L"Não foi possível iniciar a janela.",TITLE,16);ExitProcess(5);}
    controls();apply_palette();traymsg=RegisterWindowMessageW(L"TaskbarCreated");
    if(loginArgument){
        if(loginEnabled)login_start();
        else say(L"Início sem vínculo com esta cópia. Abra Opções e confira a configuração de início.",1);
    }else if(plainOpen && loginEnabled && reconnectOpen && (last.valid || profileLocked)){
        // Some startup shortcuts omit --login. Keep this window visible.
        login_start();
        if(loginPending && last.valid){
            retryAt=now()+2000;
            say(L"Reconectando ao último DNS. Clique em Cancelar para abrir sem conectar.",0);
        }
    }else if(plainOpen && loginEnabled && !last.valid && state==IDLE){
        say(L"Início ativo, mas sem perfil salvo. Conecte manualmente uma vez.",1);
    }else if(plainOpen && loginMoved && state==IDLE){
        say(L"Esta cópia está em outra pasta. Confira Opções e use Reparar início.",1);
    }
    tray_add();
    if(loginPending)fastTimerEnd=now()+4000;
    if(!SetTimer(mainwin,1,loginPending?50:200,0))ExitProcess(6);
    if(boosted)SetPriorityClass(GetCurrentProcess(),0x20);
    login_tick();
    if(!start_hidden()){ShowWindow(mainwin,5);UpdateWindow(mainwin);}
    Msg msg;
    while(GetMessageW(&msg,0,0,0)>0){
        if(msg.msg==0x100 && (msg.wp==0x7a || (msg.wp==27 && full))){
            if(!(msg.lp&0x40000000))toggle_full();
            continue;
        }
        if(!IsDialogMessageW(mainwin,&msg)){TranslateMessage(&msg);DispatchMessageW(&msg);}
    }
    if(stopSignal)SetEvent(stopSignal);
    ExitProcess(0);
}

#ifdef __MINGW32__
// Mantém uma realocação de imagem mesmo quando todas as instruções são relativas.
static void (*const entry_reference)(void) __attribute__((used))=start;
#endif
