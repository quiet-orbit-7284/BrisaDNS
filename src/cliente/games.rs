#[repr(C)]
#[derive(Copy, Clone)]
struct UserProxy {
    discover: i32,
    script: *mut u16,
    manual: *mut u16,
    bypass: *mut u16,
}
const _: () = assert!(core::mem::size_of::<UserProxy>() == 32);

#[repr(C)]
#[derive(Copy, Clone)]
struct MachineProxy {
    type_: u32,
    proxy: *mut u16,
    bypass: *mut u16,
}
const _: () = assert!(core::mem::size_of::<MachineProxy>() == 24);

#[repr(C)]
#[derive(Copy, Clone)]
struct ProxyStatus {
    manual: i32,
    pac: i32,
    discover: i32,
    machine: i32,
}
const _: () = assert!(core::mem::size_of::<ProxyStatus>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct GameStats {
    total: i32,
    blocked: i32,
    failure: i32,
    nx: i32,
    record: i32,
    related: i32,
    public6: i32,
    hints: i32,
    latest: Result,
    issue: Result,
}
const _: () = assert!(core::mem::size_of::<GameStats>() == 776);

#[repr(C)]
#[derive(Copy, Clone)]
struct GameTestState {
    active: i32,
    flushed: i32,
    alternate: i32,
    test6: i32,
    site: Result,
    site6: Result,
}
const _: () = assert!(core::mem::size_of::<GameTestState>() == 760);

unsafe fn proxy_status() -> ProxyStatus {
    let mut u: UserProxy = unsafe { core::mem::zeroed::<UserProxy>() };
    let mut m: MachineProxy = unsafe { core::mem::zeroed::<MachineProxy>() };
    let mut s: ProxyStatus = ProxyStatus { manual: (-1i32), pac: (-1i32), discover: (-1i32), machine: (-1i32) };
    if (WinHttpGetIEProxyConfigForCurrentUser(((&raw mut u) as *mut u8)) != 0) {
        s.manual = ((!(u.manual).is_null() && (((*u.manual) as i32) != 0)) as i32);
        s.pac = ((!(u.script).is_null() && (((*u.script) as i32) != 0)) as i32);
        s.discover = (!(!((u.discover != 0))) as i32);
    }
    if (WinHttpGetDefaultProxyConfiguration(((&raw mut m) as *mut u8)) != 0) {
        if (m.type_ == 1u32) {
            s.machine = 0i32;
        } else {
            if (((m.type_ == 3u32) && !(m.proxy).is_null()) && (((*m.proxy) as i32) != 0)) {
                s.machine = 1i32;
            }
        }
    }
    let mut allocs: [*mut u16; 5] = [u.script, u.manual, u.bypass, m.proxy, m.bypass];
    {
        let mut i: i32 = 0i32;
        while (i < ((40u64 / 8u64) as i32)) {
            if !(allocs[i as usize]).is_null() {
                GlobalFree((allocs[i as usize] as *mut u8));
            }
            i += 1;
        }
    }
    return s;
}

unsafe fn game_domain(mut name_arg: *mut i8) -> i32 {
    static mut s_bases: [*mut i8; 9] = [cstr!("marvelrivals.com"), cstr!("netease.com"), cstr!("neteasegames.com"), cstr!("easebar.com"), cstr!("steamserver.net"), cstr!("steampowered.com"), cstr!("steamcommunity.com"), cstr!("epicgames.com"), cstr!("epicgames.dev")];
    {
        let mut k: i32 = 0i32;
        while (k < ((72u64 / 8u64) as i32)) {
            if (within_name(name_arg, s_bases[k as usize]) != 0) {
                return 1i32;
            }
            k += 1;
        }
    }
    return 0i32;
}

unsafe fn game_global6(mut r: *mut Result) -> i32 {
    return ((((((((*r).type_ == 28i32) && !(((*r).block != 0))) && !(((*r).code != 0))) && !(((*r).v4hint != 0))) && ((((*r).ip[0usize] as i32) == 50i32) || (((*r).ip[0usize] as i32) == 51i32))) && (((*r).ip[4usize] as i32) == 58i32)) as i32);
}

unsafe fn recent_results(mut s: *mut Stats, mut tick: u64) -> GameStats {
    let mut g: GameStats = GameStats { record: (*s).record, ..unsafe { core::mem::zeroed::<GameStats>() } };
    if (!(((*s).record != 0)) || !(!((*s).ring).is_null())) {
        return g;
    }
    {
        let mut i: i32 = ((*s).saved - 1i32);
        while (i >= 0i32) {
            {
                let mut e: *mut Entry = (&raw mut (*((*s).ring).wrapping_offset(logindex(s, i) as isize)));
                let mut r: *mut Result = (&raw mut (*e).r);
                if (((*e).stamp > tick) || ((tick - (*e).stamp) > 120000u64)) {
                    i -= 1;
                    continue;
                }
                ({ let __at = &raw mut g.total; let __old = *__at; *__at = __old.wrapping_add(1); __old });
                let mut related: i32 = game_domain((&raw mut (*r).name as *mut i8));
                if (related != 0) {
                    ({ let __at = &raw mut g.related; let __old = *__at; *__at = __old.wrapping_add(1); __old });
                    g.public6 += game_global6(r);
                    g.hints += (!(!(((*r).v4hint != 0))) as i32);
                }
                if ((*r).block != 0) {
                    ({ let __at = &raw mut g.blocked; let __old = *__at; *__at = __old.wrapping_add(1); __old });
                } else {
                    if ((*r).code == 3i32) {
                        ({ let __at = &raw mut g.nx; let __old = *__at; *__at = __old.wrapping_add(1); __old });
                    } else {
                        if ((*r).code != 0i32) {
                            ({ let __at = &raw mut g.failure; let __old = *__at; *__at = __old.wrapping_add(1); __old });
                        } else {
                            i -= 1;
                            continue;
                        }
                    }
                }
                if !((g.latest.name[0usize] != 0)) {
                    g.latest = (*r);
                }
                if ((related != 0) && !((g.issue.name[0usize] != 0))) {
                    g.issue = (*r);
                }
            }
            i -= 1;
        }
    }
    return g;
}

unsafe fn flag_text(mut v: i32) -> *mut u16 {
    return (if (v < 0i32) { w!("sem dados") } else { (if (v != 0) { w!("sim") } else { w!("não") }) });
}

unsafe fn game_diagnostic() {
    let mut s: ProxyStatus = proxy_status();
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    let mut g: GameStats = recent_results((&raw mut g_stats), now());
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    let mut activity: [u16; 512] = unsafe { core::mem::zeroed::<[u16; 512]>() };
    let mut report: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
    let mut name: [u16; 136] = unsafe { core::mem::zeroed::<[u16; 136]>() };
    let mut split: i32 = (((g_state == ONLINE) && (game_filter(g_engine.plan.mode) != 0)) as i32);
    if !((g.record != 0)) {
        wcopy((&raw mut activity as *mut u16), 512i32, w!("Ative Registrar consultas em Atividade, repita o login e volte em até dois minutos."));
    } else {
        let mut event: *mut Result = (if ((g.issue.name[0usize] as i32) != 0) { (&raw mut g.issue) } else { (&raw mut g.latest) });
        wide((&raw mut name as *mut u16), 136i32, (&raw mut (*event).name as *mut i8));
        wsprintfW((&raw mut activity as *mut u16), w!("Total    %d     Bloqueios e prováveis    %d     Erros    %d     NXDOMAIN    %d\n\nDomínios do jogo, editora ou lojas    %d\nIPv6 público retornado    %d     Preferência IPv4 aplicada    %d\n%s    %s   %s"), g.total, g.blocked, g.failure, g.nx, g.related, g.public6, g.hints, (if ((g.issue.name[0usize] as i32) != 0) { w!("Ocorrência nesse grupo") } else { w!("Ocorrência geral") }), (if (((*(&raw mut name as *mut u16)) as i32) != 0) { (&raw mut name as *mut u16) } else { w!("Nenhuma") }), (if (((*(&raw mut name as *mut u16)) as i32) != 0) { status_text(event) } else { w!("") }));
    }
    let mut local_route: *mut u16 = (if (g_state != ONLINE) { w!("Brisa desconectado") } else { (if (is_paused() != 0) { w!("Encaminhamento suspenso") } else { (if (g_engine.plan.mode == GAME_PAIR) { w!("Jogos / Compatibilidade. Duas placas, sem bloqueios globais.") } else { (if (g_engine.plan.mode == GAME_SINGLE) { (if (game_ipv4() != 0) { w!("Uma placa. VPN não verificada. Preferência IPv4 ativa.") } else { w!("Uma placa. VPN não verificada. Preferência IPv4 desligada.") }) } else { (if (split != 0) { (if (game_ipv4() != 0) { w!("Túnel dividido. Preferência IPv4 ativa.") } else { w!("Túnel dividido. Preferência IPv4 desligada.") }) } else { (if (g_engine.plan.mode == VPN_FULL) { w!("Túnel completo. Para jogo excluído use Jogos.") } else { w!("Uma placa. Para jogo excluído, confira os modos Jogos.") }) }) }) }) }) });
    let mut hint: *mut u16 = (if ((g_state == ONLINE) && (is_paused() != 0)) { w!("Confira a X-VPN e a rede selecionada. Use Retestar rota.") } else { (if (g.issue.block != 0) { w!("Confira o domínio e o horário em Atividade e no provedor antes de mudar regras.") } else { (if (g.issue.code == 3i32) { w!("NXDOMAIN pode indicar nome inexistente. Confira o registro do provedor.") } else { (if (g.issue.code != 0) { w!("Há uma falha DNS nesse grupo. Confira a rota e a resposta do provedor.") } else { (if (((s.manual > 0i32) || (s.pac > 0i32)) || (s.machine > 0i32)) { w!("Há proxy ou script configurado. Confira a configuração de rede do Windows.") } else { (if (((split != 0) && (g.public6 != 0)) && !((game_ipv4() != 0))) { w!("O filtro restringe IPv6 público. Feche o jogo e o inicializador e teste Preferir IPv4.") } else { (if ((split != 0) && (g.hints != 0)) { w!("A preferência foi aplicada. Se o erro persistir, teste a rede com o CapturePro do jogo.") } else { w!("Confira se jogo e inicializador usam a mesma rota na X-VPN. Mantenha o Brisa no túnel.") }) }) }) }) }) }) });
    wsprintfW((&raw mut report as *mut u16), w!("%s\n\nProxy manual    %s     Script    %s     Detecção automática    %s\nProxy padrão do WinHTTP    %s\n\nÚltimos dois minutos no Brisa\n%s\n\n%s\n\nAgrupamento por domínio. O Brisa não identifica o aplicativo ou a saída real do jogo."), local_route, flag_text(s.manual), flag_text(s.pac), flag_text(s.discover), flag_text(s.machine), (&raw mut activity as *mut u16), hint);
    MessageBoxW(g_mainwin, (&raw mut report as *mut u16), w!("Brisa DNS   /   Diagnóstico de jogos"), 64u32);
}

static mut g_gameTest: GameTestState = unsafe { core::mem::zeroed::<GameTestState>() };

unsafe fn site_result(mut r: *mut Result, mut alternate: i32) -> *mut u16 {
    if (alternate != 0) {
        return w!("Regra de outro provedor. Teste omitido.");
    }
    if ((*r).block == LOCAL_BLOCK) {
        return w!("Bloqueado por regra local");
    }
    if ((*r).block == DNS_BLOCK) {
        return w!("Bloqueio informado pelo provedor");
    }
    if ((*r).block != 0) {
        return w!("Bloqueio provável. Confira o painel do DNS.");
    }
    if ((*r).code == 3i32) {
        return w!("NXDOMAIN. Nome não encontrado.");
    }
    if (((*r).code != 0) || !(((*(&raw mut (*r).ip as *mut i8)) != 0))) {
        return w!("Sem resposta IPv4 utilizável");
    }
    return w!("Resolução IPv4 confirmada");
}

unsafe extern "C" fn game_worker(mut unused: *mut u8) -> u32 {
    let _ = unused;
    flush_cache();
    g_gameTest.flushed = DnsFlushResolverCache();
    g_diag.path = check_path();
    if (((g_diag.path != 0) && !((is_paused() != 0))) && !((g_gameTest.alternate != 0))) {
        let mut q: [u8; 300] = unsafe { core::mem::zeroed::<[u8; 300]>() };
        let mut answerBuf: [u8; 65535] = unsafe { core::mem::zeroed::<[u8; 65535]>() };
        let mut n: i32 = makequery((&raw mut q as *mut u8), cstr!("www.marvelrivals.com"), 1i32, 25874i32);
        resolve((&raw mut g_diag.plan), (&raw mut q as *mut u8), n, (&raw mut answerBuf as *mut u8), 1i32, (&raw mut g_gameTest.site));
        if ((game_filter(g_diag.plan.mode) != 0) && !((is_paused() != 0))) {
            n = makequery((&raw mut q as *mut u8), cstr!("www.marvelrivals.com"), 28i32, 25875i32);
            g_gameTest.test6 = ((client_resolve((&raw mut g_diag.plan), (&raw mut q as *mut u8), n, (&raw mut answerBuf as *mut u8), 1i32, (&raw mut g_gameTest.site6)) > 0i32) as i32);
        }
    }
    return 0u32;
}

unsafe fn game_ready() -> i32 {
    return (((((((((((g_state == ONLINE) && !((g_localOnly != 0))) && !((is_paused() != 0))) && !(!(g_diagThread).is_null())) && !((g_changeDNS.active != 0))) && !(!(g_geoThread).is_null())) && !((g_pathRequired != 0))) && !((g_leaving != 0))) && !(g_guard).is_null()) && (WaitForSingleObject(g_guard, 0u32) == 258u32)) as i32);
}

unsafe fn toggle_game_ipv4() {
    if (!((game_ready() != 0)) || !((game_filter(g_engine.plan.mode) != 0))) {
        return ;
    }
    let mut on: i32 = (!((game_ipv4() != 0)) as i32);
    if ((on != 0) && (MessageBoxW(g_mainwin, w!("Preferir IPv4 nesta conexão?\n\nFeche o jogo e o inicializador. O filtro atual já restringe o IPv6 público. Quando o mesmo DNS confirmar uma alternativa IPv4 pública, o Brisa poderá omitir esses endereços IPv6 em consultas comuns.\n\nVale para todos os apps que usam o Brisa. Pode gerar consultas extras no mesmo provedor. Os filtros e a rota da X-VPN ficam iguais. A opção desliga ao desconectar ou trocar de DNS. O Brisa solicitará a limpeza do cache DNS do Windows."), w!("Brisa DNS"), 292u32) != 6i32)) {
        return ;
    }
    if ((!((game_ready() != 0)) || !((game_filter(g_engine.plan.mode) != 0))) || !((session_matches() != 0))) {
        say(w!("A conexão mudou. Confira a X-VPN antes de tentar de novo."), 1i32);
        return ;
    }
    if !((TryAcquireSRWLockExclusive(((&raw mut g_replyLock) as *mut u8)) != 0)) {
        say(w!("Há consultas em andamento. A preferência não mudou. Tente de novo em instantes."), 1i32);
        return ;
    }
    set_game_ipv4(on);
    flush_cache();
    ReleaseSRWLockExclusive(((&raw mut g_replyLock) as *mut u8));
    let mut clear: i32 = DnsFlushResolverCache();
    say((if !((clear != 0)) { w!("Preferência alterada. O Windows não confirmou a limpeza do cache. Use Preparar jogo.") } else { (if (on != 0) { w!("Preferência IPv4 ativada nesta conexão. Use Preparar jogo e abra o inicializador.") } else { w!("Preferência IPv4 desligada. Reinicie o jogo e o inicializador.") }) }), (!((clear != 0)) as i32));
    update_controls();
}

unsafe fn prepare_game() {
    if !((game_ready() != 0)) {
        return ;
    }
    if ((MessageBoxW(g_mainwin, w!("Preparar a rede para o Marvel Rivals?\n\nFeche o jogo e o inicializador primeiro. O teste limpa o cache DNS do Brisa e solicita a limpeza do cache do Windows. Envia nomes aleatórios sob example.com pelo Windows e testa www.marvelrivals.com no DNS selecionado. Nos modos Jogos com filtros, inclui IPv4 e IPv6. Se houver desvio, o nome de teste do Windows pode chegar a outro DNS.\n\nO Brisa não altera o proxy, a VPN nem as regras do provedor. Continuar?"), w!("Brisa DNS"), 292u32) != 6i32) || !((game_ready() != 0))) {
        return ;
    }
    if !((session_matches() != 0)) {
        say(w!("O DNS do adaptador mudou. Reconecte o Brisa depois de conectar a X-VPN."), 1i32);
        return ;
    }
    zero(((&raw mut g_gameTest) as *mut u8), 760i32);
    zero(((&raw mut g_diag) as *mut u8), 271304i32);
    g_diag.plan = g_engine.plan;
    g_diag.plan.cache = 0i32;
    g_gameTest.alternate = (((g_diag.plan.mode == COMPAT) && (route((&raw mut g_diag.plan), cstr!("www.marvelrivals.com")) > 0i32)) as i32);
    g_pathOnly = 0i32;
    prepare_path_test();
    g_diagThread = thread((game_worker as *const () as *mut u8), core::ptr::null_mut::<u8>());
    g_gameTest.active = (!(!(!(g_diagThread).is_null())) as i32);
    say((if !(g_diagThread).is_null() { w!("Verificando o DNS antes do jogo...") } else { w!("Não foi possível iniciar o teste do jogo.") }), (!(!(g_diagThread).is_null()) as i32));
    update_controls();
}

unsafe fn finish_game_test() {
    CloseHandle(g_diagThread);
    g_diagThread = core::ptr::null_mut::<u8>();
    g_gameTest.active = 0i32;
    if (!((game_ready() != 0)) || !((session_matches() != 0))) {
        say(w!("A conexão mudou durante o teste do jogo. Confira a VPN."), 1i32);
        update_controls();
        return ;
    }
    if (!((g_diag.path != 0)) && (g_engine.plan.mode != 0)) {
        g_pathRequired = 1i32;
        set_paused(1i32);
    }
    let mut s: ProxyStatus = proxy_status();
    let mut proxy: i32 = ((((s.manual > 0i32) || (s.pac > 0i32)) || (s.machine > 0i32)) as i32);
    let mut unknown: i32 = ((((s.manual < 0i32) || (s.pac < 0i32)) || (s.machine < 0i32)) as i32);
    let mut r: *mut Result = (&raw mut g_gameTest.site);
    let mut success: i32 = ((((((g_diag.path != 0) && !((g_gameTest.alternate != 0))) && !(((*r).block != 0))) && !(((*r).code != 0))) && (((*r).ip[0usize] as i32) != 0)) as i32);
    let mut where_: *mut u16 = (if (g_diag.path != 0) { (if (g_engine.plan.mode == GAME_SINGLE) { w!("Windows e placa confirmados. VPN não verificada") } else { (if (g_diag.lan != 0) { w!("Windows e duas placas confirmados") } else { w!("Consulta padrão recebida pelo Brisa") }) }) } else { (if (g_diag.failure == 3i32) { w!("Falha na rede direta do jogo") } else { (if (g_diag.failure == 2i32) { w!("Falha na placa da VPN") } else { w!("O Windows não confirmou o Brisa") }) }) });
    let mut suggestion: *mut u16 = (if !((g_diag.path != 0)) { (if (g_engine.plan.mode != 0) { w!("Confira a rede e a rota. Consultas suspensas.") } else { w!("Confira a placa escolhida. Com X-VPN, teste Jogos / Compatibilidade.") }) } else { (if !((success != 0)) { w!("Confira o provedor e as regras em Atividade e Diagnóstico de jogos.") } else { (if (proxy != 0) { w!("Confira o proxy do Windows. Com VPN dividida, verifique também a rota do inicializador.") } else { w!("Reabra o inicializador e o jogo. Se o erro 2100 persistir, confira se ambos usam a mesma rota.") }) }) });
    let mut v: *mut Result = (&raw mut g_gameTest.site6);
    let mut check6: *mut u16 = (if !((g_gameTest.test6 != 0)) { w!("") } else { (if ((*v).v4hint != 0) { w!("\nIPv6 do site    Omitido após confirmar IPv4") } else { (if ((*v).block != 0) { w!("\nIPv6 do site    Indício de bloqueio DNS") } else { (if ((*v).code != 0) { w!("\nIPv6 do site    Falha na consulta") } else { (if !(((*v).ip[0usize] != 0)) { w!("\nIPv6 do site    Sem endereço") } else { (if (game_global6(v) != 0) { w!("\nIPv6 do site    Endereço restrito pelo filtro da sessão") } else { w!("\nIPv6 do site    Outra faixa") }) }) }) }) }) });
    let mut out: [u16; 930] = unsafe { core::mem::zeroed::<[u16; 930]>() };
    wsprintfW((&raw mut out as *mut u16), w!("Cache do Brisa    Limpo\nCache DNS do Windows    %s\nCaminho DNS    %s\nwww.marvelrivals.com    %s%s\nProxy manual ou script    %s\n\n%s\n\nEste teste não verifica o servidor de autenticação, o IP do jogo ou a comunicação UDP da partida."), (if (g_gameTest.flushed != 0) { w!("Limpo") } else { w!("Limpeza não confirmada") }), where_, (if (g_diag.path != 0) { site_result(r, g_gameTest.alternate) } else { w!("Teste omitido") }), check6, (if (proxy != 0) { w!("Detectado") } else { (if (unknown != 0) { w!("Sem dados") } else { w!("Não detectado") }) }), suggestion);
    say(suggestion, (!((success != 0)) as i32));
    update_controls();
    MessageBoxW(g_mainwin, (&raw mut out as *mut u16), w!("Brisa DNS   /   Preparar jogo"), ((if ((success != 0) && !((proxy != 0))) { 64i32 } else { 48i32 }) as u32));
}
