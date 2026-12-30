#[repr(C)]
#[derive(Copy, Clone)]
struct RouteWatch {
    next: u64,
    again: u64,
    consecutive: i32,
}
const _: () = assert!(core::mem::size_of::<RouteWatch>() == 24);

#[repr(C)]
#[derive(Copy, Clone)]
struct ARecord {
    next: *mut u8,
    name: *mut u16,
    type_: u16,
    dataLen: u16,
    flags: u32,
    ttl: u32,
    reserved: u32,
    a: [u8; 4],
}
const _: () = assert!(core::mem::size_of::<ARecord>() == 40);

#[repr(C)]
#[derive(Copy, Clone)]
struct QueryRequest {
    version: u32,
    name: *mut u16,
    type_: u16,
    options: u64,
    servers: *mut u8,
    index: u32,
    callback: *mut u8,
    ctx: *mut u8,
}
const _: () = assert!(core::mem::size_of::<QueryRequest>() == 64);

#[repr(C)]
#[derive(Copy, Clone)]
struct QueryResult {
    version: u32,
    status: u32,
    options: u64,
    records: *mut u8,
    reserved: *mut u8,
}
const _: () = assert!(core::mem::size_of::<QueryResult>() == 32);

#[repr(C)]
#[derive(Copy, Clone)]
struct DiagState {
    plan: Plan,
    path: i32,
    signedOK: i32,
    bogus: i32,
    cd: i32,
    vpn: u32,
    lan: u32,
    failure: i32,
}
const _: () = assert!(core::mem::size_of::<DiagState>() == 271304);

unsafe fn vpn_path(mut e: *mut Endpoint, mut mode_arg: i32) -> i32 {
    if !((resolver_route(e, mode_arg) != 0)) {
        return 0i32;
    }
    if ((two_links(mode_arg) != 0) || (mode_arg == GAME_SINGLE)) {
        return 1i32;
    }
    let mut samples: [*mut i8; 4] = [cstr!("23.0.0.1"), cstr!("93.184.216.34"), cstr!("151.101.1.69"), cstr!("208.80.154.224")];
    let mut sample: Endpoint = Endpoint { port: 443i32, pin: (*e).pin, luid: (*e).luid, ..unsafe { core::mem::zeroed::<Endpoint>() } };
    {
        let mut i: i32 = 0i32;
        while (i < ((32u64 / 8u64) as i32)) {
            {
                slice((&raw mut sample.ip[0usize] as *mut i8), ((64u64 / 1u64) as i32), samples[i as usize], len(samples[i as usize]));
                if !((route_matches((&raw mut sample), 0i32) != 0)) {
                    return 0i32;
                }
            }
            i += 1;
        }
    }
    return 1i32;
}

unsafe fn set_paused(mut on: i32) {
    if (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_trafficPaused)).swap(on, Ordering::AcqRel) != on) {
        flush_cache();
    }
}

unsafe fn protect_plan(mut p: *mut Plan, mut card_arg: i32, mut applying: i32) -> i32 {
    (*p).cache = 0i32;
    (*p).mode = (g_options.mode as i32);
    if (((card_arg == g_cardcount) && (applying != 0)) && (g_options.mode < (VPN_FULL as u32))) {
        if (((g_options.mode != 0) && !((g_loginLaunching != 0))) && (MessageBoxW(g_mainwin, w!("O proxy local é um teste sem filtros e sem alteração do DNS do Windows. Continuar sem proteção exclusiva?"), w!("Brisa DNS"), 292u32) != 6i32)) {
            return 0i32;
        }
        (*p).mode = 0i32;
    }
    if (((*p).mode != 0) && ((*p).primary.proto == PLAIN)) {
        say(w!("O modo protegido exige HTTPS ou TLS. Selecione um servidor criptografado."), 1i32);
        return 0i32;
    }
    if ((*p).mode >= VPN_FULL) {
        if ((*p).mode == GAME_SINGLE) {
            if (((((card_arg < 0i32) || (card_arg >= g_cardcount)) || !((g_cards[card_arg as usize].lan != 0))) || !((g_cards[card_arg as usize].idx != 0))) || !((g_cards[card_arg as usize].luid != 0))) {
                say(w!("Selecione o Wi-Fi ou Ethernet em uso. Este modo aceita uma rede com IPv4."), 1i32);
                return 0i32;
            }
        } else {
            if ((((card_arg < 0i32) || (card_arg >= g_cardcount)) || !((g_cards[card_arg as usize].tunnel != 0))) || !(((g_cards[card_arg as usize].mask & 1u32) != 0))) {
                if (two_links((*p).mode) != 0) {
                    say(w!("Sem placa virtual? Em Proteção, escolha Jogos / X-VPN sem placa virtual."), 1i32);
                    return 0i32;
                }
                say(w!("Conecte a X-VPN, atualize e selecione o adaptador virtual IPv4 na tela Conexão."), 1i32);
                return 0i32;
            }
        }
        if ((two_links((*p).mode) != 0) && (applying != 0)) {
            g_lanChosen = selected_lan();
            if ((((((g_lanChosen < 0i32) || (g_lanChosen >= g_cardcount)) || !((g_cards[g_lanChosen as usize].lan != 0))) || (g_cards[card_arg as usize].luid == g_cards[g_lanChosen as usize].luid)) || !((g_cards[g_lanChosen as usize].idx != 0))) || !((g_cards[card_arg as usize].idx != 0))) {
                say(w!("Em Conexão, selecione o Wi-Fi ou Ethernet usado pelo jogo na segunda lista."), 1i32);
                return 0i32;
            }
        }
        (*p).primary.systemRoute = (((*p).mode == GAME_SINGLE) as i32);
        (*p).primary.pin = g_cards[card_arg as usize].idx;
        (*p).primary.luid = g_cards[card_arg as usize].luid;
        if !((vpn_path((&raw mut (*p).primary), (*p).mode) != 0)) {
            say((if ((*p).mode == GAME_SINGLE) { w!("A rede escolhida não tem rota para os IPs do DNS. Confira o Wi-Fi ou Ethernet.") } else { (if (two_links((*p).mode) != 0) { w!("O DNS precisa sair pela X-VPN. Mantenha o Brisa no túnel e confira os IPs IPv4.") } else { w!("Rota da X-VPN não confirmada. Confira o túnel completo e os IPs IPv4 do DNS.") }) }), 1i32);
            return 0i32;
        }
    }
    set_paused(0i32);
    return 1i32;
}

unsafe fn session_matches() -> i32 {
    let mut b: Backup = unsafe { core::mem::zeroed::<Backup>() };
    let mut value: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
    let mut count: i32 = (if (two_links(g_engine.plan.mode) != 0) { 2i32 } else { 1i32 });
    if (!(!(g_guard).is_null()) || (original((&raw mut b)) != count)) {
        return 0i32;
    }
    {
        let mut i: i32 = 0i32;
        while (i < count) {
            {
                let mut k: i32 = (if (i != 0) { g_lanChosen } else { g_chosen });
                let mut net: *mut Snapshot = ((&raw mut b.net as *mut Snapshot)).wrapping_offset((i as isize));
                if ((((k < 0i32) || (k >= g_cardcount)) || !((same_path((&raw mut g_cards[k as usize].guid as *mut u16), (&raw mut (*net).guid as *mut u16)) != 0))) || ((*net).mask != g_cards[k as usize].mask)) {
                    return 0i32;
                }
                if ((count == 2i32) || (g_engine.plan.mode == GAME_SINGLE)) {
                    let mut luid: u64 = 0u64;
                    if ((ConvertInterfaceIndexToLuid(g_cards[k as usize].idx, (&raw mut luid)) != 0) || (luid != g_cards[k as usize].luid)) {
                        return 0i32;
                    }
                }
                {
                    let mut f: i32 = 0i32;
                    while (f < 2i32) {
                        if (((*net).mask & (1u32 << f)) != 0) {
                            if (!((readstatic(net, f, (&raw mut value as *mut u16)) != 0)) || !((weq((&raw mut value as *mut u16), loopip(f)) != 0))) {
                                return 0i32;
                            }
                        }
                        f += 1;
                    }
                }
            }
            i += 1;
        }
    }
    return (((g_engine.plan.mode < VPN_FULL) || (vpn_path((&raw mut g_engine.plan.primary), g_engine.plan.mode) != 0)) as i32);
}

static mut g_watch: RouteWatch = unsafe { core::mem::zeroed::<RouteWatch>() };

unsafe fn probe_due(mut w: *mut RouteWatch, mut tick: u64, mut valid: i32) -> i32 {
    if !((valid != 0)) {
        (*w).consecutive = 0i32;
        return 0i32;
    }
    if ((*w).consecutive < 2i32) {
        ({ let __at = &raw mut (*w).consecutive; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    }
    if (((*w).consecutive < 2i32) || (tick < (*w).again)) {
        return 0i32;
    }
    (*w).again = (tick + 15000u64);
    (*w).consecutive = 0i32;
    return 1i32;
}

unsafe fn monitor_session() {
    if ((((g_state != ONLINE) || !((g_engine.plan.mode != 0))) || (g_leaving != 0)) || !(!(g_guard).is_null())) {
        g_watch = unsafe { core::mem::zeroed::<RouteWatch>() };
        return ;
    }
    let mut t: u64 = now();
    if (t < g_watch.next) {
        return ;
    }
    g_watch.next = (t + 1500u64);
    if (is_paused() != 0) {
        if (((((((g_engine.plan.mode >= VPN_FULL) && (g_pathRequired != 0)) && !(!(g_diagThread).is_null())) && !((g_retryingPath != 0))) && !((g_changeDNS.active != 0))) && (WaitForSingleObject(g_guard, 0u32) == 258u32)) && (probe_due((&raw mut g_watch), t, session_matches()) != 0)) {
            start_path_test();
        }
        return ;
    }
    g_watch.again = 0u64;
    g_watch.consecutive = 0i32;
    if (session_matches() != 0) {
        return ;
    }
    set_paused(1i32);
    g_pathRequired = 1i32;
    say((if (g_engine.plan.mode == GAME_SINGLE) { w!("Rede ou DNS mudou. Consultas suspensas até confirmar a placa e o DNS.") } else { (if (g_engine.plan.mode >= VPN_FULL) { w!("Rota ou DNS mudou. Consultas suspensas até a VPN e as placas serem confirmadas.") } else { w!("DNS alterado. Consultas suspensas. Use Proteção e Retestar rota.") }) }), 1i32);
    update_controls();
}

unsafe fn stats_changed() -> i32 {
    static mut s_prev: u32 = 0;
    let mut total: u32 = 0;
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    total = g_stats.count;
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    if (total == s_prev) {
        return 0i32;
    }
    s_prev = total;
    return 1i32;
}

static mut g_diag: DiagState = unsafe { core::mem::zeroed::<DiagState>() };

unsafe fn check_path_on(mut index: u32) -> i32 {
    let mut nonce: u32 = 0u32;
    if ((BCryptGenRandom(core::ptr::null_mut::<u8>(), ((&raw mut nonce) as *mut u8), 4u32, 2u32) != 0) || !((nonce != 0))) {
        return 0i32;
    }
    let mut host: [i8; 64] = unsafe { core::mem::zeroed::<[i8; 64]>() };
    let mut fqdn: [u16; 66] = unsafe { core::mem::zeroed::<[u16; 66]>() };
    canary_name((&raw mut host as *mut i8), nonce);
    let mut n: i32 = len((&raw mut host as *mut i8));
    host[n as usize] = 46i8;
    host[(n + 1i32) as usize] = 0i8;
    wide((&raw mut fqdn as *mut u16), 66i32, (&raw mut host as *mut i8));
    core::sync::atomic::AtomicU32::from_ptr((&raw mut g_canarySeen)).store(0u32, Ordering::Release);
    core::sync::atomic::AtomicU32::from_ptr((&raw mut g_canaryId)).store(nonce, Ordering::Release);
    let mut list: *mut u8 = core::ptr::null_mut::<u8>();
    let mut found: i32 = 0i32;
    let mut rc: i32 = 0;
    if (index != 0) {
        let mut q: QueryRequest = QueryRequest { version: 1u32, name: (&raw mut fqdn as *mut u16), type_: 1u16, options: 4424u64, index: index, ..unsafe { core::mem::zeroed::<QueryRequest>() } };
        let mut r: QueryResult = QueryResult { version: 1u32, ..unsafe { core::mem::zeroed::<QueryResult>() } };
        rc = DnsQueryEx(((&raw mut q) as *mut u8), ((&raw mut r) as *mut u8), core::ptr::null_mut::<u8>());
        if !((rc != 0)) {
            rc = (r.status as i32);
        }
        list = r.records;
    } else {
        rc = DnsQuery_W((&raw mut fqdn as *mut u16), 1u16, 4424u32, core::ptr::null_mut::<u8>(), (&raw mut list), core::ptr::null_mut::<u8>());
    }
    if !((rc != 0)) {
        {
            let mut v: *mut ARecord = (list as *mut ARecord);
            while !(v).is_null() {
                {
                    if ((((((((*v).type_ as i32) == 1i32) && (((*v).dataLen as i32) == 4i32)) && (((*v).a[0usize] as i32) == 192i32)) && !(((*v).a[1usize] != 0))) && (((*v).a[2usize] as i32) == 2i32)) && (((*v).a[3usize] as i32) == 42i32)) {
                        found = 1i32;
                    }
                }
                v = ((*v).next as *mut ARecord);
            }
        }
    }
    if !(list).is_null() {
        DnsFree(list, 1i32);
    }
    core::sync::atomic::AtomicU32::from_ptr((&raw mut g_canaryId)).store(0u32, Ordering::Release);
    return (((found != 0) && (core::sync::atomic::AtomicU32::from_ptr((&raw mut g_canarySeen)).load(Ordering::Acquire) == nonce)) as i32);
}

unsafe fn prepare_path_test() {
    ({ let __slot = &raw mut g_diag.vpn; *__slot = ({ let __slot = &raw mut g_diag.lan; *__slot = 0u32; *__slot }); *__slot });
    g_diag.failure = 0i32;
    if (g_engine.plan.mode == GAME_SINGLE) {
        g_diag.lan = g_cards[g_chosen as usize].idx;
    } else {
        if (two_links(g_engine.plan.mode) != 0) {
            g_diag.vpn = g_cards[g_chosen as usize].idx;
            g_diag.lan = g_cards[g_lanChosen as usize].idx;
        }
    }
}

unsafe fn check_path() -> i32 {
    g_diag.failure = 0i32;
    if !((check_path_on(0u32) != 0)) {
        g_diag.failure = 1i32;
    } else {
        if ((g_diag.vpn != 0) && !((check_path_on(g_diag.vpn) != 0))) {
            g_diag.failure = 2i32;
        } else {
            if ((g_diag.lan != 0) && !((check_path_on(g_diag.lan) != 0))) {
                g_diag.failure = 3i32;
            }
        }
    }
    return (!((g_diag.failure != 0)) as i32);
}

unsafe fn path_message() -> *mut u16 {
    return (if (g_diag.failure == 2i32) { w!("DNS da interface virtual não confirmado. Sessão suspensa. Confira a X-VPN.") } else { (if (g_diag.failure == 3i32) { w!("DNS da rede direta não confirmado. Confira o adaptador e reteste em Proteção.") } else { w!("Windows não confirmado. Consultas suspensas. Abra Proteção para retestar.") }) });
}

unsafe extern "C" fn path_worker(mut unused: *mut u8) -> u32 {
    let _ = unused;
    g_diag.path = check_path();
    return 0u32;
}

unsafe fn defer_login_check() -> i32 {
    if ((((((((g_state != ONLINE) || !((g_firstPath != 0))) || !((g_pathRequired != 0))) || !((g_loginLaunching != 0))) || !((g_pathRetryUntil != 0))) || (now() >= g_pathRetryUntil)) || (g_leaving != 0)) || !(!(g_guard).is_null())) {
        return 0i32;
    }
    g_retryingPath = 1i32;
    g_pathRetryAt = (now() + 2000u64);
    say(w!("Aguardando a confirmação do DNS pelo Windows. Consultas continuam suspensas."), 0i32);
    return 1i32;
}

unsafe fn start_path_test() {
    if (((((g_state != ONLINE) || !((g_engine.plan.mode != 0))) || !(g_diagThread).is_null()) || !((g_pathRequired != 0))) || (g_leaving != 0)) {
        return ;
    }
    g_pathOnly = 1i32;
    g_diag.path = 0i32;
    prepare_path_test();
    if (session_matches() != 0) {
        g_diagThread = thread((path_worker as *const () as *mut u8), core::ptr::null_mut::<u8>());
    }
    if !(!(g_diagThread).is_null()) {
        g_pathOnly = 0i32;
        if (defer_login_check() != 0) {
            update_controls();
            return ;
        }
        ({ let __slot = &raw mut g_loginLaunching; *__slot = ({ let __slot = &raw mut g_loginPending; *__slot = 0i32; *__slot }); *__slot });
    }
    say((if !(g_diagThread).is_null() { w!("Verificando se o Windows consulta o Brisa...") } else { w!("Rota ou DNS indisponível. Verifique a conexão e use Proteção para retestar.") }), (!(!(g_diagThread).is_null()) as i32));
    update_controls();
}

unsafe fn finish_path_test() {
    CloseHandle(g_diagThread);
    g_diagThread = core::ptr::null_mut::<u8>();
    g_pathOnly = 0i32;
    if (g_state != ONLINE) {
        return ;
    }
    if ((((g_diag.path != 0) && !(g_guard).is_null()) && (WaitForSingleObject(g_guard, 0u32) == 258u32)) && (session_matches() != 0)) {
        g_retryingPath = 0i32;
        ({ let __slot = &raw mut g_pathRetryUntil; *__slot = ({ let __slot = &raw mut g_pathRetryAt; *__slot = 0u64; *__slot }); *__slot });
        let mut resumed: i32 = (!((g_firstPath != 0)) as i32);
        g_pathRequired = 0i32;
        set_paused(0i32);
        if (resumed != 0) {
            DnsFlushResolverCache();
        }
        say((if (g_engine.plan.mode == GAME_SINGLE) { w!("DNS confirmado no Windows e na placa. Confira a conexão no app da X-VPN.") } else { (if (g_diag.lan != 0) { w!("DNS confirmado no Windows, na VPN e na rede direta. Agora abra o jogo.") } else { w!("Consulta de teste do Windows recebida pelo Brisa. Confira também o navegador.") }) }), 0i32);
        if (g_firstPath != 0) {
            g_firstPath = 0i32;
            connected();
        }
    } else {
        if (defer_login_check() != 0) {
            update_controls();
            return ;
        }
        g_retryingPath = 0i32;
        say(path_message(), 1i32);
        ({ let __slot = &raw mut g_loginLaunching; *__slot = ({ let __slot = &raw mut g_loginPending; *__slot = 0i32; *__slot }); *__slot });
    }
    update_controls();
}

unsafe extern "C" fn diagnostic_worker(mut ignored: *mut u8) -> u32 {
    let _ = ignored;
    g_diag.path = check_path();
    let mut q: [u8; 320] = unsafe { core::mem::zeroed::<[u8; 320]>() };
    let mut a: [u8; 65535] = unsafe { core::mem::zeroed::<[u8; 65535]>() };
    let mut r: Result = unsafe { core::mem::zeroed::<Result>() };
    {
        let mut i: i32 = 0i32;
        while ((i < 3i32) && !((is_paused() != 0))) {
            {
                let mut n: i32 = makequery((&raw mut q as *mut u8), (if (i != 0) { cstr!("dnssec-failed.org") } else { cstr!("cloudflare.com") }), 1i32, (10516i32 + i));
                q[3usize] = ((if (i == 2i32) { 16i32 } else { 32i32 }) as u8);
                q[11usize] = 1u8;
                let mut opt: [u8; 11] = [0u8, 0u8, 41u8, 4u8, 208u8, 0u8, 0u8, 128u8, 0u8, 0u8, 0u8];
                bytes(((&raw mut q as *mut u8)).wrapping_offset((n as isize)), (&raw mut opt as *mut u8), 11i32);
                n += 11i32;
                let mut m: i32 = resolve((&raw mut g_diag.plan), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 1i32, (&raw mut r));
                if (((m < 12i32) || (r.block != 0)) || (r.code < 0i32)) {
                    i += 1;
                    continue;
                }
                if !((i != 0)) {
                    g_diag.signedOK = ((((r.code == 0i32) && (((*(&raw mut r.ip as *mut i8)) as i32) != 0)) && (((a[3usize] as i32) & 32i32) != 0)) as i32);
                }
                if (i == 1i32) {
                    g_diag.bogus = ((r.code == 2i32) as i32);
                }
                if (i == 2i32) {
                    g_diag.cd = ((((r.code == 0i32) && (((*(&raw mut r.ip as *mut i8)) as i32) != 0)) && !((((a[3usize] as i32) & 32i32) != 0))) as i32);
                }
            }
            i += 1;
        }
    }
    return 0u32;
}

unsafe fn begin_diagnostic() {
    if (((((g_state != ONLINE) || !((g_engine.plan.mode != 0))) || !(g_diagThread).is_null()) || !((session_matches() != 0))) || (is_paused() != 0)) {
        say(w!("Conecte no modo exclusivo ou X-VPN com a rota ativa para verificar."), 1i32);
        return ;
    }
    if (MessageBoxW(g_mainwin, w!("O teste envia ao Windows nomes aleatórios sob example.com. Se houver desvio ele poderá chegar a outro DNS. O servidor escolhido receberá consultas a cloudflare.com e dnssec-failed.org.\n\nContinuar?"), w!("Brisa DNS"), 292u32) != 6i32) {
        return ;
    }
    g_pathOnly = 0i32;
    zero(((&raw mut g_diag) as *mut u8), 271304i32);
    g_diag.plan.primary = g_engine.plan.primary;
    g_diag.plan.mode = g_engine.plan.mode;
    prepare_path_test();
    g_diagThread = thread((diagnostic_worker as *const () as *mut u8), core::ptr::null_mut::<u8>());
    say((if !(g_diagThread).is_null() { w!("Verificando o caminho do Windows e o comportamento DNSSEC...") } else { w!("Não foi possível iniciar o teste.") }), (!(!(g_diagThread).is_null()) as i32));
    update_controls();
}

unsafe fn finish_diagnostic() {
    CloseHandle(g_diagThread);
    g_diagThread = core::ptr::null_mut::<u8>();
    update_controls();
    if (((g_state != ONLINE) || (is_paused() != 0)) || !((session_matches() != 0))) {
        say(w!("Sessão alterada. Diagnóstico descartado."), 1i32);
        return ;
    }
    if !((g_diag.path != 0)) {
        g_pathRequired = 1i32;
        set_paused(1i32);
        update_controls();
    }
    let mut sec: i32 = ((((g_diag.signedOK != 0) && (g_diag.bogus != 0)) && (g_diag.cd != 0)) as i32);
    let mut report: [u16; 850] = unsafe { core::mem::zeroed::<[u16; 850]>() };
    wsprintfW((&raw mut report as *mut u16), w!("Windows → Brisa    %s\nRota do servidor    %s\n\nDNSSEC do provedor    %s\nDomínio assinado com AD    %s\nAssinatura inválida com SERVFAIL    %s\nResposta com validação desativada (CD)    %s\n\nO teste cobre estas consultas. Navegadores, outros apps e a VPN podem usar DNS próprio. Confira também o IP público e os resolvedores em dnscheck.tools."), (if (g_diag.path != 0) { (if (g_diag.plan.mode == GAME_SINGLE) { w!("Windows e placa confirmados") } else { (if (g_diag.lan != 0) { w!("Windows e duas interfaces confirmados") } else { w!("Confirmado para uma consulta") }) }) } else { (if (g_diag.failure == 3i32) { w!("Falha na rede direta") } else { (if (g_diag.failure == 2i32) { w!("Falha na interface virtual") } else { w!("Não confirmado") }) }) }), (if (g_diag.plan.mode == GAME_SINGLE) { w!("Rede selecionada. Túnel não verificado") } else { (if (g_diag.plan.mode >= VPN_FULL) { w!("Interface virtual selecionada") } else { w!("Definida pelo Windows") }) }), (if (sec != 0) { w!("Comportamento compatível") } else { w!("Inconclusivo") }), (if (g_diag.signedOK != 0) { w!("Sim") } else { w!("Não") }), (if (g_diag.bogus != 0) { w!("Sim") } else { w!("Não") }), (if (g_diag.cd != 0) { w!("Sim") } else { w!("Não") }));
    if (g_edgeEnabled != 0) {
        let mut n: i32 = 0i32;
        while (report[n as usize] != 0) {
            n += 1;
        }
        wcopy(((&raw mut report as *mut u16)).wrapping_offset((n as isize)), (((1700u64 / 2u64) as i32) - n), w!("\n\nA exceção para o Edge está ativa. Este teste não verifica o navegador. Se o Edge não abrir sites, confira o endereço do DNS seguro e procure o nome desse servidor em Atividade. O provedor ou a VPN também podem bloqueá-lo."));
    }
    say((if !((g_diag.path != 0)) { path_message() } else { (if (sec != 0) { w!("Consulta do Windows recebida. Testes DNSSEC compatíveis.") } else { w!("Consulta recebida. Resultado DNSSEC inconclusivo.") }) }), ((!((g_diag.path != 0)) || !((sec != 0))) as i32));
    MessageBoxW(g_mainwin, (&raw mut report as *mut u16), w!("Brisa DNS   /   Diagnóstico"), ((if ((g_diag.path != 0) && (sec != 0)) { 64i32 } else { 48i32 }) as u32));
}
