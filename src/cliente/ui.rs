#[repr(C)]
#[derive(Copy, Clone)]
struct Options {
    version: u32,
    mode: u32,
    cache: u32,
    dark: u32,
}
const _: () = assert!(core::mem::size_of::<Options>() == 16);

#[repr(C)]
#[derive(Copy, Clone)]
struct Pref {
    version: u32,
    idx: u32,
    url: [u16; 770],
    ips: [u16; 150],
    rules: [u16; 30001],
}
const _: () = assert!(core::mem::size_of::<Pref>() == 61852);
const _: () = assert!(core::mem::offset_of!(Pref, version) == 0);
const _: () = assert!(core::mem::offset_of!(Pref, idx) == 4);
const _: () = assert!(core::mem::offset_of!(Pref, url) == 8);
const _: () = assert!(core::mem::offset_of!(Pref, ips) == 1548);
const _: () = assert!(core::mem::offset_of!(Pref, rules) == 1848);

#[repr(C)]
#[derive(Copy, Clone)]
struct ProbeState {
    plan: Plan,
    name: [i8; 256],
    result: Result,
    type_: i32,
    ok: i32,
}
const _: () = assert!(core::mem::size_of::<ProbeState>() == 271912);

static mut g_options: Options = Options { version: 1u32, mode: 1u32, cache: 1u32, dark: 0u32 };

const HOME: i32 = 1;
const SERVERS: i32 = 2;
const RULES: i32 = 3;
const LOG: i32 = 4;
const RECOVER: i32 = 5;
const CONNECT: i32 = 6;
const ADAPTER: i32 = 7;
const REFRESH: i32 = 8;
const CHOOSE: i32 = 9;
const PROFILE: i32 = 10;
const URL: i32 = 11;
const IPS: i32 = 12;
const DOMAIN: i32 = 13;
const TEST: i32 = 14;
const SAVE: i32 = 15;
const EDITOR: i32 = 16;
const CHECKRULES: i32 = 17;
const SAVERULES: i32 = 18;
const RECORD: i32 = 19;
const CLEAR: i32 = 20;
const HIST: i32 = 21;
const TYPE: i32 = 22;
const EXITAPP: i32 = 23;
const OPENAPP: i32 = 24;
const RANK: i32 = 25;
const SETTINGS: i32 = 26;
const STARTUP: i32 = 27;
const RESUME: i32 = 28;
const CAPACITY: i32 = 29;
const DETAIL: i32 = 30;
const GEO: i32 = 31;
const LATEST: i32 = 32;
const RANKFILTER: i32 = 33;
const EGRESS: i32 = 34;
const SECURITY: i32 = 35;
const MODE: i32 = 36;
const CACHEBTN: i32 = 37;
const EMPTYCACHE: i32 = 38;
const DIAG: i32 = 39;
const THEME: i32 = 40;
const FULL: i32 = 41;
const IMPORTFILE: i32 = 42;
const EXPORTFILE: i32 = 43;
const LAN: i32 = 44;
const GAMECHECK: i32 = 45;
const MYDNS: i32 = 46;
const QUICK1: i32 = 47;
const QUICK2: i32 = 48;
const QUICK3: i32 = 49;
const QUICK4: i32 = 50;
const MOREQUICK: i32 = 51;
const SAVEDLIST: i32 = 52;
const SVNAME: i32 = 53;
const SVTEMPLATE: i32 = 54;
const SVURL: i32 = 55;
const SVIPS: i32 = 56;
const SVNEW: i32 = 57;
const SVDELETE: i32 = 58;
const SVSAVE: i32 = 59;
const SVUSE: i32 = 60;
const SVFROM: i32 = 61;
const SVNEXT: i32 = 62;
const ALERTS: i32 = 63;
const BACKGROUND: i32 = 64;
const DEVICE: i32 = 65;
const PCNAME: i32 = 66;
const CLEARPC: i32 = 67;
const SVDEVICE: i32 = 68;
const SVPCNAME: i32 = 69;
const SVCLEARPC: i32 = 70;
const EDGE_DNS: i32 = 71;
const MARK_PAGE: i32 = 72;
const RANK_RESET: i32 = 73;
const FAST_LOGIN: i32 = 74;
const FIX_LOGIN: i32 = 75;
const TRY_LOGIN: i32 = 76;
const AUTO_OPEN: i32 = 77;
const GAME_PREP: i32 = 78;
const MODE_LINK: i32 = 79;
const BOOK_LINK: i32 = 80;
const GAME_IPV4: i32 = 81;
const LASTID: i32 = 82;

const IDLE: i32 = 0;
const PROBING: i32 = 1;
const CHECKING: i32 = 2;
const APPLYING: i32 = 3;
const ONLINE: i32 = 4;
const REVERTING: i32 = 5;
const STOPPING: i32 = 6;
const RECOVERING: i32 = 7;
const NEEDS_RESTORE: i32 = 8;

static mut g_prefs: Pref = unsafe { core::mem::zeroed::<Pref>() };

static mut g_mainwin: *mut u8 = core::ptr::null_mut();

static mut g_instance: *mut u8 = core::ptr::null_mut();

static mut g_ctrl: [*mut u8; 82] = unsafe { core::mem::zeroed::<[*mut u8; 82]>() };

static mut g_font: [*mut u8; 11] = unsafe { core::mem::zeroed::<[*mut u8; 11]>() };

static mut g_white: *mut u8 = core::ptr::null_mut();

static mut g_vis: [i32; 82] = unsafe { core::mem::zeroed::<[i32; 82]>() };

static mut g_page: i32 = 0;

static mut g_state: i32 = 0;

static mut g_scale: i32 = 100i32;

static mut g_leaving: i32 = 0;

static mut g_trayon: i32 = 0;

static mut g_traymsg: i32 = 0;

static mut g_lanChosen: i32 = (-1i32);

static mut g_lanMap: [i32; 64] = unsafe { core::mem::zeroed::<[i32; 64]>() };

static mut g_lanCount: i32 = 0;

static mut g_localOnly: i32 = 0;

static mut g_chosen: i32 = 0;

static mut g_latency: i32 = (-1i32);

static mut g_errorText: i32 = 0;

static mut g_readyOnce: i32 = 0;

static mut g_note: [u16; 600] = unsafe { core::mem::zeroed::<[u16; 600]>() };

static mut g_testText: [u16; 512] = unsafe { core::mem::zeroed::<[u16; 512]>() };

static mut g_selectedHost: [u16; 260] = unsafe { core::mem::zeroed::<[u16; 260]>() };

static mut g_guard: *mut u8 = core::ptr::null_mut();

static mut g_stopSignal: *mut u8 = core::ptr::null_mut();

static mut g_readySignal: *mut u8 = core::ptr::null_mut();

static mut g_probeThread: *mut u8 = core::ptr::null_mut();

static mut g_tray: Tray = unsafe { core::mem::zeroed::<Tray>() };

static mut g_probe: ProbeState = unsafe { core::mem::zeroed::<ProbeState>() };

static mut g_full: i32 = 0;

static mut g_ox: i32 = 0;

static mut g_oy: i32 = 0;

static mut g_normalScale: i32 = 0;

static mut g_face: [i32; 82] = unsafe { core::mem::zeroed::<[i32; 82]>() };

static mut g_windowed: Rect = unsafe { core::mem::zeroed::<Rect>() };

static mut g_geometry: [Rect; 82] = unsafe { core::mem::zeroed::<[Rect; 82]>() };

static mut g_diagThread: *mut u8 = core::ptr::null_mut();

static mut g_pathOnly: i32 = 0;

static mut g_pathRequired: i32 = 0;

static mut g_firstPath: i32 = 0;

unsafe fn is_paused() -> i32 {
    return core::sync::atomic::AtomicI32::from_ptr((&raw mut g_trafficPaused)).load(Ordering::Acquire);
}

static mut g_modeMissing: i32 = 0;

unsafe fn load_options() {
    let mut o: Options = unsafe { core::mem::zeroed::<Options>() };
    let mut n: u32 = 16u32;
    let mut rc: i32 = RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("Protecao3"), 8u32, core::ptr::null_mut::<u32>(), ((&raw mut o) as *mut u8), (&raw mut n));
    g_modeMissing = (((rc == 2i32) || (rc == 3i32)) as i32);
    if (((((!((rc != 0)) && ((n as u64) == 16u64)) && (o.version == 1u32)) && (o.mode <= (GAME_SINGLE as u32))) && (o.cache <= 1u32)) && (o.dark <= 1u32)) {
        g_options = o;
    }
}

unsafe fn px(mut n: i32) -> i32 {
    return (((n * g_scale) + 50i32) / 100i32);
}

unsafe fn rect(mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> Rect {
    let mut r: Rect = Rect { l: (g_ox + px(x)), t: (g_oy + px(y)), r: (g_ox + px((x + w))), b: (g_oy + px((y + h))) };
    return r;
}

unsafe fn fillbox(mut dc: *mut u8, mut r: Rect, mut c: u32) {
    let mut b: *mut u8 = CreateSolidBrush(c);
    FillRect(dc, (&raw mut r), b);
    DeleteObject(b);
}

unsafe fn shape(mut dc: *mut u8, mut r: Rect, mut rad: i32, mut color: u32, mut outline: u32) {
    let mut b: *mut u8 = CreateSolidBrush(color);
    let mut pen: *mut u8 = CreatePen(0i32, 1i32, outline);
    let mut b0: *mut u8 = SelectObject(dc, b);
    let mut p0: *mut u8 = SelectObject(dc, pen);
    if (rad < 0i32) {
        Ellipse(dc, r.l, r.t, r.r, r.b);
    } else {
        RoundRect(dc, r.l, r.t, r.r, r.b, px(rad), px(rad));
    }
    SelectObject(dc, b0);
    SelectObject(dc, p0);
    DeleteObject(b);
    DeleteObject(pen);
}

unsafe fn card(mut dc: *mut u8, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    shape(dc, rect(x, y, w, h), 26i32, ((if (g_options.dark != 0) { ((((1451569i32 & 255i32) << 16i32) | (1451569i32 & 65280i32)) | ((1451569i32 >> 16i32) & 255i32)) } else { ((((16777215i32 & 255i32) << 16i32) | (16777215i32 & 65280i32)) | ((16777215i32 >> 16i32) & 255i32)) }) as u32), ((if (g_options.dark != 0) { ((((2768201i32 & 255i32) << 16i32) | (2768201i32 & 65280i32)) | ((2768201i32 >> 16i32) & 255i32)) } else { ((((14476776i32 & 255i32) << 16i32) | (14476776i32 & 65280i32)) | ((14476776i32 >> 16i32) & 255i32)) }) as u32));
}

unsafe fn label(mut dc: *mut u8, mut r: Rect, mut f: i32, mut color: u32, mut s: *mut u16, mut align: i32) {
    let mut prev: *mut u8 = SelectObject(dc, g_font[f as usize]);
    SetBkMode(dc, 1i32);
    SetTextColor(dc, color);
    DrawTextW(dc, s, (-1i32), (&raw mut r), (((((32i32 | 4i32) | 2048i32) | 32768i32) | align) as u32));
    SelectObject(dc, prev);
}

unsafe fn make_font(mut i: i32) -> *mut u8 {
    let mut size: [i32; 11] = [12i32, 15i32, 16i32, 19i32, 24i32, 30i32, 15i32, 14i32, 36i32, 17i32, 13i32];
    return CreateFontW((-px(size[i as usize])), 0i32, 0i32, 0i32, (if (((i == 2i32) || (i == 6i32)) || (i == 7i32)) { 400i32 } else { (if (((i == 4i32) || (i == 5i32)) || (i == 8i32)) { 700i32 } else { 600i32 }) }), 0u32, 0u32, 0u32, 1u32, 0u32, 0u32, 5u32, 0u32, (if (i == 6i32) { w!("Consolas") } else { w!("Segoe UI") }));
}

unsafe fn invalidate() {
    if !(g_mainwin).is_null() {
        InvalidateRect(g_mainwin, core::ptr::null_mut::<Rect>(), 0i32);
    }
}

unsafe fn current(mut id: i32) -> i32 {
    return (SendMessageW(g_ctrl[id as usize], 327u32, 0u64, 0i64) as i32);
}

unsafe fn sel(mut id: i32, mut j: i32) {
    SendMessageW(g_ctrl[id as usize], 334u32, (j as u64), 0i64);
}

unsafe fn add(mut id: i32, mut s: *mut u16) {
    SendMessageW(g_ctrl[id as usize], 323u32, 0u64, (s as usize as i64));
}

unsafe fn say(mut s: *mut u16, mut red: i32) {
    wcopy((&raw mut g_note as *mut u16), ((1200u64 / 2u64) as i32), s);
    g_errorText = red;
    invalidate();
}

unsafe fn protocol(mut p: i32) -> *mut u16 {
    return (if (p == DOH) { w!("DoH") } else { (if (p == DOT) { w!("DoT") } else { (if (p == PLAIN) { w!("UDP") } else { w!("Local") }) }) });
}

unsafe fn rcode(mut n: i32) -> *mut u16 {
    'sair: {
        match n {
            0 => {
                return w!("OK");
            },
            2 => {
                return w!("SERVFAIL");
            },
            3 => {
                return w!("NXDOMAIN");
            },
            5 => {
                return w!("Recusado");
            },
            -1 => {
                return w!("Sem resposta");
            },
            -2 => {
                return w!("Suspenso");
            },
            _ => {
                return w!("Erro DNS");
            },
        }
    }
}

unsafe fn getpref() -> i32 {
    g_prefs.version = 1u32;
    g_prefs.idx = (current(PROFILE) as u32);
    GetWindowTextW(g_ctrl[IPS as usize], (&raw mut g_prefs.ips as *mut u16), ((300u64 / 2u64) as i32));
    GetWindowTextW(g_ctrl[EDITOR as usize], (&raw mut g_prefs.rules as *mut u16), ((60002u64 / 2u64) as i32));
    return read_address(URL, (&raw mut g_prefs.url as *mut u16));
}

unsafe fn savepref() -> i32 {
    if !((getpref() != 0)) {
        return 0i32;
    }
    let mut plain: Blob = Blob { n: 61852u32, ptr: ((&raw mut g_prefs) as *mut u8) };
    let mut enc: Blob = unsafe { core::mem::zeroed::<Blob>() };
    if !((CryptProtectData((&raw mut plain), w!("Brisa DNS"), core::ptr::null_mut::<Blob>(), core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), 1u32, (&raw mut enc)) != 0)) {
        return 0i32;
    }
    let mut ok: i32 = putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Preferencias1"), enc.ptr, enc.n, 0i32);
    LocalFree(enc.ptr);
    return ok;
}

unsafe fn loadpref() -> i32 {
    let mut temp: [u8; 100000] = unsafe { core::mem::zeroed::<[u8; 100000]>() };
    let mut size: u32 = 100000u32;
    if (RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("Preferencias1"), 8u32, core::ptr::null_mut::<u32>(), (&raw mut temp as *mut u8), (&raw mut size)) != 0) {
        return 0i32;
    }
    let mut enc: Blob = Blob { n: size, ptr: (&raw mut temp as *mut u8) };
    let mut plain: Blob = unsafe { core::mem::zeroed::<Blob>() };
    if !((CryptUnprotectData((&raw mut enc), core::ptr::null_mut::<*mut u16>(), core::ptr::null_mut::<Blob>(), core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), 1u32, (&raw mut plain)) != 0)) {
        return 0i32;
    }
    let mut ok: i32 = (((plain.n as u64) == 61852u64) as i32);
    if (ok != 0) {
        bytes(((&raw mut g_prefs) as *mut u8), plain.ptr, 61852i32);
    }
    LocalFree(plain.ptr);
    ({ let __slot = &raw mut g_prefs.url[(((1540u64 / 2u64) as i32) - 1i32) as usize]; *__slot = ({ let __slot = &raw mut g_prefs.ips[(((300u64 / 2u64) as i32) - 1i32) as usize]; *__slot = ({ let __slot = &raw mut g_prefs.rules[(((60002u64 / 2u64) as i32) - 1i32) as usize]; *__slot = 0u16; *__slot }); *__slot }); *__slot });
    return ((((ok != 0) && (g_prefs.version == 1u32)) && (g_prefs.idx < (((4256u64 / 304u64) as i32) as u32))) as i32);
}

unsafe fn reset_test() {
    g_latency = (-1i32);
    (*(&raw mut g_testText as *mut u16)) = 0u16;
    invalidate();
}

unsafe fn setpreset() {
    let mut idx: i32 = current(PROFILE);
    if ((idx < 0i32) || (idx >= ((4256u64 / 304u64) as i32))) {
        return ;
    }
    let mut p: *mut Preset = ((&raw mut g_presets as *mut Preset)).wrapping_offset((idx as isize));
    let mut s: [u16; 250] = unsafe { core::mem::zeroed::<[u16; 250]>() };
    wide((&raw mut s as *mut u16), ((500u64 / 2u64) as i32), (&raw mut (*p).url as *mut i8));
    fill_address(URL, (&raw mut s as *mut u16));
    wide((&raw mut s as *mut u16), ((500u64 / 2u64) as i32), (&raw mut (*p).ips as *mut i8));
    SetWindowTextW(g_ctrl[IPS as usize], (&raw mut s as *mut u16));
    reset_test();
    update_controls();
    if (idx == 9i32) {
        fill_address(URL, w!(""));
        say(nextdns_help(), 0i32);
        SetFocus(g_ctrl[URL as usize]);
    } else {
        if (idx == 10i32) {
            say(w!("Substitua SEU-ID pelo ID do seu perfil no endereço HTTPS."), 0i32);
        } else {
            if (idx == CD_OPEN_PRESET) {
                say(w!("Control D p0 não filtra. Para bloqueios, escolha p2 ou o modelo com ID do perfil."), 0i32);
            } else {
                if (idx == CD_ADS_PRESET) {
                    say(w!("Control D p2 filtra anúncios e rastreadores. As regras da sua conta exigem o modelo com ID."), 0i32);
                } else {
                    if (idx == 11i32) {
                        say(w!("DNS comum envia os nomes consultados sem criptografia."), 1i32);
                    } else {
                        say(w!("Confira os campos e teste o servidor antes de conectar."), 0i32);
                    }
                }
            }
        }
    }
}

unsafe fn selected_lan() -> i32 {
    let mut item: i32 = current(LAN);
    return (if ((item >= 0i32) && (item < g_lanCount)) { g_lanMap[item as usize] } else { (-1i32) });
}

unsafe fn select_saved_lan(mut guid: *mut u16) -> i32 {
    {
        let mut j: i32 = 0i32;
        while (j < g_lanCount) {
            if (same_path((&raw mut g_cards[g_lanMap[j as usize] as usize].guid as *mut u16), guid) != 0) {
                sel(LAN, j);
                return 1i32;
            }
            j += 1;
        }
    }
    sel(LAN, (-1i32));
    return 0i32;
}

unsafe fn refresh() {
    SendMessageW(g_ctrl[LAN as usize], 331u32, 0u64, 0i64);
    g_lanCount = 0i32;
    let mut g: *mut Rect = ((&raw mut g_geometry as *mut Rect)).wrapping_offset((ADAPTER as isize));
    (*g).r = (if (two_links((g_options.mode as i32)) != 0) { 252i32 } else { 514i32 });
    MoveWindow(g_ctrl[ADAPTER as usize], (g_ox + px((*g).l)), (g_oy + px((*g).t)), px((*g).r), px((*g).b), 1i32);
    SendMessageW(g_ctrl[ADAPTER as usize], 331u32, 0u64, 0i64);
    readcards();
    {
        let mut i: i32 = 0i32;
        while (i < g_cardcount) {
            {
                let mut b: [u16; 220] = unsafe { core::mem::zeroed::<[u16; 220]>() };
                wsprintfW((&raw mut b as *mut u16), w!("%s%s   ·   %s"), (&raw mut g_cards[i as usize].label as *mut u16), (if (g_cards[i as usize].tunnel != 0) { w!("   [virtual]") } else { w!("") }), (if (g_cards[i as usize].mask == 3u32) { w!("IPv4 + IPv6") } else { (if (g_cards[i as usize].mask == 1u32) { w!("IPv4") } else { w!("IPv6") }) }));
                add(ADAPTER, (&raw mut b as *mut u16));
                if (g_cards[i as usize].lan != 0) {
                    g_lanMap[({ let __at = &raw mut g_lanCount; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = i;
                    add(LAN, (&raw mut g_cards[i as usize].label as *mut u16));
                }
            }
            i += 1;
        }
    }
    add(ADAPTER, w!("Somente proxy local   ·   127.0.0.1:5354"));
    let mut idx: i32 = 0i32;
    sel(LAN, (if (g_lanCount == 1i32) { 0i32 } else { (-1i32) }));
    if (g_options.mode == (GAME_SINGLE as u32)) {
        idx = (if (g_lanCount == 1i32) { g_lanMap[0usize] } else { (-1i32) });
    } else {
        if (g_options.mode >= (VPN_FULL as u32)) {
            idx = (-1i32);
            {
                let mut i: i32 = 0i32;
                while (i < g_cardcount) {
                    if ((g_cards[i as usize].tunnel != 0) && ((g_cards[i as usize].mask & 1u32) != 0)) {
                        if ((contains_ci((&raw mut g_cards[i as usize].label as *mut u16), cstr!("x-vpn")) != 0) || (contains_ci((&raw mut g_cards[i as usize].label as *mut u16), cstr!("xvpn")) != 0)) {
                            idx = i;
                            break;
                        }
                    }
                    i += 1;
                }
            }
        }
    }
    sel(ADAPTER, idx);
}

unsafe fn can_resume() -> i32 {
    return ((((((((((((g_state == NEEDS_RESTORE) && !((g_readyOnce != 0))) && (g_loginEnabled != 0)) && (g_profileSaved != 0)) && (g_last.valid != 0)) && !((g_last.local != 0))) && !((g_loginPending != 0))) && !((g_loginLaunching != 0))) && !(!(g_guard).is_null())) && !(!(g_geoThread).is_null())) && !(!(g_diagThread).is_null())) as i32);
}

unsafe fn update_controls() {
    sync_active();
    quick_labels();
    let mut editable: i32 = (((g_state == IDLE) || ((g_state == NEEDS_RESTORE) && !((g_readyOnce != 0)))) as i32);
    {
        let mut i: i32 = 1i32;
        while (i < LASTID) {
            if !(g_ctrl[i as usize]).is_null() {
                let mut ok: i32 = 1i32;
                if ((i >= DEVICE) && (i <= CLEARPC)) {
                    ok = (((editable != 0) && !((g_changeDNS.active != 0))) as i32);
                } else {
                    if ((i >= SVDEVICE) && (i <= SVCLEARPC)) {
                        ok = ((!((g_bookLocked != 0)) && !((g_changeDNS.active != 0))) as i32);
                    } else {
                        if ((i >= QUICK1) && (i <= QUICK4)) {
                            ok = (((can_change() != 0) && (((i - QUICK1) + g_quickOffset) != g_activeService)) as i32);
                        } else {
                            if (i == SVUSE) {
                                ok = ((((g_editing >= 0i32) && (g_editing != g_activeService)) && (can_change() != 0)) as i32);
                            } else {
                                if (i == SVDELETE) {
                                    ok = ((!((g_bookLocked != 0)) && (g_editing >= 0i32)) as i32);
                                } else {
                                    if (((i == SVSAVE) || (i == SVNEW)) || (i == SVNEXT)) {
                                        ok = (!((g_bookLocked != 0)) as i32);
                                    } else {
                                        if (i == CONNECT) {
                                            ok = (((!(!(g_diagThread).is_null()) && !(!(g_geoThread).is_null())) && (((g_state == IDLE) || (g_state == ONLINE)) || (can_resume() != 0))) as i32);
                                        } else {
                                            if ((i == GAME_PREP) || (i == GAME_IPV4)) {
                                                ok = (((((((((((i == GAME_PREP) || (game_filter(g_engine.plan.mode) != 0)) && !((g_leaving != 0))) && (g_state == ONLINE)) && !((g_localOnly != 0))) && !((is_paused() != 0))) && !(!(g_diagThread).is_null())) && !((g_changeDNS.active != 0))) && !(!(g_geoThread).is_null())) && !((g_pathRequired != 0))) as i32);
                                            } else {
                                                if (i == MARK_PAGE) {
                                                    ok = (((g_state == ONLINE) && !((g_changeDNS.active != 0))) as i32);
                                                } else {
                                                    if (((i == MODE) || (i == CACHEBTN)) || (i == IMPORTFILE)) {
                                                        ok = ((g_state == IDLE) as i32);
                                                    } else {
                                                        if (i == EDGE_DNS) {
                                                            ok = (((g_state == IDLE) && (g_options.mode != (GAME_PAIR as u32))) as i32);
                                                        } else {
                                                            if (i == DIAG) {
                                                                ok = (((((g_state == ONLINE) && (g_engine.plan.mode != 0)) && !(!(g_diagThread).is_null())) && !((g_retryingPath != 0))) as i32);
                                                            } else {
                                                                if ((i == GEO) || (i == EGRESS)) {
                                                                    ok = ((((g_options.mode < (VPN_FULL as u32)) && !((is_paused() != 0))) && ((g_state == IDLE) || (g_state == ONLINE))) as i32);
                                                                } else {
                                                                    if (i == EXPORTFILE) {
                                                                        ok = (((g_state == IDLE) || (g_state == ONLINE)) as i32);
                                                                    } else {
                                                                        if (((((i == STARTUP) || (i == FAST_LOGIN)) || (i == FIX_LOGIN)) || (i == TRY_LOGIN)) || (i == AUTO_OPEN)) {
                                                                            ok = (((((((((g_state == IDLE) || (g_state == ONLINE)) && !((g_loginPending != 0))) && !((g_loginLaunching != 0))) && !((g_loginBusy != 0))) && !(!(g_diagThread).is_null())) && !(!(g_geoThread).is_null())) && !((g_changeDNS.active != 0))) as i32);
                                                                            if (i == TRY_LOGIN) {
                                                                                ok = ((((((ok != 0) && (g_state == IDLE)) && (g_loginEnabled != 0)) && (g_last.valid != 0)) && (g_profileSaved != 0)) as i32);
                                                                            }
                                                                        } else {
                                                                            if (i == RECOVER) {
                                                                                ok = (((editable != 0) || (g_state == NEEDS_RESTORE)) as i32);
                                                                            } else {
                                                                                if (((((i == REFRESH) || (i == ADAPTER)) || (i == LAN)) || ((i >= PROFILE) && (i <= SAVERULES))) || (i == TYPE)) {
                                                                                    ok = editable;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if ((g_changeDNS.active != 0) && (((((((((i >= SAVEDLIST) && (i <= SVNEXT)) || (i == CONNECT)) || (i == DIAG)) || (i == GEO)) || (i == EGRESS)) || (i == STARTUP)) || (i == FAST_LOGIN)) || (i == EXPORTFILE))) {
                    ok = 0i32;
                }
                if ((((((((((g_loginPending != 0) && (i != THEME)) && (i != FULL)) && (i != CONNECT)) && (i != HOME)) && (i != LOG)) && (i != RANK)) && (i != SETTINGS)) && (i != ALERTS)) && (i != BACKGROUND)) {
                    ok = 0i32;
                }
                EnableWindow(g_ctrl[i as usize], ok);
                let mut visible: i32 = (((g_vis[i as usize] == g_page) || (g_vis[i as usize] == 8i32)) as i32);
                if (((i >= QUICK1) && (i <= QUICK4)) && (((i - QUICK1) + g_quickOffset) >= (g_book.count as i32))) {
                    visible = 0i32;
                }
                if ((i == FAST_LOGIN) && ((!((g_loginEnabled != 0)) || (g_fastLogin != 0)) || (g_loginMoved != 0))) {
                    visible = 0i32;
                }
                if (((i == FIX_LOGIN) && !((g_loginEnabled != 0))) && !((g_loginMoved != 0))) {
                    visible = 0i32;
                }
                if (((i == TRY_LOGIN) || (i == AUTO_OPEN)) && !((g_loginEnabled != 0))) {
                    visible = 0i32;
                }
                if ((i == MOREQUICK) && (g_book.count <= 4u32)) {
                    visible = 0i32;
                }
                if ((i == GAME_IPV4) && !((game_filter((g_options.mode as i32)) != 0))) {
                    visible = 0i32;
                }
                if ((i == LAN) && !((two_links((g_options.mode as i32)) != 0))) {
                    visible = 0i32;
                }
                if (((i >= DEVICE) && (i <= CLEARPC)) && !((address_mode(URL) != 0))) {
                    visible = 0i32;
                }
                if (((i >= SVDEVICE) && (i <= SVCLEARPC)) && !((address_mode(SVURL) != 0))) {
                    visible = 0i32;
                }
                ShowWindow(g_ctrl[i as usize], (if (visible != 0) { 5i32 } else { 0i32 }));
                if (((((((g_isCombo[i as usize] != 0) || (i <= RECOVER)) || (i == CONNECT)) || (i == RECORD)) || (i == RANK)) || (i == SETTINGS)) || (i >= SECURITY)) {
                    InvalidateRect(g_ctrl[i as usize], core::ptr::null_mut::<Rect>(), 1i32);
                }
            }
            i += 1;
        }
    }
    switch_labels();
    SetWindowTextW(g_ctrl[EDGE_DNS as usize], (if (g_options.mode == (GAME_PAIR as u32)) { w!("Edge livre") } else { (if !((g_edgeFound != 0)) { w!("Sem Edge") } else { (if (g_edgeEnabled != 0) { w!("Edge próprio") } else { w!("Edge restrito") }) }) }));
    SetWindowTextW(g_ctrl[THEME as usize], (if (g_options.dark != 0) { w!("Modo claro") } else { w!("Modo escuro") }));
    SetWindowTextW(g_ctrl[FULL as usize], (if (g_full != 0) { w!("Sair da tela cheia") } else { w!("Tela cheia   F11") }));
    SetWindowTextW(g_ctrl[CACHEBTN as usize], (if (g_options.cache != 0) { w!("Cache ligado") } else { w!("Cache desligado") }));
    SetWindowTextW(g_ctrl[GAME_IPV4 as usize], (if (game_ipv4() != 0) { w!("IPv4 ativo · Desligar") } else { w!("Preferir IPv4") }));
    SetWindowTextW(g_ctrl[DIAG as usize], (if !(g_diagThread).is_null() { w!("Verificando...") } else { (if (is_paused() != 0) { w!("Retestar rota") } else { w!("Verificar proteção") }) }));
    SetWindowTextW(g_ctrl[CONNECT as usize], (if (can_resume() != 0) { w!("Retomar") } else { (if ((g_loginPending != 0) && (g_state == IDLE)) { w!("Cancelar") } else { (if (g_state == ONLINE) { w!("Desconectar") } else { (if (g_state == IDLE) { w!("Conectar") } else { w!("Aguarde...") }) }) }) }));
    invalidate();
    tray_sync();
}

unsafe fn goto_page(mut p: i32) {
    g_page = p;
    update_controls();
}

unsafe fn prepare(mut p: *mut Plan, mut onlyRules: i32) -> i32 {
    if (!((getpref() != 0)) && !((onlyRules != 0))) {
        goto_page(1i32);
        device_error(URL);
        return 0i32;
    }
    if !((onlyRules != 0)) {
        if (((g_prefs.idx == 9u32) && !((g_loginPending != 0))) && (g_state == IDLE)) {
            if !((nextdns_url((&raw mut g_prefs.url as *mut u16)) != 0)) {
                goto_page(1i32);
                say(nextdns_help(), 1i32);
                SetFocus(g_ctrl[URL as usize]);
                return 0i32;
            }
            if !((g_prefs.ips[0usize] != 0)) {
                wide((&raw mut g_prefs.ips as *mut u16), 150i32, (&raw mut g_presets[9usize].ips as *mut i8));
            }
            fill_address(URL, (&raw mut g_prefs.url as *mut u16));
            SetWindowTextW(g_ctrl[IPS as usize], (&raw mut g_prefs.ips as *mut u16));
            sync_active();
        }
        let mut url: [i8; 770] = unsafe { core::mem::zeroed::<[i8; 770]>() };
        let mut ips: [i8; 150] = unsafe { core::mem::zeroed::<[i8; 150]>() };
        if (((!((to_ascii_text((&raw mut url as *mut i8), 770i32, (&raw mut g_prefs.url as *mut u16)) != 0)) || !((to_ascii_text((&raw mut ips as *mut i8), 150i32, (&raw mut g_prefs.ips as *mut u16)) != 0))) || !((endpoint((&raw mut (*p).primary), (&raw mut url as *mut i8), (&raw mut ips as *mut i8)) != 0))) || (((*p).primary.proto == PLAIN) && ((*p).primary.port == 5354i32))) {
            goto_page(1i32);
            say(w!("Revise o endereço, o ID e os IPs. Para udp:// use só o endereço e deixe os IPs vazios."), 1i32);
            return 0i32;
        }
        wide((&raw mut g_selectedHost as *mut u16), ((520u64 / 2u64) as i32), (&raw mut (*p).primary.host as *mut i8));
    }
    let mut text: [i8; 30001] = unsafe { core::mem::zeroed::<[i8; 30001]>() };
    if !((to_ascii_text((&raw mut text as *mut i8), 30001i32, (&raw mut g_prefs.rules as *mut u16)) != 0)) {
        goto_page(2i32);
        say(w!("Use texto ASCII nas regras. Para nomes com acentos, use Punycode."), 1i32);
        return 0i32;
    }
    let mut err: i32 = rules(p, (&raw mut text as *mut i8));
    if (err != 0) {
        let mut msg: [u16; 180] = unsafe { core::mem::zeroed::<[u16; 180]>() };
        wsprintfW((&raw mut msg as *mut u16), w!("Linha %d inválida ou limite de 1.024 regras excedido. Confira a ação e o domínio."), err);
        goto_page(2i32);
        say((&raw mut msg as *mut u16), 1i32);
        return 0i32;
    }
    return 1i32;
}

unsafe fn create_control(mut id: i32, mut p: i32, mut type_: *mut u16, mut text_arg: *mut u16, mut style: u32, mut x: i32, mut y: i32, mut w: i32, mut h: i32, mut f: i32) {
    g_vis[id as usize] = p;
    g_geometry[id as usize] = Rect { l: x, t: y, r: w, b: h };
    g_face[id as usize] = f;
    let mut c: *mut u8 = CreateWindowExW(0u32, type_, text_arg, (1073807360u32 | style), px(x), px(y), px(w), px(h), g_mainwin, ((id as u64) as usize as *mut u8), g_instance, core::ptr::null_mut::<u8>());
    if !(!(c).is_null()) {
        MessageBoxW(g_mainwin, w!("Não foi possível criar a interface."), w!("Brisa DNS"), 16u32);
        ExitProcess(1u32);
    }
    g_ctrl[id as usize] = c;
    SendMessageW(c, 48u32, (g_font[f as usize] as usize as u64), 1i64);
    g_isCombo[id as usize] = weq(type_, w!("COMBOBOX"));
    if ((g_isCombo[id as usize] != 0) || (weq(type_, w!("BUTTON")) != 0)) {
        SetWindowSubclass(c, (component as *const () as *mut u8), (id as u64), 0u64);
        if (g_isCombo[id as usize] != 0) {
            size_combo(id);
        }
    }
}

unsafe fn btn(mut id: i32, mut pageid: i32, mut s: *mut u16, mut x: i32, mut y: i32, mut w: i32, mut h: i32) {
    create_control(id, pageid, w!("BUTTON"), s, 11u32, x, y, w, h, 1i32);
}

unsafe fn edit(mut id: i32, mut p: i32, mut text_arg: *mut u16, mut x: i32, mut y: i32, mut w: i32, mut h: i32, mut limit: i32, mut multi: i32) {
    let mut style: u32 = ((if (multi != 0) { ((3145924i32 | 4096i32) | (if (id == HIST) { 2048i32 } else { 0i32 })) } else { 128i32 }) as u32);
    create_control(id, p, w!("EDIT"), text_arg, style, x, y, w, h, (if (multi != 0) { 6i32 } else { 2i32 }));
    SendMessageW(g_ctrl[id as usize], 197u32, (limit as u64), 0i64);
}

unsafe fn combo(mut id: i32, mut p: i32, mut x: i32, mut y: i32, mut w: i32) {
    create_control(id, p, w!("COMBOBOX"), w!(""), 2097411u32, x, y, w, 340i32, 7i32);
}

unsafe fn controls() {
    btn(HOME, 8i32, w!("Conexão"), 14i32, 110i32, 176i32, 43i32);
    btn(SERVERS, 8i32, w!("Servidores"), 14i32, 204i32, 176i32, 43i32);
    btn(RULES, 8i32, w!("Regras"), 14i32, 251i32, 176i32, 43i32);
    btn(LOG, 8i32, w!("Atividade"), 14i32, 338i32, 176i32, 43i32);
    btn(SECURITY, 8i32, w!("Proteção"), 14i32, 472i32, 176i32, 43i32);
    btn(RECOVER, 8i32, w!("Restaurar DNS"), 16i32, 604i32, 172i32, 42i32);
    btn(THEME, 8i32, w!("Modo escuro"), 844i32, 22i32, 151i32, 39i32);
    btn(FULL, 8i32, w!("Tela cheia   F11"), 1007i32, 22i32, 41i32, 39i32);
    btn(CONNECT, 0i32, w!("Conectar"), 266i32, 228i32, 160i32, 45i32);
    btn(CHOOSE, 0i32, w!("Configurar"), 438i32, 228i32, 128i32, 45i32);
    btn(BOOK_LINK, 0i32, w!("Meus DNS"), 932i32, 314i32, 116i32, 40i32);
    btn(MODE_LINK, 0i32, w!("Ver proteção"), 844i32, 485i32, 186i32, 40i32);
    combo(ADAPTER, 0i32, 256i32, 486i32, 514i32);
    combo(LAN, 0i32, 518i32, 486i32, 252i32);
    btn(REFRESH, 0i32, w!("Atualizar"), 778i32, 485i32, 40i32, 40i32);
    combo(PROFILE, 1i32, 262i32, 147i32, 482i32);
    {
        let mut k: i32 = 0i32;
        while (k < ((4256u64 / 304u64) as i32)) {
            {
                let mut s: [u16; 96] = unsafe { core::mem::zeroed::<[u16; 96]>() };
                wide((&raw mut s as *mut u16), 96i32, (&raw mut g_presets[k as usize].name as *mut i8));
                add(PROFILE, (&raw mut s as *mut u16));
            }
            k += 1;
        }
    }
    edit(URL, 1i32, w!(""), 274i32, 232i32, 736i32, 24i32, 769i32, 0i32);
    edit(IPS, 1i32, w!(""), 274i32, 310i32, 736i32, 24i32, 149i32, 0i32);
    edit(DEVICE, 1i32, w!(""), 274i32, 388i32, 407i32, 24i32, (512i32 - 1i32), 0i32);
    btn(PCNAME, 1i32, w!("Usar nome do PC"), 706i32, 380i32, 193i32, 39i32);
    btn(CLEARPC, 1i32, w!("Limpar"), 911i32, 380i32, 111i32, 39i32);
    edit(DOMAIN, 1i32, w!("example.com"), 274i32, 549i32, 383i32, 24i32, 253i32, 0i32);
    combo(TYPE, 1i32, 684i32, 542i32, 118i32);
    add(TYPE, w!("A"));
    add(TYPE, w!("AAAA"));
    sel(TYPE, 0i32);
    btn(TEST, 1i32, w!("Testar"), 816i32, 541i32, 206i32, 39i32);
    btn(SAVE, 1i32, w!("Salvar"), 688i32, 22i32, 130i32, 39i32);
    edit(EDITOR, 2i32, w!(""), 276i32, 253i32, 732i32, 293i32, 30000i32, 1i32);
    btn(CHECKRULES, 2i32, w!("Validar regras"), 262i32, 588i32, 170i32, 41i32);
    btn(SAVERULES, 2i32, w!("Salvar"), 688i32, 22i32, 130i32, 39i32);
    setup_panels();
    combo(MODE, 6i32, 262i32, 158i32, 462i32);
    add(MODE, w!("Compatibilidade   /   Permitir outros DNS"));
    add(MODE, w!("Exclusivo   /   DNS do Brisa"));
    add(MODE, w!("X-VPN   /   Túnel completo"));
    add(MODE, w!("Jogos   /   X-VPN com túnel dividido"));
    add(MODE, w!("Jogos   /   Compatibilidade"));
    add(MODE, w!("Jogos   /   X-VPN sem placa virtual"));
    sel(MODE, (g_options.mode as i32));
    btn(EDGE_DNS, 6i32, w!("DNS do Edge"), 833i32, 280i32, 189i32, 40i32);
    btn(GAME_IPV4, 6i32, w!("Preferir IPv4"), 618i32, 22i32, 214i32, 39i32);
    btn(GAMECHECK, 6i32, w!("Diagnóstico de jogos"), 590i32, 386i32, 224i32, 41i32);
    btn(DIAG, 6i32, w!("Verificar proteção"), 741i32, 157i32, 281i32, 40i32);
    btn(CACHEBTN, 6i32, w!("Cache"), 590i32, 489i32, 224i32, 41i32);
    btn(EMPTYCACHE, 6i32, w!("Limpar cache"), 827i32, 489i32, 195i32, 41i32);
    btn(GAME_PREP, 6i32, w!("Preparar jogo"), 827i32, 386i32, 195i32, 41i32);
    btn(IMPORTFILE, 6i32, w!("Importar"), 663i32, 589i32, 171i32, 41i32);
    btn(EXPORTFILE, 6i32, w!("Exportar"), 847i32, 589i32, 175i32, 41i32);
    let mut hasPrefs: i32 = loadpref();
    if (hasPrefs != 0) {
        sel(PROFILE, (g_prefs.idx as i32));
        fill_address(URL, (&raw mut g_prefs.url as *mut u16));
        SetWindowTextW(g_ctrl[IPS as usize], (&raw mut g_prefs.ips as *mut u16));
        SetWindowTextW(g_ctrl[EDITOR as usize], (&raw mut g_prefs.rules as *mut u16));
    } else {
        sel(PROFILE, 0i32);
        setpreset();
    }
    setup_services(hasPrefs);
    refresh();
    say((if (g_options.mode == (GAME_SINGLE as u32)) { w!("Confira o Wi-Fi ou Ethernet em uso e mantenha o Brisa dentro da X-VPN.") } else { (if (two_links((g_options.mode as i32)) != 0) { w!("Confira o adaptador da X-VPN e a rede direta usada pelo jogo.") } else { (if (g_options.mode == (VPN_FULL as u32)) { w!("Conecte a X-VPN e confirme o adaptador virtual.") } else { w!("Escolha o serviço e o adaptador de rede para conectar.") }) }) }), 0i32);
    if (g_bookLocked != 0) {
        say(w!("Lista salva inacessível. Os atalhos padrão estão disponíveis em modo leitura."), 1i32);
    }
    let mut b: Backup = unsafe { core::mem::zeroed::<Backup>() };
    if (original((&raw mut b)) != 0i32) {
        g_state = NEEDS_RESTORE;
        say(w!("Há uma restauração pendente. Use Restaurar DNS antes de conectar."), 1i32);
    }
    update_controls();
}

unsafe fn redraw(mut w: *mut u8) {
    let mut ps: Paint = unsafe { core::mem::zeroed::<Paint>() };
    let mut real: *mut u8 = BeginPaint(w, (&raw mut ps));
    let mut r: Rect = ps.area;
    let mut bounds: Rect = rect(236i32, 562i32, 812i32, 94i32);
    let mut width: i32 = (r.r - r.l);
    let mut height: i32 = (r.b - r.t);
    if ((width <= 0i32) || (height <= 0i32)) {
        EndPaint(w, (&raw mut ps));
        return ;
    }
    let mut metrics: i32 = ((((((g_page == 0i32) && (r.l >= bounds.l)) && (r.r <= bounds.r)) && (r.t >= bounds.t)) && (r.b <= bounds.b)) as i32);
    let mut dc: *mut u8 = CreateCompatibleDC(real);
    let mut b: *mut u8 = CreateCompatibleBitmap(real, width, height);
    if (!(!(dc).is_null()) || !(!(b).is_null())) {
        if !(b).is_null() {
            DeleteObject(b);
        }
        if !(dc).is_null() {
            DeleteDC(dc);
        }
        paint_body(real);
        EndPaint(w, (&raw mut ps));
        return ;
    }
    let mut old: *mut u8 = SelectObject(dc, b);
    SetViewportOrgEx(dc, (-r.l), (-r.t), core::ptr::null_mut::<Point>());
    if (metrics != 0) {
        fillbox(dc, r, ((if (g_options.dark != 0) { ((((857886i32 & 255i32) << 16i32) | (857886i32 & 65280i32)) | ((857886i32 >> 16i32) & 255i32)) } else { ((((16054264i32 & 255i32) << 16i32) | (16054264i32 & 65280i32)) | ((16054264i32 >> 16i32) & 255i32)) }) as u32));
        panel_metrics(dc);
    } else {
        paint_body(dc);
    }
    BitBlt(real, r.l, r.t, width, height, dc, r.l, r.t, 13369376u32);
    SelectObject(dc, old);
    DeleteObject(b);
    DeleteDC(dc);
    EndPaint(w, (&raw mut ps));
}
