unsafe extern "C" fn perform_probe(mut param: *mut u8) -> u32 {
    { param; };
    let mut q: [u8; 300] = unsafe { core::mem::zeroed::<[u8; 300]>() };
    let mut a: [u8; 65535] = unsafe { core::mem::zeroed::<[u8; 65535]>() };
    let mut n: i32 = makequery((&raw mut q as *mut u8), (&raw mut g_probe.name as *mut i8), g_probe.type_, 20842i32);
    let mut k: i32 = resolve((&raw mut g_probe.plan), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 1i32, (&raw mut g_probe.result));
    g_probe.ok = (((((k > 0i32) && (g_probe.result.code == 0i32)) && !((g_probe.result.block != 0))) && ((g_probe.result.ip[0usize] as i32) != 0)) as i32);
    return 0u32;
}

unsafe fn begin_probe(mut connectNow: i32) {
    if ((((g_readyOnce != 0) || !(g_diagThread).is_null()) || !(g_geoThread).is_null()) || ((g_loginPending != 0) && !((g_loginLaunching != 0)))) {
        return ;
    }
    if ((connectNow != 0) && !((g_loginLaunching != 0))) {
        g_loginTried = 1i32;
    }
    if ((g_state != IDLE) && ((connectNow != 0) || (g_state != NEEDS_RESTORE))) {
        return ;
    }
    if !((prepare((&raw mut g_probe.plan), 0i32) != 0)) {
        return ;
    }
    let mut local_card: i32 = current(ADAPTER);
    if !((protect_plan((&raw mut g_probe.plan), local_card, connectNow) != 0)) {
        if (((g_loginLaunching != 0) && (g_options.mode >= (VPN_FULL as u32))) && (now() < g_retryEnd)) {
            g_retryAt = ((now() + (login_backoff() as u64)) + 600u64);
            say((if (g_options.mode == (GAME_SINGLE as u32)) { w!("Aguardando a rota do DNS na rede salva.") } else { w!("Aguardando a rota do DNS pela X-VPN. Nenhuma consulta enviada.") }), 0i32);
        }
        return ;
    }
    g_probe.type_ = 1i32;
    if (connectNow != 0) {
        g_chosen = current(ADAPTER);
        if ((g_chosen < 0i32) || (g_chosen > g_cardcount)) {
            return ;
        }
        g_localOnly = ((g_chosen == g_cardcount) as i32);
        if (!((g_localOnly != 0)) && (!((g_loginLaunching != 0)) || ((g_probe.plan.mode != 0) && (g_last.data.version < 2u32)))) {
            if (g_loginLaunching != 0) {
                g_loginPending = 0i32;
            }
            let mut prompt: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
            if (g_probe.plan.mode == GAME_SINGLE) {
                wsprintfW((&raw mut prompt as *mut u16), w!("Usar %s em %s sem placa virtual?\n\nO Brisa usa apenas o DNS escolhido por HTTPS ou TLS. O Windows testa nomes aleatórios em example.com. Os filtros restringem DNS externo e IPv6 público no PC.\n\nA X-VPN controla o túnel por aplicativo. Mantenha o Brisa na VPN. Sem placa virtual, o Brisa não detecta a queda da VPN. Até na conexão automática, seu provedor de DNS poderá ver o IP da operadora se a VPN não proteger o Brisa. O jogo excluído usará a saída direta.\n\nContinuar?"), (&raw mut g_selectedHost as *mut u16), (&raw mut g_cards[g_chosen as usize].label as *mut u16));
            } else {
                if (g_probe.plan.mode == GAME_PAIR) {
                    wsprintfW((&raw mut prompt as *mut u16), w!("Usar %s para as duas redes?\n\nVPN    %s\nRede direta do jogo    %s\n\nO Brisa usará o servidor escolhido pelo túnel, sem impor filtros globais de DNS ou IPv6. Outros apps podem usar DNS próprio. O jogo excluído pode ver seu IP da operadora. O Windows testará nomes aleatórios em example.com.\n\nContinuar?"), (&raw mut g_selectedHost as *mut u16), (&raw mut g_cards[g_chosen as usize].label as *mut u16), (&raw mut g_cards[g_lanChosen as usize].label as *mut u16));
                } else {
                    if (g_probe.plan.mode == VPN_SPLIT) {
                        wsprintfW((&raw mut prompt as *mut u16), w!("Usar %s pelo túnel da X-VPN?\n\nAdaptador virtual    %s\nRede direta    %s\n\nAs duas interfaces usarão o DNS local do Brisa até desconectar. O jogo excluído na X-VPN poderá mostrar seu IP da operadora. Mantenha o Brisa dentro da VPN.\n\nOs filtros restringem DNS externo e IPv6 público em todo o PC. O Windows testará nomes aleatórios em example.com. Continuar?"), (&raw mut g_selectedHost as *mut u16), (&raw mut g_cards[g_chosen as usize].label as *mut u16), (&raw mut g_cards[g_lanChosen as usize].label as *mut u16));
                    } else {
                        wsprintfW((&raw mut prompt as *mut u16), w!("O Brisa vai testar %s e direcionar o DNS de %s para o proxy local até você desconectar ou sair.\n\n%sContinuar?"), (&raw mut g_selectedHost as *mut u16), (&raw mut g_cards[g_chosen as usize].label as *mut u16), (if (g_probe.plan.mode == VPN_FULL) { w!("X-VPN requer o Kill Switch do sistema e o túnel completo. O Brisa bloqueia saídas DNS comuns, IPs DoH conhecidos e IPv6 público no PC durante a sessão. Pode interromper conexões. O Windows testará um nome aleatório em example.com.\n\n") } else { (if (g_probe.plan.mode != 0) { w!("Só o servidor escolhido será usado pelo Brisa. Filtros temporários restringem as portas 53 e 853 e IPs DoH conhecidos para o PC. O Windows testará um nome aleatório em example.com. HTTPS de outros apps pode escapar.\n\n") } else { (if (g_probe.plan.primary.proto == PLAIN) { w!("O protocolo selecionado não usa criptografia.\n\n") } else { w!("") }) }) }));
                    }
                }
            }
            if ((has_filters(g_probe.plan.mode) != 0) && (g_edgeEnabled != 0)) {
                let mut k: i32 = 0i32;
                while (prompt[k as usize] != 0) {
                    k += 1;
                }
                wcopy(((&raw mut prompt as *mut u16)).wrapping_offset((k as isize)), (((2048u64 / 2u64) as i32) - k), w!("\n\nExceção ativa para o DNS próprio do Edge. Suas consultas diretas ficam fora do Brisa."));
            }
            if (MessageBoxW(g_mainwin, (&raw mut prompt as *mut u16), w!("Brisa DNS"), 292u32) != 6i32) {
                return ;
            }
            if (g_loginLaunching != 0) {
                g_loginPending = 1i32;
            }
        }
        remember_attempt();
        g_engine.plan = g_probe.plan;
        g_engine.plan.cache = (g_options.cache as i32);
        g_probe.plan.count = 0i32;
        slice((&raw mut g_probe.name as *mut i8), ((256u64 / 1u64) as i32), cstr!("example.com"), len(cstr!("example.com")));
        g_state = CHECKING;
    } else {
        let mut domainText: [u16; 256] = unsafe { core::mem::zeroed::<[u16; 256]>() };
        GetWindowTextW(g_ctrl[DOMAIN as usize], (&raw mut domainText as *mut u16), 256i32);
        if (!((to_ascii_text((&raw mut g_probe.name as *mut i8), 256i32, (&raw mut domainText as *mut u16)) != 0)) || !((domain((&raw mut g_probe.name as *mut i8)) != 0))) {
            say(w!("Informe um domínio como example.com, sem protocolo nem barra."), 1i32);
            return ;
        }
        g_probe.type_ = (if (current(TYPE) == 0i32) { 1i32 } else { 28i32 });
        g_state = PROBING;
    }
    reset_test();
    say(w!("Consultando o servidor selecionado..."), 0i32);
    g_probeThread = thread((perform_probe as *const () as *mut u8), core::ptr::null_mut::<u8>());
    if !(!(g_probeThread).is_null()) {
        g_state = (if (g_readyOnce != 0) { NEEDS_RESTORE } else { IDLE });
        if ((g_loginLaunching != 0) && (now() < g_retryEnd)) {
            g_retryAt = ((now() + (login_backoff() as u64)) + 1000u64);
            say(w!("Tentando iniciar o teste do servidor novamente."), 0i32);
        } else {
            say(w!("Não foi possível iniciar o teste."), 1i32);
        }
    }
    update_controls();
}

unsafe fn pending() -> i32 {
    let mut b: Backup = unsafe { core::mem::zeroed::<Backup>() };
    return ((original((&raw mut b)) != 0i32) as i32);
}

static mut g_resumeJournal: Backup = unsafe { core::mem::zeroed::<Backup>() };

static mut g_resumeCount: i32 = 0;

unsafe fn unchanged_for_login() -> i32 {
    let mut currentJournal: Backup = unsafe { core::mem::zeroed::<Backup>() };
    let mut n: i32 = original((&raw mut currentJournal));
    return ((((n >= 0i32) && (n == g_resumeCount)) && (identical(((&raw mut currentJournal) as *mut u8), ((&raw mut g_resumeJournal) as *mut u8), (((n as u64) * (core::mem::size_of::<Snapshot>() as u64)) as u32)) != 0)) as i32);
}

unsafe fn match_for_login(mut idx: i32, mut lan: i32) -> i32 {
    if !((unchanged_for_login() != 0)) {
        return 0i32;
    }
    if !((g_resumeCount != 0)) {
        return 1i32;
    }
    return (((((idx >= 0i32) && (idx < g_cardcount)) && (resumable((&raw mut g_resumeJournal.net as *mut Snapshot), ((&raw mut g_cards as *mut Card)).wrapping_offset((idx as isize))) != 0)) && ((g_resumeCount == 1i32) || (((lan >= 0i32) && (lan < g_cardcount)) && (resumable(((&raw mut g_resumeJournal.net as *mut Snapshot)).wrapping_offset((1isize)), ((&raw mut g_cards as *mut Card)).wrapping_offset((lan as isize))) != 0)))) as i32);
}

unsafe fn end_wait() {
    ({ let __slot = &raw mut g_loginPending; *__slot = ({ let __slot = &raw mut g_loginLaunching; *__slot = 0i32; *__slot }); *__slot });
    g_state = (if (pending() != 0) { NEEDS_RESTORE } else { IDLE });
}

unsafe fn refuse_resume() {
    end_wait();
    say(w!("O backup, a placa ou o DNS mudou. Confira a rede e use Restaurar DNS."), 1i32);
    if ((!((g_leaving != 0)) && (g_trayon != 0)) && !((IsWindowVisible(g_mainwin) != 0))) {
        ShowWindow(g_mainwin, 9i32);
    }
    update_controls();
}

unsafe fn login_start() {
    if (((((((!((g_loginEnabled != 0)) || ((g_state != IDLE) && (g_state != NEEDS_RESTORE))) || (g_readyOnce != 0)) || !(g_guard).is_null()) || (g_loginBusy != 0)) || (g_leaving != 0)) || (g_loginPending != 0)) || (g_loginLaunching != 0)) {
        return ;
    }
    g_loginTried = 1i32;
    g_resumeCount = original((&raw mut g_resumeJournal));
    if (g_resumeCount < 0i32) {
        g_state = NEEDS_RESTORE;
        say(w!("Backup de DNS ilegível. Confira os adaptadores no Windows antes de continuar."), 1i32);
        update_controls();
        return ;
    }
    g_state = (if (g_resumeCount != 0) { NEEDS_RESTORE } else { IDLE });
    if (!((g_last.valid != 0)) && (g_profileLocked != 0)) {
        g_state = IDLE;
        g_loginPending = 1i32;
        g_retryAt = (now() + 1000u64);
        g_retryEnd = (now() + 30000u64);
        say(w!("Aguardando o Windows liberar o perfil de início..."), 0i32);
        update_controls();
        return ;
    }
    if !((g_last.valid != 0)) {
        say((if (g_resumeCount != 0) { w!("Sem perfil de início. Use Restaurar DNS e conecte uma vez.") } else { w!("Conecte uma vez para definir o perfil de inicialização.") }), ((g_resumeCount != 0i32) as i32));
        return ;
    }
    if ((((g_modeMissing != 0) && !((g_last.local != 0))) && (g_last.data.version >= 2u32)) && (g_last.data.version <= ((GAME_SINGLE + 2i32) as u32))) {
        g_modeMissing = 0i32;
        g_options.mode = (g_last.data.version - 2u32);
        sel(MODE, (g_options.mode as i32));
        refresh();
    }
    if ((g_resumeCount != 0) && (((((!((g_profileSaved != 0)) || (g_last.local != 0)) || (g_last.data.version != (g_options.mode + 2u32))) || (g_resumeCount != (if (two_links((g_options.mode as i32)) != 0) { 2i32 } else { 1i32 }))) || !((same_path((&raw mut g_last.guid as *mut u16), (&raw mut g_resumeJournal.net[0usize].guid as *mut u16)) != 0))) || ((g_resumeCount == 2i32) && !((same_path((&raw mut g_last.lanGuid as *mut u16), (&raw mut g_resumeJournal.net[1usize].guid as *mut u16)) != 0))))) {
        refuse_resume();
        return ;
    }
    if ((g_options.mode == (GAME_SINGLE as u32)) && ((g_last.local != 0) || (g_last.data.version != ((GAME_SINGLE + 2i32) as u32)))) {
        say(w!("Conecte uma vez para confirmar a rede e o modo sem placa virtual."), 1i32);
        return ;
    }
    if ((two_links((g_options.mode as i32)) != 0) && (g_last.data.version != (g_options.mode + 2u32))) {
        say(w!("Conecte manualmente uma vez para salvar os dois adaptadores de Jogos."), 1i32);
        return ;
    }
    if (!((g_last.local != 0)) && (g_last.data.version >= 2u32)) {
        let mut mode: u32 = (g_last.data.version - 2u32);
        if (mode != g_options.mode) {
            say(w!("O modo mudou. Confira Proteção e conecte uma vez para salvar sua escolha."), 1i32);
            return ;
        }
    }
    sel(PROFILE, (g_last.data.idx as i32));
    fill_address(URL, (&raw mut g_last.data.url as *mut u16));
    SetWindowTextW(g_ctrl[IPS as usize], (&raw mut g_last.data.ips as *mut u16));
    SetWindowTextW(g_ctrl[EDITOR as usize], (&raw mut g_last.data.rules as *mut u16));
    g_state = IDLE;
    g_loginPending = 1i32;
    if !((prepare((&raw mut g_probe.plan), 0i32) != 0)) {
        end_wait();
        update_controls();
        return ;
    }
    g_loginAttempts = 0i32;
    g_retryAt = now();
    g_retryEnd = (g_retryAt + 600000u64);
    say((if (g_resumeCount != 0) { w!("Conferindo o backup da sessão interrompida...") } else { w!("Verificando a disponibilidade do último adaptador...") }), 0i32);
    update_controls();
}

unsafe fn login_tick() {
    if (((!((g_loginPending != 0)) || (g_leaving != 0)) || (g_state != IDLE)) || (now() < g_retryAt)) {
        return ;
    }
    if (!((g_last.valid != 0)) && (g_profileLocked != 0)) {
        if (((!((g_loginEnabled != 0)) || (registration() != 1i32)) || (now() >= g_retryEnd)) || !((load_last() != 0))) {
            if ((((g_loginEnabled != 0) && (g_profileLocked != 0)) && (now() < g_retryEnd)) && (registration() == 1i32)) {
                g_retryAt = (now() + 2000u64);
                return ;
            }
            end_wait();
            say(w!("Perfil de início indisponível. Confira Opções e conecte manualmente uma vez."), 1i32);
            if !((IsWindowVisible(g_mainwin) != 0)) {
                ShowWindow(g_mainwin, 9i32);
            }
            update_controls();
            return ;
        }
        if !((unchanged_for_login() != 0)) {
            refuse_resume();
            return ;
        }
        g_loginPending = 0i32;
        refresh();
        login_start();
        if !((g_loginPending != 0)) {
            if !((IsWindowVisible(g_mainwin) != 0)) {
                ShowWindow(g_mainwin, 9i32);
            }
            update_controls();
            return ;
        }
    }
    if (now() >= g_retryEnd) {
        end_wait();
        sel(ADAPTER, (-1i32));
        say((if (g_state == NEEDS_RESTORE) { w!("Tempo esgotado. Confira a placa e a VPN. Use Retomar ou Restaurar DNS.") } else { w!("Sem conexão após 10 min. Confira a placa, a VPN e o servidor em Conexão.") }), 1i32);
        if !((IsWindowVisible(g_mainwin) != 0)) {
            ShowWindow(g_mainwin, 9i32);
        }
        update_controls();
        return ;
    }
    if (({ let __at = &raw mut g_loginAttempts; let __old = *__at; *__at = __old.wrapping_add(1); __old }) != 0) {
        refresh();
    }
    if ((!((g_last.valid != 0)) || !((g_loginEnabled != 0))) || !((unchanged_for_login() != 0))) {
        refuse_resume();
        return ;
    }
    let mut idx: i32 = match_card((&raw mut g_last), (&raw mut g_cards as *mut Card), g_cardcount);
    sel(ADAPTER, idx);
    if ((idx < 0i32) || ((two_links((g_options.mode as i32)) != 0) && !((select_saved_lan((&raw mut g_last.lanGuid as *mut u16)) != 0)))) {
        g_retryAt = (now() + (login_backoff() as u64));
        if (((g_loginAttempts == 1i32) || (g_loginAttempts == 6i32)) || (g_loginAttempts == 25i32)) {
            say((if (idx >= 0i32) { w!("Aguardando a placa de rede salva para Jogos. O DNS não foi alterado.") } else { (if (two_links((g_options.mode as i32)) != 0) { w!("Sem placa da X-VPN? Cancele a espera e use Jogos / X-VPN sem placa virtual em Proteção.") } else { (if ((g_options.mode >= (VPN_FULL as u32)) && (g_options.mode != (GAME_SINGLE as u32))) { w!("Aguardando o adaptador da X-VPN. Mantenha a VPN conectada.") } else { w!("Aguardando a placa de rede salva. O Brisa tentará novamente.") }) }) }), 0i32);
        }
        return ;
    }
    if !((match_for_login(idx, selected_lan()) != 0)) {
        refuse_resume();
        return ;
    }
    g_loginLaunching = 1i32;
    begin_probe(1i32);
    if ((g_state != CHECKING) && !(((g_loginPending != 0) && (g_retryAt > now())))) {
        end_wait();
        if ((g_errorText != 0) && !((IsWindowVisible(g_mainwin) != 0))) {
            ShowWindow(g_mainwin, 9i32);
        }
        update_controls();
    }
}

unsafe fn release_signals() {
    if !(g_guard).is_null() {
        CloseHandle(g_guard);
    }
    if !(g_stopSignal).is_null() {
        CloseHandle(g_stopSignal);
    }
    if !(g_readySignal).is_null() {
        CloseHandle(g_readySignal);
    }
    ({ let __slot = &raw mut g_guard; *__slot = ({ let __slot = &raw mut g_stopSignal; *__slot = ({ let __slot = &raw mut g_readySignal; *__slot = core::ptr::null_mut::<u8>(); *__slot }); *__slot }); *__slot });
}

unsafe fn stop_local() {
    set_game_ipv4(0i32);
    g_retryingPath = 0i32;
    ({ let __slot = &raw mut g_pathRetryAt; *__slot = ({ let __slot = &raw mut g_pathRetryUntil; *__slot = 0u64; *__slot }); *__slot });
    ({ let __slot = &raw mut g_loginPending; *__slot = ({ let __slot = &raw mut g_loginLaunching; *__slot = 0i32; *__slot }); *__slot });
    stop_engine();
    g_state = STOPPING;
    update_controls();
}

unsafe fn login_listener_failed(mut reason: *mut u16) {
    if (((!((g_loginLaunching != 0)) || (g_leaving != 0)) || (now() >= g_retryEnd)) || !((unchanged_for_login() != 0))) {
        say(reason, 1i32);
        stop_local();
        return ;
    }
    stop_engine();
    g_state = STOPPING;
    g_loginPending = 1i32;
    g_retryAt = ((now() + (login_backoff() as u64)) + 800u64);
    say(w!("Porta local ainda indisponível. Nova tentativa automática sem mudar o DNS."), 0i32);
    update_controls();
}

unsafe fn disconnect() {
    g_retryingPath = 0i32;
    ({ let __slot = &raw mut g_pathRetryAt; *__slot = ({ let __slot = &raw mut g_pathRetryUntil; *__slot = 0u64; *__slot }); *__slot });
    if (g_engine.plan.mode != 0) {
        set_paused(1i32);
    }
    if (!(g_guard).is_null() && !(g_stopSignal).is_null()) {
        SetEvent(g_stopSignal);
        g_state = REVERTING;
        say(w!("Restaurando as configurações anteriores de DNS..."), 0i32);
        update_controls();
    } else {
        say(w!("Encerrando o proxy local..."), 0i32);
        stop_local();
    }
}

unsafe fn probe_finished() {
    let mut local_start: i32 = ((g_state == CHECKING) as i32);
    CloseHandle(g_probeThread);
    g_probeThread = core::ptr::null_mut::<u8>();
    let mut r: *mut Result = (&raw mut g_probe.result);
    let mut ip: [u16; 64] = unsafe { core::mem::zeroed::<[u16; 64]>() };
    wide((&raw mut ip as *mut u16), 64i32, (&raw mut (*r).ip as *mut i8));
    g_latency = (if (g_probe.ok != 0) { (*r).ms } else { (-2i32) });
    if ((*r).dest < 0i32) {
        wcopy((&raw mut g_testText as *mut u16), ((1024u64 / 2u64) as i32), w!("Bloqueado por uma regra local."));
    } else {
        if ((*r).sign == NEXT_PAGE) {
            wcopy((&raw mut g_testText as *mut u16), ((1024u64 / 2u64) as i32), w!("Página de bloqueio do NextDNS detectada."));
        } else {
            if ((*r).sign == EMPTY_NEGATIVE) {
                wcopy((&raw mut g_testText as *mut u16), ((1024u64 / 2u64) as i32), w!("Bloqueio provável do Control D. A resposta negativa também pode ser um erro."));
            } else {
                if ((*r).block == DNS_BLOCK) {
                    wcopy((&raw mut g_testText as *mut u16), ((1024u64 / 2u64) as i32), w!("Bloqueio informado pelo DNS."));
                } else {
                    if ((*r).block == LIKELY_BLOCK) {
                        wcopy((&raw mut g_testText as *mut u16), ((1024u64 / 2u64) as i32), w!("Bloqueio provável. O DNS retornou um endereço nulo."));
                    } else {
                        if (!((g_probe.ok != 0)) && ((*r).code == 0i32)) {
                            wcopy((&raw mut g_testText as *mut u16), ((1024u64 / 2u64) as i32), w!("Resposta válida, sem endereço do tipo solicitado."));
                        } else {
                            wsprintfW((&raw mut g_testText as *mut u16), w!("%s   ·   %s   ·   %d ms   %s%s"), protocol((*r).proto), rcode((*r).code), (*r).ms, (&raw mut ip as *mut u16), (if ((*r).backup != 0) { w!("  (reserva)") } else { w!("") }));
                        }
                    }
                }
            }
        }
    }
    if ((*r).dest > 0i32) {
        let mut msg: [u16; 360] = unsafe { core::mem::zeroed::<[u16; 360]>() };
        let mut via: [u16; 24] = unsafe { core::mem::zeroed::<[u16; 24]>() };
        wide((&raw mut via as *mut u16), 24i32, (&raw mut g_presets[((*r).dest - 1i32) as usize].key as *mut i8));
        wcopy((&raw mut msg as *mut u16), 360i32, (&raw mut g_testText as *mut u16));
        wsprintfW((&raw mut g_testText as *mut u16), w!("%s   ·   %s"), (&raw mut via as *mut u16), (&raw mut msg as *mut u16));
    }
    if ((((local_start != 0) && (g_probe.ok != 0)) && (g_probe.plan.mode >= VPN_FULL)) && !((vpn_path((&raw mut g_probe.plan.primary), g_probe.plan.mode) != 0))) {
        g_probe.ok = 0i32;
    }
    if ((((local_start != 0) && (g_loginLaunching != 0)) && !((g_leaving != 0))) && !((match_for_login(g_chosen, g_lanChosen) != 0))) {
        refuse_resume();
        return ;
    }
    if (((((local_start != 0) && (g_loginLaunching != 0)) && !((g_probe.ok != 0))) && !((g_leaving != 0))) && (now() < g_retryEnd)) {
        g_state = IDLE;
        g_retryAt = ((now() + (login_backoff() as u64)) + 600u64);
        say(w!("O último DNS ainda não respondeu. Tentando novamente em instantes."), 0i32);
        update_controls();
        return ;
    }
    if ((!((local_start != 0)) || !((g_probe.ok != 0))) || (g_leaving != 0)) {
        ({ let __slot = &raw mut g_loginLaunching; *__slot = ({ let __slot = &raw mut g_loginPending; *__slot = 0i32; *__slot }); *__slot });
        g_state = (if ((pending() != 0) || (g_readyOnce != 0)) { NEEDS_RESTORE } else { IDLE });
        if ((local_start != 0) && !((g_probe.ok != 0))) {
            say(w!("Falha no teste de example.com. O DNS foi mantido. Confira servidor, IPs e conexão."), 1i32);
        } else {
            say((&raw mut g_testText as *mut u16), (!((g_probe.ok != 0)) as i32));
        }
        update_controls();
        return ;
    }
    g_loginPending = 0i32;
    g_readyOnce = 0i32;
    set_paused((((g_engine.plan.mode != 0i32) || ((g_loginLaunching != 0) && (g_resumeCount != 0))) as i32));
    let mut listenerMask: u32 = (if (g_localOnly != 0) { 1u32 } else { g_cards[g_chosen as usize].mask });
    if (two_links(g_engine.plan.mode) != 0) {
        listenerMask |= g_cards[g_lanChosen as usize].mask;
    }
    if !((start_engine((listenerMask as i32), (if (g_localOnly != 0) { 5354i32 } else { 53i32 })) != 0)) {
        login_listener_failed((if (g_localOnly != 0) { w!("Não foi possível abrir 127.0.0.1:5354. Confira outros aplicativos.") } else { w!("A porta 53 não está disponível. Feche outros proxies DNS ou teste o modo local.") }));
        return ;
    }
    if !((loopcheck((listenerMask as i32), (if (g_localOnly != 0) { 5354i32 } else { 53i32 })) != 0)) {
        login_listener_failed(w!("O proxy falhou no teste de UDP ou TCP. O DNS da rede foi mantido."));
        return ;
    }
    if (g_localOnly != 0) {
        g_state = ONLINE;
        g_readyOnce = 1i32;
        say(w!("Proxy em 127.0.0.1:5354. O DNS dos adaptadores não foi alterado."), 0i32);
        connected();
    } else {
        g_state = APPLYING;
        say(w!("Aguardando permissão do Windows para configurar o adaptador..."), 0i32);
        update_controls();
        g_guard = elevated(g_mainwin, ((&raw mut g_cards as *mut Card)).wrapping_offset((g_chosen as isize)), (&raw mut g_stopSignal), (&raw mut g_readySignal), (g_engine.plan.mode as u32), (if (two_links(g_engine.plan.mode) != 0) { ((&raw mut g_cards as *mut Card)).wrapping_offset((g_lanChosen as isize)) } else { core::ptr::null_mut::<Card>() }), (((g_loginLaunching != 0) && (g_resumeCount != 0)) as i32));
        if !(!(g_guard).is_null()) {
            let mut show: i32 = (((g_loginLaunching != 0) && !((g_leaving != 0))) as i32);
            release_signals();
            if (g_launchError == 1223u32) {
                say((if ((g_loginLaunching != 0) && (g_resumeCount != 0)) { w!("Permissão cancelada. Use Retomar para tentar de novo ou Restaurar DNS para sair do modo de recuperação.") } else { w!("Permissão cancelada. O DNS foi mantido. Tente conectar novamente quando quiser.") }), 1i32);
            } else {
                if (g_launchError != 0) {
                    let mut reason: [u16; 150] = unsafe { core::mem::zeroed::<[u16; 150]>() };
                    wsprintfW((&raw mut reason as *mut u16), w!("O Windows não abriu o assistente de rede (erro %u). Tente conectar de novo."), g_launchError);
                    say((&raw mut reason as *mut u16), 1i32);
                } else {
                    say(w!("Não foi possível iniciar o assistente de rede. O DNS foi mantido."), 1i32);
                }
            }
            if ((show != 0) && !((IsWindowVisible(g_mainwin) != 0))) {
                ShowWindow(g_mainwin, 9i32);
            }
            stop_local();
            return ;
        }
    }
    update_controls();
}

unsafe fn restore_request() {
    if ((g_loginPending != 0) || ((g_state != IDLE) && (g_state != NEEDS_RESTORE))) {
        return ;
    }
    if (!((pending() != 0)) && (g_readyOnce != 0)) {
        g_readyOnce = 0i32;
        stop_local();
        return ;
    }
    if !((pending() != 0)) {
        say(w!("Nenhum backup pendente. As configurações de rede foram mantidas."), 0i32);
        g_state = IDLE;
        update_controls();
        return ;
    }
    if (MessageBoxW(g_mainwin, w!("Restaurar o DNS anterior nos adaptadores que ainda apontam para o Brisa?"), w!("Brisa DNS"), 292u32) != 6i32) {
        return ;
    }
    g_state = RECOVERING;
    update_controls();
    g_guard = elevated(g_mainwin, core::ptr::null_mut::<Card>(), core::ptr::null_mut::<*mut u8>(), core::ptr::null_mut::<*mut u8>(), 0u32, core::ptr::null_mut::<Card>(), 0i32);
    if !(!(g_guard).is_null()) {
        g_state = NEEDS_RESTORE;
        say(w!("Restauração cancelada. O backup continua disponível."), 1i32);
        update_controls();
    }
}

unsafe fn guard_finished() {
    set_game_ipv4(0i32);
    let mut rc: u32 = 999u32;
    GetExitCodeProcess(g_guard, (&raw mut rc));
    release_signals();
    let mut recovery: i32 = ((g_state == RECOVERING) as i32);
    if (!((recovery != 0)) && (g_engine.plan.mode != 0)) {
        set_paused(1i32);
    }
    if ((rc == 0u32) && !((pending() != 0))) {
        say(w!("DNS anterior restaurado. O proxy foi desligado."), 0i32);
    } else {
        if (rc == 11u32) {
            say(w!("Outra sessão já está gerenciando o DNS."), 1i32);
        } else {
            if (rc == 13u32) {
                say(w!("O adaptador mudou. Atualize a lista e tente novamente."), 1i32);
            } else {
                if (rc == 15u32) {
                    say(w!("DNS anterior inacessível ou já local. Verifique as configurações do adaptador."), 1i32);
                } else {
                    if ((rc == 14u32) || (rc == 16u32)) {
                        say(w!("Não foi possível preparar a restauração. Nenhuma mudança aplicada."), 1i32);
                    } else {
                        if (rc == 18u32) {
                            say(w!("Falha ao aplicar filtros. Confira a instalação do Edge se a exceção estiver ativa."), 1i32);
                        } else {
                            if (rc == 20u32) {
                                say(w!("O backup ou o DNS mudou. Confira as placas e use Restaurar DNS."), 1i32);
                            } else {
                                if (rc == 19u32) {
                                    say(w!("Proteção interrompida. DNS anterior restaurado e sessão encerrada."), 1i32);
                                } else {
                                    if (rc == 17u32) {
                                        say(w!("O Windows não confirmou a mudança. As configurações anteriores foram restauradas."), 1i32);
                                    } else {
                                        say(w!("Restauração pendente. Use Restaurar DNS ou verifique o adaptador no Windows."), 1i32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if ((((g_loginLaunching != 0) && (rc != 0)) && !((g_leaving != 0))) && !((IsWindowVisible(g_mainwin) != 0))) {
        ShowWindow(g_mainwin, 9i32);
    }
    if ((pending() != 0) && ((g_readyOnce != 0) || (((((((!((recovery != 0)) && (rc != 11u32)) && (rc != 13u32)) && (rc != 14u32)) && (rc != 15u32)) && (rc != 16u32)) && (rc != 18u32)) && (rc != 20u32)))) {
        g_readyOnce = 1i32;
        g_state = NEEDS_RESTORE;
        update_controls();
        if (g_leaving != 0) {
            g_leaving = 0i32;
            ShowWindow(g_mainwin, 9i32);
            MessageBoxW(g_mainwin, w!("O Windows não confirmou a restauração. O proxy ainda está ativo. Use Restaurar DNS antes de sair."), w!("Brisa DNS"), 48u32);
        }
        return ;
    }
    if (!((recovery != 0)) || (g_readyOnce != 0)) {
        g_readyOnce = 0i32;
        stop_local();
    } else {
        g_state = (if (pending() != 0) { NEEDS_RESTORE } else { IDLE });
        update_controls();
    }
}

unsafe fn tick() {
    if ((g_fastTimerEnd != 0) && ((now() >= g_fastTimerEnd) || (!((g_loginPending != 0)) && !((g_loginLaunching != 0))))) {
        SetTimer(g_mainwin, 1u64, 200u32, core::ptr::null_mut::<u8>());
        g_fastTimerEnd = 0u64;
    }
    login_tick();
    monitor_session();
    if (((((g_retryingPath != 0) && (g_state == ONLINE)) && !(!(g_diagThread).is_null())) && !((g_leaving != 0))) && (now() >= g_pathRetryAt)) {
        g_retryingPath = 0i32;
        if (((g_firstPath != 0) && (g_pathRequired != 0)) && (g_loginLaunching != 0)) {
            start_path_test();
        }
    }
    if (!(g_diagThread).is_null() && (WaitForSingleObject(g_diagThread, 0u32) == 0u32)) {
        if (g_gameTest.active != 0) {
            finish_game_test();
        } else {
            if (g_pathOnly != 0) {
                finish_path_test();
            } else {
                finish_diagnostic();
            }
        }
    }
    if (!(g_geoThread).is_null() && (WaitForSingleObject(g_geoThread, 0u32) == 0u32)) {
        geo_finished();
        update_controls();
    }
    if (!(g_probeThread).is_null() && (WaitForSingleObject(g_probeThread, 0u32) == 0u32)) {
        probe_finished();
    }
    if (!(g_guard).is_null() && (WaitForSingleObject(g_guard, 0u32) == 0u32)) {
        guard_finished();
    }
    change_tick();
    if (((g_state == APPLYING) && !(g_readySignal).is_null()) && (WaitForSingleObject(g_readySignal, 0u32) == 0u32)) {
        g_watch = unsafe { core::mem::zeroed::<RouteWatch>() };
        g_state = ONLINE;
        g_readyOnce = 1i32;
        let mut msg: [u16; 400] = unsafe { core::mem::zeroed::<[u16; 400]>() };
        wsprintfW((&raw mut msg as *mut u16), w!("%s  ·  %s  ·  teste inicial em %d ms. Minimize para continuar na bandeja."), (&raw mut g_cards[g_chosen as usize].label as *mut u16), protocol(g_engine.plan.primary.proto), g_latency);
        if (g_engine.plan.mode != 0) {
            g_pathRequired = 1i32;
            g_firstPath = 1i32;
            g_retryingPath = 0i32;
            g_pathRetryUntil = (if (g_loginLaunching != 0) { (now() + 30000u64) } else { 0u64 });
            start_path_test();
        } else {
            set_paused(0i32);
            say((&raw mut msg as *mut u16), 0i32);
            connected();
            update_controls();
        }
    }
    if ((g_state == ONLINE) && (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.broken)).load(Ordering::Acquire) != 0)) {
        disconnect();
        say(w!("Falha no proxy. Desligando e restaurando a configuração anterior."), 1i32);
    }
    if ((((g_state == STOPPING) && !((g_changeDNS.active != 0))) && !(!(g_diagThread).is_null())) && (drained() != 0)) {
        set_paused(0i32);
        ({ let __slot = &raw mut g_pathRequired; *__slot = ({ let __slot = &raw mut g_firstPath; *__slot = 0i32; *__slot }); *__slot });
        g_state = (if (pending() != 0) { NEEDS_RESTORE } else { IDLE });
        g_readyOnce = 0i32;
        if (g_loginPending != 0) {
            if (unchanged_for_login() != 0) {
                g_state = IDLE;
            } else {
                refuse_resume();
            }
        }
        if ((!((g_loginPending != 0)) && (g_localOnly != 0)) && !((g_errorText != 0))) {
            say(w!("Proxy local encerrado. O DNS da rede foi mantido."), 0i32);
        }
        update_controls();
    }
    if ((!((g_trayon != 0)) && (g_tray.cb != 0)) && (now() >= g_indicator.retry)) {
        tray_sync();
    }
    if ((g_leaving != 0) && ((g_state == IDLE) || ((g_state == NEEDS_RESTORE) && !((g_readyOnce != 0))))) {
        DestroyWindow(g_mainwin);
        return ;
    }
    if !((IsWindowVisible(g_mainwin) != 0)) {
        return ;
    }
    if (g_page == 3i32) {
        history();
    }
    if (g_page == 4i32) {
        AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
        let mut rev: u32 = g_stats.count;
        ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
        if (rev != g_rankRevision) {
            invalidate();
        }
    }
    if (((g_page == 0i32) && (g_state == ONLINE)) && (stats_changed() != 0)) {
        {
            let mut i: i32 = 0i32;
            while (i < 4i32) {
                {
                    let mut area: Rect = rect((306i32 + (i * 203i32)), 598i32, 129i32, 40i32);
                    InvalidateRect(g_mainwin, (&raw mut area), 0i32);
                }
                i += 1;
            }
        }
    }
}

unsafe fn quit_request() {
    if (g_changeDNS.active != 0) {
        say(w!("Aguarde o teste do serviço para sair."), 1i32);
        return ;
    }
    if !(g_diagThread).is_null() {
        say(w!("Aguarde o fim do diagnóstico para sair."), 1i32);
        return ;
    }
    if ((g_state == NEEDS_RESTORE) && (g_readyOnce != 0)) {
        if (MessageBoxW(g_mainwin, w!("A restauração ainda está pendente. Se sair agora, a resolução de nomes pode parar. Sair mesmo assim?"), w!("Brisa DNS"), 308u32) != 6i32) {
            return ;
        }
        stop_local();
    }
    g_leaving = 1i32;
    if ((g_state == ONLINE) || (g_state == APPLYING)) {
        disconnect();
    }
    if ((g_state == IDLE) || (g_state == NEEDS_RESTORE)) {
        DestroyWindow(g_mainwin);
    }
}

unsafe fn command(mut id: i32, mut code: i32) {
    if ((id == URL) || (id == SVURL)) {
        if (code == 768i32) {
            address_changed(id);
        }
        if (code == 512i32) {
            finish_paste(id);
        }
    }
    if ((id == DEVICE) && (code == 768i32)) {
        reset_test();
        return ;
    }
    if ((id == SVTEMPLATE) && (code == 1i32)) {
        service_template();
        return ;
    }
    if ((id == SAVEDLIST) && ((code == 1i32) || (code == 2i32))) {
        let mut row: i32 = (SendMessageW(g_ctrl[SAVEDLIST as usize], 392u32, 0u64, 0i64) as i32);
        if (code == 1i32) {
            display_service(row);
            update_controls();
        } else {
            if (saved_unchanged() != 0) {
                use_service(row);
            }
        }
        return ;
    }
    if ((id == MODE) && (code == 1i32)) {
        change_mode();
        return ;
    }
    if ((id == CAPACITY) && (code == 1i32)) {
        set_capacity();
        return ;
    }
    if ((id == RANKFILTER) && (code == 1i32)) {
        invalidate();
        return ;
    }
    if ((id == TYPE) && (code == 1i32)) {
        reset_test();
        return ;
    }
    if ((id == PROFILE) && (code == 1i32)) {
        setpreset();
        return ;
    }
    if (((((id == URL) || (id == IPS)) || (id == DOMAIN)) || (id == EDITOR)) && (code == 768i32)) {
        reset_test();
        return ;
    }
    if ((code != 0) || (g_leaving != 0)) {
        return ;
    }
    if ((id >= QUICK1) && (id <= QUICK4)) {
        use_service(((g_quickOffset + id) - QUICK1));
        return ;
    }
    if ((id >= 610i32) && (id < (610i32 + 24i32))) {
        use_service((id - 610i32));
        return ;
    }
    if ((id >= HOME) && (id <= LOG)) {
        goto_page((id - 1i32));
        if (id == LOG) {
            history();
        }
        return ;
    }
    'sair: {
        match id {
            80 | 46 => {
                goto_page(7i32);
                say((if (g_bookLocked != 0) { w!("Lista inacessível. Atalhos em modo leitura.") } else { w!("Escolha um serviço ou crie um novo. Salvar coloca o atalho em primeiro lugar.") }), g_bookLocked);
                break 'sair;
            },
            51 => {
                g_quickOffset += 4i32;
                update_controls();
                break 'sair;
            },
            57 => {
                display_service((-1i32));
                update_controls();
                SetFocus(g_ctrl[SVNAME as usize]);
                say(w!("Informe o nome e escolha um modelo ou cole o endereço do DNS."), 0i32);
                break 'sair;
            },
            62 => {
                new_nextdns();
                break 'sair;
            },
            66 | 67 | 69 | 70 => {
                if ((!((g_loginPending != 0)) && !((g_changeDNS.active != 0))) && (((id >= SVPCNAME) && !((g_bookLocked != 0))) || ((id < SVPCNAME) && (g_state == IDLE)))) {
                    device_action(id);
                }
                break 'sair;
            },
            61 => {
                copy_active_service();
                break 'sair;
            },
            58 | 59 => {
                change_list(((id == SVDELETE) as i32));
                break 'sair;
            },
            60 => {
                if (saved_unchanged() != 0) {
                    use_service(g_editing);
                } else {
                    say(w!("Salve as alterações do serviço antes de usá-lo."), 1i32);
                }
                break 'sair;
            },
            45 => {
                game_diagnostic();
                break 'sair;
            },
            78 => {
                prepare_game();
                break 'sair;
            },
            81 => {
                toggle_game_ipv4();
                break 'sair;
            },
            79 | 35 => {
                goto_page(6i32);
                break 'sair;
            },
            71 => {
                if (((g_state != IDLE) || (g_loginPending != 0)) || (g_options.mode == (GAME_PAIR as u32))) {
                    break 'sair;
                }
                if !((g_edgeFound != 0)) {
                    say(w!("Edge estável não localizado em Arquivos de Programas. A exceção está indisponível."), 1i32);
                    break 'sair;
                }
                {
                    let mut next: u32 = ((!((g_edgeEnabled != 0)) as i32) as u32);
                    if !((putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("EdgeDoH1"), ((&raw mut next) as *mut u8), 4u32, 0i32) != 0)) {
                        say(w!("Não foi possível salvar a preferência do Edge."), 1i32);
                        break 'sair;
                    }
                    g_edgeEnabled = (next as i32);
                    update_controls();
                    invalidate();
                    say((if (next != 0) { w!("Exceção para o DNS próprio do Edge ativada. As consultas diretas ficam fora do Brisa.") } else { w!("Exceção removida. Para usar o Brisa, desative o DNS seguro próprio no Edge.") }), 0i32);
                }
                break 'sair;
            },
            40 => {
                toggle_theme();
                break 'sair;
            },
            41 => {
                toggle_full();
                break 'sair;
            },
            37 => {
                if (g_state == IDLE) {
                    g_options.cache ^= 1u32;
                    save_options();
                    update_controls();
                }
                break 'sair;
            },
            38 => {
                flush_cache();
                say(w!("Cache do Brisa esvaziado."), 0i32);
                break 'sair;
            },
            42 | 43 => {
                transfer_profile(((id == IMPORTFILE) as i32));
                break 'sair;
            },
            39 => {
                if (is_paused() != 0) {
                    start_path_test();
                } else {
                    begin_diagnostic();
                }
                break 'sair;
            },
            25 => {
                goto_page(4i32);
                break 'sair;
            },
            26 => {
                if !((g_loginBusy != 0)) {
                    g_loginBusy = 1i32;
                    check_registration();
                    if ((!((g_loginPending != 0)) && !((g_last.valid != 0))) && ((g_loginEnabled != 0) || (g_loginMoved != 0))) {
                        load_last();
                    }
                    g_loginBusy = 0i32;
                }
                goto_page(5i32);
                break 'sair;
            },
            75 => {
                if ((((((((g_loginBusy != 0) || (g_loginPending != 0)) || (g_loginLaunching != 0)) || !(g_diagThread).is_null()) || !(g_geoThread).is_null()) || (g_changeDNS.active != 0)) || ((g_state != IDLE) && (g_state != ONLINE))) || (!((g_loginEnabled != 0)) && !((g_loginMoved != 0)))) {
                    break 'sair;
                }
                g_loginBusy = 1i32;
                if (MessageBoxW(g_mainwin, w!("Registrar esta cópia do Brisa para a sua conta e refazer a tarefa de entrada? O último perfil conectado será preservado. Se o Agendador recusar, o Brisa usará a inicialização padrão."), w!("Brisa DNS"), 292u32) == 6i32) {
                    if (((g_last.valid != 0) && !((g_profileSaved != 0))) && !((store_last() != 0))) {
                        say(w!("Não foi possível guardar o perfil. A configuração de início foi mantida."), 1i32);
                    } else {
                        if !((repair_registration() != 0)) {
                            say(w!("Reparo incompleto. Confira a tarefa Brisa DNS e as permissões da conta."), 1i32);
                        } else {
                            if (g_profileLocked != 0) {
                                say(w!("Início reparado. O perfil está indisponível. Reconecte manualmente."), 1i32);
                            } else {
                                if !((g_last.valid != 0)) {
                                    say(w!("Início reparado. Conecte uma vez para guardar o DNS e o adaptador."), 0i32);
                                } else {
                                    say((if (g_fastLogin != 0) { w!("Tarefa verificada. Use Testar agora quando estiver desconectado.") } else { w!("Início padrão registrado. Confira Brisa DNS em Aplicativos de inicialização do Windows.") }), 0i32);
                                }
                            }
                        }
                    }
                }
                g_loginBusy = 0i32;
                update_controls();
                break 'sair;
            },
            76 => {
                if ((((((((((g_loginBusy != 0) || !((g_loginEnabled != 0))) || !((g_profileSaved != 0))) || !((g_last.valid != 0))) || (g_state != IDLE)) || (g_loginPending != 0)) || (g_loginLaunching != 0)) || !(g_diagThread).is_null()) || !(g_geoThread).is_null()) || (g_changeDNS.active != 0)) {
                    break 'sair;
                }
                g_loginBusy = 1i32;
                if (MessageBoxW(g_mainwin, w!("Conectar agora usando o perfil do login? Isso recarrega o último servidor, regras e adaptador salvos e substitui edições pendentes. O Windows pode pedir permissão."), w!("Brisa DNS"), 292u32) == 6i32) {
                    g_loginBusy = 0i32;
                    goto_page(0i32);
                    refresh();
                    login_start();
                    login_tick();
                }
                g_loginBusy = 0i32;
                update_controls();
                break 'sair;
            },
            77 => {
                if ((((((g_loginEnabled != 0) && !((g_loginBusy != 0))) && !((g_loginPending != 0))) && !((g_loginLaunching != 0))) && !((g_changeDNS.active != 0))) && ((g_state == IDLE) || (g_state == ONLINE))) {
                    toggle_open_pref();
                    update_controls();
                }
                break 'sair;
            },
            64 | 63 => {
                toggle_tray_pref(id);
                update_controls();
                break 'sair;
            },
            27 => {
                if (((((((g_loginBusy != 0) || (g_loginPending != 0)) || (g_loginLaunching != 0)) || !(g_diagThread).is_null()) || !(g_geoThread).is_null()) || (g_changeDNS.active != 0)) || ((g_state != IDLE) && (g_state != ONLINE))) {
                    break 'sair;
                }
                g_loginBusy = 1i32;
                change_login();
                g_loginBusy = 0i32;
                update_controls();
                break 'sair;
            },
            74 => {
                if (((((((g_loginEnabled != 0) && !((g_loginBusy != 0))) && !((g_fastLogin != 0))) && !((g_loginPending != 0))) && !((g_loginLaunching != 0))) && !((g_changeDNS.active != 0))) && ((g_state == IDLE) || (g_state == ONLINE))) {
                    g_loginBusy = 1i32;
                    let mut prioritized: i32 = prioritize_login();
                    g_loginBusy = 0i32;
                    if (prioritized != 0) {
                        say(w!("Início prioritário ativado pelo Agendador de Tarefas desta conta."), 0i32);
                    } else {
                        say(w!("Não foi possível agendar. O início padrão com prioridade alta na abertura foi mantido."), 1i32);
                    }
                    update_controls();
                }
                break 'sair;
            },
            28 => {
                g_choices.resume = ((!((g_choices.resume != 0)) as i32) as u32);
                if !((settings_save() != 0)) {
                    g_choices.resume = ((!((g_choices.resume != 0)) as i32) as u32);
                    say(w!("Falha ao salvar a preferência."), 1i32);
                } else {
                    say((if (g_choices.resume != 0) { w!("O registro será ligado na próxima abertura.") } else { w!("Nas próximas aberturas, o registro começará desligado.") }), 0i32);
                }
                switch_labels();
                break 'sair;
            },
            30 => {
                details(0i32);
                break 'sair;
            },
            72 => {
                mark_page();
                break 'sair;
            },
            73 => {
                if (MessageBoxW(g_mainwin, w!("Apagar o histórico, os IPs marcados e os totais da sessão? A conexão será mantida."), w!("Brisa DNS"), 292u32) == 6i32) {
                    session_reset();
                    history();
                    invalidate();
                    say(w!("Histórico e estatísticas da sessão zerados."), 0i32);
                }
                break 'sair;
            },
            31 => {
                if (g_options.mode < (VPN_FULL as u32)) {
                    details(1i32);
                }
                break 'sair;
            },
            34 => {
                if (g_options.mode < (VPN_FULL as u32)) {
                    egress_country();
                }
                break 'sair;
            },
            32 => {
                {
                    let mut mark: LVItem = LVItem { maskstate: 3u32, ..unsafe { core::mem::zeroed::<LVItem>() } };
                    SendMessageW(g_ctrl[HIST as usize], 4139u32, ((-1i32) as u64), ((&raw mut mark) as usize as i64));
                    if (g_displayed != 0) {
                        SendMessageW(g_ctrl[HIST as usize], 4115u32, ((g_displayed - 1i32) as u64), 0i64);
                    }
                    break 'sair;
                }
            },
            23 => {
                quit_request();
                break 'sair;
            },
            24 => {
                ShowWindow(g_mainwin, 9i32);
                SetForegroundWindow(g_mainwin);
                break 'sair;
            },
            9 => {
                goto_page(1i32);
                break 'sair;
            },
            5 => {
                restore_request();
                break 'sair;
            },
            6 => {
                if (g_changeDNS.active != 0) {
                    say(w!("Aguarde o fim da troca de DNS."), 1i32);
                    break 'sair;
                }
                if !(g_diagThread).is_null() {
                    say(w!("Aguarde o fim do diagnóstico."), 1i32);
                    break 'sair;
                }
                if ((g_loginPending != 0) && (g_state == IDLE)) {
                    end_wait();
                    say((if (g_state == NEEDS_RESTORE) { w!("Retomada cancelada. O backup foi mantido.") } else { w!("Reconexão cancelada nesta sessão.") }), 0i32);
                    update_controls();
                } else {
                    if (can_resume() != 0) {
                        if (MessageBoxW(g_mainwin, w!("Retomar o último perfil salvo e conferir o backup dos adaptadores? As edições pendentes serão substituídas."), w!("Brisa DNS"), 292u32) == 6i32) {
                            refresh();
                            login_start();
                            login_tick();
                        }
                    } else {
                        if (g_state == ONLINE) {
                            disconnect();
                        } else {
                            begin_probe(1i32);
                        }
                    }
                }
                break 'sair;
            },
            14 => {
                begin_probe(0i32);
                break 'sair;
            },
            8 => {
                refresh();
                say(w!("Lista de adaptadores atualizada."), 0i32);
                break 'sair;
            },
            17 => {
                if (prepare((&raw mut g_probe.plan), 1i32) != 0) {
                    let mut m: [u16; 100] = unsafe { core::mem::zeroed::<[u16; 100]>() };
                    wsprintfW((&raw mut m as *mut u16), w!("Regras válidas  ·  %d de %d."), g_probe.plan.count, 1024i32);
                    say((&raw mut m as *mut u16), 0i32);
                }
                break 'sair;
            },
            15 | 18 => {
                if (prepare((&raw mut g_probe.plan), 0i32) != 0) {
                    if (savepref() != 0) {
                        say(w!("Servidor e regras salvos para este usuário do Windows."), 0i32);
                    } else {
                        say(w!("Falha ao salvar. As configurações permanecem nesta sessão."), 1i32);
                    }
                }
                break 'sair;
            },
            19 => {
                if (!(!(g_stats.ring).is_null()) && !((resize_history((g_choices.index as i32)) != 0))) {
                    say(w!("Memória insuficiente para o histórico."), 1i32);
                    break 'sair;
                }
                clear_history((!((g_stats.record != 0)) as i32));
                SetWindowTextW(g_ctrl[RECORD as usize], (if (g_stats.record != 0) { w!("Parar registro") } else { w!("Registrar consultas") }));
                say((if (g_stats.record != 0) { w!("Registro em memória ativado. Parar o registro também limpa o histórico.") } else { w!("Registro desativado. Histórico apagado e totais da sessão mantidos.") }), 0i32);
                history();
                break 'sair;
            },
            20 => {
                clear_history(g_stats.record);
                history();
                say(w!("Histórico apagado. Para zerar os totais, abra Rankings."), 0i32);
                break 'sair;
            },
            _ => {},
        }
    }
}

unsafe extern "C" fn window_proc(mut w: *mut u8, mut m: u32, mut wp: u64, mut lp: i64) -> i64 {
    if ((g_traymsg != 0) && (m == (g_traymsg as u32))) {
        tray_add();
        return 0i64;
    }
    'sair: {
        match m {
            32801 => {
                if (((((((((!((g_loginTried != 0)) && (g_loginEnabled != 0)) && !((g_loginBusy != 0))) && !((g_loginArgument != 0))) && !((g_changeDNS.active != 0))) && !(!(g_diagThread).is_null())) && !(!(g_geoThread).is_null())) && !((g_leaving != 0))) && ((g_state == IDLE) || (can_resume() != 0))) && (registration() == 1i32)) {
                    refresh();
                    login_start();
                    login_tick();
                }
                return 0i64;
            },
            85 => {
                return 2i64;
            },
            78 => {
                {
                    let mut h: *mut Notice = (lp as usize as *mut Notice);
                    if ((!(h).is_null() && ((*h).id == (HIST as u64))) && ((*h).code == (-177i32))) {
                        cell_text((lp as usize as *mut DisplayInfo));
                        return 0i64;
                    }
                    if (((!(h).is_null() && ((*h).id == (HIST as u64))) && ((*h).code == (-3i32))) && !((g_loadingRows != 0))) {
                        details(0i32);
                        return 0i64;
                    }
                    break 'sair;
                }
            },
            20 => {
                return 1i64;
            },
            15 => {
                redraw(w);
                return 0i64;
            },
            43 => {
                draw_button((lp as usize as *mut Draw));
                return 1i64;
            },
            307 | 308 | 309 | 312 => {
                SetBkColor((wp as usize as *mut u8), ((if (g_options.dark != 0) { ((((1451569i32 & 255i32) << 16i32) | (1451569i32 & 65280i32)) | ((1451569i32 >> 16i32) & 255i32)) } else { ((((16777215i32 & 255i32) << 16i32) | (16777215i32 & 65280i32)) | ((16777215i32 >> 16i32) & 255i32)) }) as u32));
                SetTextColor((wp as usize as *mut u8), ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32));
                return (g_white as usize as i64);
            },
            273 => {
                command(((wp & 65535u64) as i32), (((wp >> 16i32) & 65535u64) as i32));
                return 0i64;
            },
            275 => {
                tick();
                return 0i64;
            },
            5 => {
                if ((wp == 1u64) && (g_trayon != 0)) {
                    ShowWindow(w, 0i32);
                    release_pixels();
                }
                return 0i64;
            },
            32800 => {
                if (((lp == 514i64) || (lp == 515i64)) || (lp == 1029i64)) {
                    command(OPENAPP, 0i32);
                }
                if (lp == 517i64) {
                    let mut pos: Point = unsafe { core::mem::zeroed::<Point>() };
                    GetCursorPos((&raw mut pos));
                    let mut menu: *mut u8 = CreatePopupMenu();
                    AppendMenuW(menu, 1u32, 0u64, tray_caption(session_view()));
                    AppendMenuW(menu, 0u32, (OPENAPP as u64), w!("Abrir Brisa DNS"));
                    menu_services(menu);
                    if (g_state == ONLINE) {
                        AppendMenuW(menu, ((if ((g_changeDNS.active != 0) || !(g_diagThread).is_null()) { 1i32 } else { 0i32 }) as u32), (CONNECT as u64), w!("Desconectar"));
                    } else {
                        if (g_state == IDLE) {
                            AppendMenuW(menu, ((if !(g_geoThread).is_null() { 1i32 } else { 0i32 }) as u32), (CONNECT as u64), (if (g_loginPending != 0) { w!("Cancelar reconexão") } else { w!("Conectar") }));
                        }
                    }
                    AppendMenuW(menu, ((if (g_trayPrefs.alerts != 0) { 8i32 } else { 0i32 }) as u32), (ALERTS as u64), w!("Notificações"));
                    AppendMenuW(menu, 0u32, (EXITAPP as u64), w!("Sair"));
                    SetForegroundWindow(w);
                    TrackPopupMenu(menu, 2u32, pos.x, pos.y, 0i32, w, core::ptr::null_mut::<Rect>());
                    DestroyMenu(menu);
                    PostMessageW(w, 0u32, 0u64, 0i64);
                }
                return 0i64;
            },
            16 => {
                quit_request();
                return 0i64;
            },
            17 => {
                return 1i64;
            },
            22 => {
                if (wp != 0) {
                    g_leaving = 1i32;
                    ({ let __slot = &raw mut g_loginPending; *__slot = ({ let __slot = &raw mut g_loginLaunching; *__slot = 0i32; *__slot }); *__slot });
                    if !(g_stopSignal).is_null() {
                        SetEvent(g_stopSignal);
                    }
                    if !(g_guard).is_null() {
                        WaitForSingleObject(g_guard, 3000u32);
                    }
                }
                return 0i64;
            },
            2 => {
                release_pixels();
                if (g_trayon != 0) {
                    Shell_NotifyIconW(2u32, (&raw mut g_tray));
                }
                g_tray.cb = 0u32;
                g_trayon = 0i32;
                PostQuitMessage(0i32);
                return 0i64;
            },
            _ => {},
        }
    }
    return DefWindowProcW(w, m, wp, lp);
}

#[no_mangle]
pub unsafe extern "C" fn win_start() {
    SetDefaultDllDirectories(2048u32);
    let mut argc: i32 = 0i32;
    let mut argv: *mut *mut u16 = CommandLineToArgvW(GetCommandLineW(), (&raw mut argc));
    let mut resume: i32 = (((argc > 1i32) && (weq((*(argv).wrapping_offset(1isize)), w!("--resume")) != 0)) as i32);
    let mut applying: i32 = (((resume != 0) || ((argc > 1i32) && (weq((*(argv).wrapping_offset(1isize)), w!("--apply")) != 0))) as i32);
    if ((((argc == 7i32) || (argc == 9i32)) && (applying != 0)) && (weq((*(argv).wrapping_offset((argc - 1i32) as isize)), w!("--edge")) != 0)) {
        g_edgeEnabled = 1i32;
        argc -= 1;
    }
    if (((((argc == 5i32) && !((resume != 0))) || (argc == 6i32)) || (argc == 8i32)) && (applying != 0)) {
        let mut pid: u32 = decimal((*(argv).wrapping_offset(2isize)));
        if !((pid != 0)) {
            ExitProcess(14u32);
        }
        if (((((argc == 6i32) && !((weq((*(argv).wrapping_offset(5isize)), w!("0")) != 0))) && !((weq((*(argv).wrapping_offset(5isize)), w!("1")) != 0))) && !((weq((*(argv).wrapping_offset(5isize)), w!("2")) != 0))) && !((weq((*(argv).wrapping_offset(5isize)), w!("5")) != 0))) {
            ExitProcess(14u32);
        }
        if (((argc == 8i32) && !((weq((*(argv).wrapping_offset(5isize)), w!("3")) != 0))) && (!((weq((*(argv).wrapping_offset(5isize)), w!("4")) != 0)) || (g_edgeEnabled != 0))) {
            ExitProcess(14u32);
        }
        ExitProcess(helper((*(argv).wrapping_offset(3isize)), pid, decimal((*(argv).wrapping_offset(4isize))), (if (argc >= 6i32) { decimal((*(argv).wrapping_offset(5isize))) } else { 0u32 }), (if (argc == 8i32) { (*(argv).wrapping_offset(6isize)) } else { core::ptr::null_mut::<u16>() }), (if (argc == 8i32) { decimal((*(argv).wrapping_offset(7isize))) } else { 0u32 }), resume));
    }
    if (applying != 0) {
        ExitProcess(14u32);
    }
    if ((argc == 2i32) && (weq((*(argv).wrapping_offset(1isize)), w!("--restore")) != 0)) {
        ExitProcess(helper(core::ptr::null_mut::<u16>(), 0u32, 0u32, 0u32, core::ptr::null_mut::<u16>(), 0u32, 0i32));
    }
    let mut quietTest: i32 = (((argc == 2i32) && (weq((*(argv).wrapping_offset(1isize)), w!("--autoteste-ci")) != 0)) as i32);
    let mut wsa: [u8; 512] = unsafe { core::mem::zeroed::<[u8; 512]>() };
    if (WSAStartup(514u16, (&raw mut wsa as *mut u8)) != 0) {
        if (quietTest != 0) {
            ExitProcess(2u32);
        }
        MessageBoxW(core::ptr::null_mut::<u8>(), w!("Falha ao iniciar o Winsock."), w!("Brisa DNS"), 16u32);
        ExitProcess(2u32);
    }
    let mut line: i32 = selftest();
    if ((quietTest != 0) && (line != 0)) {
        ExitProcess(3u32);
    }
    if ((!((line != 0)) && (argc == 2i32)) && ((quietTest != 0) || (weq((*(argv).wrapping_offset(1isize)), w!("--autoteste")) != 0))) {
        let mut id: [u16; 770] = utf16::<770>("c2ke6y");
        let mut assets: i32 = (((nextdns_url((&raw mut id as *mut u16)) != 0) && (weq((&raw mut id as *mut u16), w!("https://dns.nextdns.io/c2ke6y")) != 0)) as i32);
        let mut device: [u16; 512] = unsafe { core::mem::zeroed::<[u16; 512]>() };
        assets = ((((((((assets != 0) && (with_device((&raw mut id as *mut u16), w!("PC de João")) != 0)) && (weq((&raw mut id as *mut u16), w!("https://dns.nextdns.io/c2ke6y/PC%20de%20Jo%C3%A3o")) != 0)) && (extract_device((&raw mut id as *mut u16), (&raw mut device as *mut u16)) != 0)) && (weq((&raw mut device as *mut u16), w!("PC de João")) != 0)) && (with_device((&raw mut id as *mut u16), w!("")) != 0)) && (weq((&raw mut id as *mut u16), w!("https://dns.nextdns.io/c2ke6y")) != 0)) as i32);
        let mut module: *mut u8 = GetModuleHandleW(core::ptr::null_mut::<u16>());
        {
            let mut j: i32 = 1i32;
            while (j <= 7i32) {
                if !(!(LoadIconW(module, ((j as u64) as usize as *mut u16))).is_null()) {
                    assets = 0i32;
                }
                j += 1;
            }
        }
        if (quietTest != 0) {
            g_instance = module;
            if ((((!((assets != 0)) || !(!(pixels(201i32, (((1624i32 * 432i32) * 3i32) as u32))).is_null())) || !(!(pixels(202i32, (((1624i32 * 432i32) * 3i32) as u32))).is_null())) || !(!(pixels(201i32, (((1624i32 * 432i32) * 3i32) as u32))).is_null())) || !(!(pixels(203i32, ((IC_COUNT * 4096i32) as u32))).is_null())) {
                ExitProcess(5u32);
            }
            release_pixels();
            if (!(!(pixels(202i32, (((1624i32 * 432i32) * 3i32) as u32))).is_null()) || !(!(pixels(203i32, ((IC_COUNT * 4096i32) as u32))).is_null())) {
                ExitProcess(5u32);
            }
            release_pixels();
        }
        if !((assets != 0)) {
            MessageBoxW(core::ptr::null_mut::<u8>(), w!("Falha ao conferir os ícones ou o modelo NextDNS. Extraia novamente o aplicativo."), w!("Brisa DNS"), 16u32);
            ExitProcess(4u32);
        }
        let mut ok: i32 = (((start_engine(1i32, 5354i32) != 0) && (loopcheck(1i32, 5354i32) != 0)) as i32);
        stop_engine();
        {
            let mut j: i32 = 0i32;
            while ((j < 100i32) && !((drained() != 0))) {
                Sleep(20u32);
                j += 1;
            }
        }
        if (quietTest != 0) {
            ExitProcess(((if (ok != 0) { 0i32 } else { 4i32 }) as u32));
        }
        MessageBoxW(core::ptr::null_mut::<u8>(), (if (ok != 0) { w!("Rankings, formato de nome no NextDNS, ícones e proxy local em 127.0.0.1:5354 aprovados (UDP e TCP). Nenhum adaptador alterado.") } else { w!("Falha no teste local. Confira se a porta 5354 está livre. Nenhum adaptador alterado.") }), w!("Brisa DNS"), ((if (ok != 0) { 64i32 } else { 16i32 }) as u32));
        ExitProcess(((if (ok != 0) { 0i32 } else { 4i32 }) as u32));
    }
    if (line != 0) {
        let mut s: [u16; 200] = unsafe { core::mem::zeroed::<[u16; 200]>() };
        wsprintfW((&raw mut s as *mut u16), w!("Falha no teste interno, linha %d. DNS preservado."), line);
        MessageBoxW(core::ptr::null_mut::<u8>(), (&raw mut s as *mut u16), w!("Brisa DNS"), 16u32);
        ExitProcess(3u32);
    }
    let mut plainOpen: i32 = ((argc == 1i32) as i32);
    g_loginArgument = (((argc == 2i32) && (same_path((*(argv).wrapping_offset(1isize)), w!("--login")) != 0)) as i32);
    if !(argv).is_null() {
        LocalFree((argv as *mut u8));
    }
    let mut single: *mut u8 = CreateMutexW(core::ptr::null_mut::<u8>(), 1i32, w!("Local\\BrisaDNS.UI.v1"));
    if (!(!(single).is_null()) || (GetLastError() == 183u32)) {
        let mut previous: *mut u8 = FindWindowW(w!("BrisaDNS.Native"), w!("Brisa DNS"));
        if (g_loginArgument != 0) {
            {
                let mut i: i32 = 0i32;
                while ((!(single).is_null() && !(!(previous).is_null())) && (i < 40i32)) {
                    {
                        Sleep(50u32);
                        previous = FindWindowW(w!("BrisaDNS.Native"), w!("Brisa DNS"));
                    }
                    i += 1;
                }
            }
            if (!(single).is_null() && !(previous).is_null()) {
                PostMessageW(previous, 32801u32, 0u64, 0i64);
            }
            ExitProcess(0u32);
        }
        if !(previous).is_null() {
            PostMessageW(previous, 273u32, (OPENAPP as u64), 0i64);
            SetForegroundWindow(previous);
            ExitProcess(0u32);
        }
        MessageBoxW(core::ptr::null_mut::<u8>(), w!("O Brisa DNS já está aberto. Confira o ícone ao lado do relógio."), w!("Brisa DNS"), 64u32);
        ExitProcess(0u32);
    }
    let mut boosted: i32 = (((g_loginArgument != 0) && (SetPriorityClass(GetCurrentProcess(), 128u32) != 0)) as i32);
    SetProcessDPIAware();
    let mut cc: [u32; 2] = [8u32, 1u32];
    if !((InitCommonControlsEx((&raw mut cc as *mut u32)) != 0)) {
        ExitProcess(8u32);
    }
    g_instance = GetModuleHandleW(core::ptr::null_mut::<u16>());
    let mut dc: *mut u8 = GetDC(core::ptr::null_mut::<u8>());
    let mut dpi: i32 = GetDeviceCaps(dc, 88i32);
    ReleaseDC(core::ptr::null_mut::<u8>(), dc);
    let mut screenW: i32 = GetSystemMetrics(0i32);
    let mut screenH: i32 = GetSystemMetrics(1i32);
    g_scale = (if (((dpi * 100i32) / 96i32) < (if ((((screenW - 34i32) * 100i32) / 1080i32) < (((screenH - 102i32) * 100i32) / 722i32)) { (((screenW - 34i32) * 100i32) / 1080i32) } else { (((screenH - 102i32) * 100i32) / 722i32) })) { ((dpi * 100i32) / 96i32) } else { (if ((((screenW - 34i32) * 100i32) / 1080i32) < (((screenH - 102i32) * 100i32) / 722i32)) { (((screenW - 34i32) * 100i32) / 1080i32) } else { (((screenH - 102i32) * 100i32) / 722i32) }) });
    if (g_scale < 50i32) {
        g_scale = 50i32;
    }
    load_options();
    {
        let mut i: i32 = 0i32;
        while (i < ((88u64 / 8u64) as i32)) {
            g_font[i as usize] = make_font(i);
            i += 1;
        }
    }
    g_white = CreateSolidBrush(((if (g_options.dark != 0) { ((((1451569i32 & 255i32) << 16i32) | (1451569i32 & 65280i32)) | ((1451569i32 >> 16i32) & 255i32)) } else { ((((16777215i32 & 255i32) << 16i32) | (16777215i32 & 65280i32)) | ((16777215i32 >> 16i32) & 255i32)) }) as u32));
    let mut wc: Class = Class { style: 3u32, proc: (window_proc as *const () as *mut u8), inst: g_instance, icon: LoadIconW(g_instance, (1u64 as usize as *mut u16)), cursor: LoadCursorW(core::ptr::null_mut::<u8>(), (32512u64 as usize as *mut u16)), name: w!("BrisaDNS.Native"), ..unsafe { core::mem::zeroed::<Class>() } };
    if !((RegisterClassW((&raw mut wc)) != 0)) {
        ExitProcess(4u32);
    }
    let mut box_: Rect = rect(0i32, 0i32, 1080i32, 722i32);
    AdjustWindowRectEx((&raw mut box_), 46792704u32, 0i32, 0u32);
    let mut width: i32 = (box_.r - box_.l);
    let mut height: i32 = (box_.b - box_.t);
    g_mainwin = CreateWindowExW(0u32, wc.name, w!("Brisa DNS"), 46792704u32, ((screenW - width) / 2i32), (((screenH - height) / 2i32) - 10i32), width, height, core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), g_instance, core::ptr::null_mut::<u8>());
    if !(!(g_mainwin).is_null()) {
        MessageBoxW(core::ptr::null_mut::<u8>(), w!("Não foi possível iniciar a janela."), w!("Brisa DNS"), 16u32);
        ExitProcess(5u32);
    }
    controls();
    apply_palette();
    g_traymsg = (RegisterWindowMessageW(w!("TaskbarCreated")) as i32);
    if (g_loginArgument != 0) {
        if (g_loginEnabled != 0) {
            login_start();
        } else {
            say(w!("Início sem vínculo com esta cópia. Abra Opções e confira a configuração de início."), 1i32);
        }
    } else {
        if ((((plainOpen != 0) && (g_loginEnabled != 0)) && (g_reconnectOpen != 0)) && ((g_last.valid != 0) || (g_profileLocked != 0))) {
            login_start();
            if ((g_loginPending != 0) && (g_last.valid != 0)) {
                g_retryAt = (now() + 2000u64);
                say(w!("Reconectando ao último DNS. Clique em Cancelar para abrir sem conectar."), 0i32);
            }
        } else {
            if ((((plainOpen != 0) && (g_loginEnabled != 0)) && !((g_last.valid != 0))) && (g_state == IDLE)) {
                say(w!("Início ativo, mas sem perfil salvo. Conecte manualmente uma vez."), 1i32);
            } else {
                if (((plainOpen != 0) && (g_loginMoved != 0)) && (g_state == IDLE)) {
                    say(w!("Esta cópia está em outra pasta. Confira Opções e use Reparar início."), 1i32);
                }
            }
        }
    }
    tray_add();
    if (g_loginPending != 0) {
        g_fastTimerEnd = (now() + 4000u64);
    }
    if !((SetTimer(g_mainwin, 1u64, ((if (g_loginPending != 0) { 50i32 } else { 200i32 }) as u32), core::ptr::null_mut::<u8>()) != 0)) {
        ExitProcess(6u32);
    }
    if (boosted != 0) {
        SetPriorityClass(GetCurrentProcess(), 32u32);
    }
    login_tick();
    if !((start_hidden() != 0)) {
        ShowWindow(g_mainwin, 5i32);
        UpdateWindow(g_mainwin);
    }
    let mut msg: Msg = unsafe { core::mem::zeroed::<Msg>() };
    while (GetMessageW((&raw mut msg), core::ptr::null_mut::<u8>(), 0u32, 0u32) > 0i32) {
        if ((msg.msg == 256u32) && ((msg.wp == 122u64) || ((msg.wp == 27u64) && (g_full != 0)))) {
            if !(((msg.lp & 1073741824i64) != 0)) {
                toggle_full();
            }
            continue;
        }
        if !((IsDialogMessageW(g_mainwin, (&raw mut msg)) != 0)) {
            TranslateMessage((&raw mut msg));
            DispatchMessageW((&raw mut msg));
        }
    }
    if !(g_stopSignal).is_null() {
        SetEvent(g_stopSignal);
    }
    ExitProcess(0u32);
}
