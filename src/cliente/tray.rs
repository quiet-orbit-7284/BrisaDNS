#[repr(C)]
#[derive(Copy, Clone)]
struct TrayPrefs {
    version: u32,
    alerts: u32,
    background: u32,
}
const _: () = assert!(core::mem::size_of::<TrayPrefs>() == 12);

#[repr(C)]
#[derive(Copy, Clone)]
struct IndicatorState {
    painted: i32,
    stable: i32,
    attempting: i32,
    provider: *mut u16,
    retry: u64,
}
const _: () = assert!(core::mem::size_of::<IndicatorState>() == 32);

static mut g_trayPrefs: TrayPrefs = TrayPrefs { version: 1u32, alerts: 1u32, background: 1u32 };

unsafe fn load_tray_prefs() {
    let mut p: TrayPrefs = unsafe { core::mem::zeroed::<TrayPrefs>() };
    let mut size: u32 = 12u32;
    if ((((!((RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("Bandeja1"), 8u32, core::ptr::null_mut::<u32>(), ((&raw mut p) as *mut u8), (&raw mut size)) != 0)) && ((size as u64) == 12u64)) && (p.version == 1u32)) && (p.alerts <= 1u32)) && (p.background <= 1u32)) {
        g_trayPrefs = p;
    }
}

unsafe fn toggle_tray_pref(mut id: i32) {
    let mut p: TrayPrefs = g_trayPrefs;
    if (id == ALERTS) {
        p.alerts ^= 1u32;
    } else {
        p.background ^= 1u32;
    }
    if !((putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Bandeja1"), ((&raw mut p) as *mut u8), 12u32, 0i32) != 0)) {
        say(w!("Não foi possível salvar esta opção. A configuração anterior foi mantida."), 1i32);
        return ;
    }
    g_trayPrefs = p;
    if (id == ALERTS) {
        say((if (p.alerts != 0) { w!("Notificações ativadas. Confira também as permissões de notificações do Windows.") } else { w!("Notificações desativadas. O ícone de estado continuará na bandeja.") }), 0i32);
    } else {
        say((if (p.background != 0) { w!("Com o início automático ativo, o Brisa abrirá na bandeja ao entrar no Windows.") } else { w!("A janela ficará visível ao iniciar com o Windows.") }), 0i32);
    }
}

unsafe fn tray_notice(mut title: *mut u16, mut message: *mut u16, mut warning: i32) {
    if (!((g_trayon != 0)) || !((g_trayPrefs.alerts != 0))) {
        return ;
    }
    let mut info: Tray = g_tray;
    info.flags = 16u32;
    info.flags2 = ((128i32 | (if (warning != 0) { 2i32 } else { 1i32 })) as u32);
    wcopy((&raw mut info.title as *mut u16), ((128u64 / 2u64) as i32), title);
    wcopy((&raw mut info.info as *mut u16), ((512u64 / 2u64) as i32), message);
    Shell_NotifyIconW(1u32, (&raw mut info));
}

const TS_OFF: i32 = 0;
const TS_ON: i32 = 1;
const TS_WAIT: i32 = 2;
const TS_PAUSE: i32 = 3;
const TS_LOCAL: i32 = 4;
const TS_REPAIR: i32 = 5;
const TS_END: i32 = 6;

static mut g_indicator: IndicatorState = unsafe { core::mem::zeroed::<IndicatorState>() };

unsafe fn session_view() -> i32 {
    if (g_state == NEEDS_RESTORE) {
        return TS_REPAIR;
    }
    if ((g_state == STOPPING) && (g_loginPending != 0)) {
        return TS_WAIT;
    }
    if (((g_state == REVERTING) || (g_state == STOPPING)) || (g_state == RECOVERING)) {
        return TS_END;
    }
    if (g_state == ONLINE) {
        if (((g_pathRequired != 0) || (is_paused() != 0)) || (g_firstPath != 0)) {
            return (if (((g_pathOnly != 0) && !(g_diagThread).is_null()) || (g_retryingPath != 0)) { TS_WAIT } else { TS_PAUSE });
        }
        return (if (g_localOnly != 0) { TS_LOCAL } else { TS_ON });
    }
    if (((g_loginPending != 0) || (g_state == CHECKING)) || (g_state == APPLYING)) {
        return TS_WAIT;
    }
    return TS_OFF;
}

unsafe fn tray_icon_id(mut phase: i32) -> i32 {
    static mut s_icon: [i32; 7] = [2i32, 3i32, 4i32, 5i32, 6i32, 7i32, 4i32];
    return s_icon[phase as usize];
}

unsafe fn public_provider() -> *mut u16 {
    let mut host: *mut i8 = (&raw mut g_engine.plan.primary.host as *mut i8);
    if (same(host, cstr!("dns.nextdns.io")) != 0) {
        return w!("NextDNS");
    }
    if ((same(host, cstr!("cloudflare-dns.com")) != 0) || (same(host, cstr!("one.one.one.one")) != 0)) {
        return w!("Cloudflare");
    }
    if (same(host, cstr!("dns.adguard-dns.com")) != 0) {
        return w!("AdGuard");
    }
    if (same(host, cstr!("dns.quad9.net")) != 0) {
        return w!("Quad9");
    }
    if (same(host, cstr!("dns.google")) != 0) {
        return w!("Google");
    }
    if ((same(host, cstr!("dns.controld.com")) != 0) || (same(host, cstr!("freedns.controld.com")) != 0)) {
        return w!("Control D");
    }
    return protocol(g_engine.plan.primary.proto);
}

unsafe fn tray_caption(mut phase: i32) -> *mut u16 {
    'sair: {
        match phase {
            1 => {
                return w!("DNS conectado");
            },
            4 => {
                return w!("Proxy local ativo");
            },
            2 => {
                return w!("Conectando");
            },
            3 => {
                return w!("DNS suspenso");
            },
            6 => {
                return w!("Finalizando");
            },
            5 => {
                return w!("Restauração pendente");
            },
            _ => {
                return w!("DNS desconectado");
            },
        }
    }
}

unsafe fn tray_paint(mut phase: i32, mut provider: *mut u16) {
    if (((g_trayon != 0) && (g_indicator.painted == phase)) && (g_indicator.provider == provider)) {
        return ;
    }
    if (!((g_trayon != 0)) && (now() < g_indicator.retry)) {
        return ;
    }
    g_tray.icon = LoadIconW(g_instance, ((tray_icon_id(phase) as u64) as usize as *mut u16));
    if !(!(g_tray.icon).is_null()) {
        g_tray.icon = LoadIconW(g_instance, (1u64 as usize as *mut u16));
    }
    if !(!(g_tray.icon).is_null()) {
        g_tray.icon = LoadIconW(core::ptr::null_mut::<u8>(), (32512u64 as usize as *mut u16));
    }
    if !(provider).is_null() {
        wsprintfW((&raw mut g_tray.tip as *mut u16), w!("Brisa DNS  ·  %s  ·  %s"), tray_caption(phase), provider);
    } else {
        wsprintfW((&raw mut g_tray.tip as *mut u16), w!("Brisa DNS  ·  %s"), tray_caption(phase));
    }
    g_tray.flags = 7u32;
    let mut prev: i32 = g_trayon;
    g_trayon = Shell_NotifyIconW(((if (prev != 0) { 1i32 } else { 0i32 }) as u32), (&raw mut g_tray));
    if !((g_trayon != 0)) {
        g_trayon = Shell_NotifyIconW(((if (prev != 0) { 0i32 } else { 1i32 }) as u32), (&raw mut g_tray));
    }
    if !((g_trayon != 0)) {
        g_indicator.retry = (now() + 3000u64);
        if (!((g_leaving != 0)) && !((IsWindowVisible(g_mainwin) != 0))) {
            ShowWindow(g_mainwin, 9i32);
        }
    }
    g_indicator.painted = phase;
    g_indicator.provider = provider;
}

unsafe fn tray_sync() {
    if !((g_tray.cb != 0)) {
        return ;
    }
    let mut phase: i32 = session_view();
    let mut old: i32 = g_indicator.stable;
    let mut provider: *mut u16 = (if ((phase == TS_ON) || (phase == TS_LOCAL)) { public_provider() } else { core::ptr::null_mut::<u16>() });
    tray_paint(phase, provider);
    if (phase == TS_END) {
        return ;
    }
    if (phase == TS_WAIT) {
        if !((old != 0)) {
            g_indicator.attempting = 1i32;
        }
        return ;
    }
    let mut attempted: i32 = g_indicator.attempting;
    g_indicator.attempting = 0i32;
    g_indicator.stable = phase;
    if (old == phase) {
        if ((((phase == TS_OFF) && (attempted != 0)) && (g_errorText != 0)) && !((g_leaving != 0))) {
            tray_notice(w!("Brisa DNS · Falha ao conectar"), w!("O DNS não foi ativado. Abra o Brisa para conferir o motivo."), 1i32);
        }
        return ;
    }
    if (phase == TS_ON) {
        let mut msg: [u16; 170] = unsafe { core::mem::zeroed::<[u16; 170]>() };
        wsprintfW((&raw mut msg as *mut u16), w!("%s  ·  %s"), provider, (if (g_engine.plan.mode == GAME_SINGLE) { w!("Uma placa · VPN não verificada") } else { (if (g_engine.plan.mode == GAME_PAIR) { w!("Jogos · Compatibilidade") } else { (if (g_engine.plan.mode == VPN_SPLIT) { w!("VPN e rede do jogo") } else { (if (g_engine.plan.mode == VPN_FULL) { w!("DNS pelo túnel da VPN") } else { (if (g_engine.plan.mode != 0) { w!("Modo exclusivo") } else { w!("Modo de compatibilidade") }) }) }) }) }));
        tray_notice((if (old == TS_PAUSE) { w!("Brisa DNS · Conexão retomada") } else { w!("Brisa DNS · DNS conectado") }), (&raw mut msg as *mut u16), 0i32);
    } else {
        if (phase == TS_LOCAL) {
            tray_notice(w!("Brisa DNS · Proxy local conectado"), w!("Escutando em 127.0.0.1:5354. O DNS do Windows foi mantido."), 0i32);
        } else {
            if (phase == TS_PAUSE) {
                tray_notice(w!("Brisa DNS · DNS suspenso"), w!("A rota de DNS não foi confirmada. Abra Proteção e clique em Retestar rota."), 1i32);
            } else {
                if (phase == TS_REPAIR) {
                    tray_notice(w!("Brisa DNS · Restauração pendente"), w!("Abra o Brisa e confira o adaptador antes de usar Restaurar DNS."), 1i32);
                } else {
                    if (old == TS_LOCAL) {
                        tray_notice(w!("Brisa DNS · Proxy local desconectado"), w!("O proxy local foi encerrado. O DNS do Windows foi mantido."), 0i32);
                    } else {
                        if ((old == TS_ON) || (old == TS_PAUSE)) {
                            tray_notice(w!("Brisa DNS · DNS desconectado"), (if (g_errorText != 0) { w!("A sessão terminou com um aviso. Confira a conexão no Brisa.") } else { w!("O Brisa encerrou a sessão de DNS no adaptador.") }), g_errorText);
                        }
                    }
                }
            }
        }
    }
}

unsafe fn tray_add() {
    g_tray.cb = 976u32;
    g_tray.win = g_mainwin;
    g_tray.id = 1u32;
    g_tray.msg = 32800u32;
    g_trayon = 0i32;
    g_indicator.retry = 0u64;
    tray_sync();
}

unsafe fn start_hidden() -> i32 {
    return ((((((g_loginArgument != 0) && (g_loginEnabled != 0)) && (g_loginPending != 0)) && (g_trayPrefs.background != 0)) && (g_trayon != 0)) as i32);
}
