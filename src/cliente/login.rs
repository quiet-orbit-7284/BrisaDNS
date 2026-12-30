#[repr(C)]
#[derive(Copy, Clone)]
struct Last {
    data: Pref,
    valid: u32,
    local: u32,
    guid: [u16; 40],
    adapter: [u16; 130],
    lanGuid: [u16; 40],
}
const _: () = assert!(core::mem::size_of::<Last>() == 62280);
const _: () = assert!(core::mem::offset_of!(Last, data) == 0);
const _: () = assert!(core::mem::offset_of!(Last, valid) == 61852);
const _: () = assert!(core::mem::offset_of!(Last, local) == 61856);
const _: () = assert!(core::mem::offset_of!(Last, guid) == 61860);
const _: () = assert!(core::mem::offset_of!(Last, adapter) == 61940);
const _: () = assert!(core::mem::offset_of!(Last, lanGuid) == 62200);

static mut g_last: Last = unsafe { core::mem::zeroed::<Last>() };

static mut g_attempt: Last = unsafe { core::mem::zeroed::<Last>() };

static mut g_loginEnabled: i32 = 0;

static mut g_loginPending: i32 = 0;

static mut g_loginLaunching: i32 = 0;

static mut g_loginArgument: i32 = 0;

static mut g_retryAt: u64 = 0;

static mut g_retryEnd: u64 = 0;

static mut g_fastTimerEnd: u64 = 0;

static mut g_loginAttempts: i32 = 0;

static mut g_fastLogin: i32 = 0;

static mut g_loginHealth: i32 = 0;

static mut g_loginMoved: i32 = 0;

static mut g_profileSaved: i32 = 0;

static mut g_profileLocked: i32 = 0;

static mut g_loginTried: i32 = 0;

static mut g_loginBusy: i32 = 0;

static mut g_reconnectOpen: u32 = 1u32;

unsafe fn read_open_pref() {
    let mut v: u32 = 0u32;
    let mut n: u32 = 4u32;
    let mut rc: i32 = RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("ReconectarAoAbrir1"), 8u32, core::ptr::null_mut::<u32>(), ((&raw mut v) as *mut u8), (&raw mut n));
    g_reconnectOpen = (((((rc == 2i32) || (rc == 3i32)) || ((!((rc != 0)) && ((n as u64) == 4u64)) && (v == 1u32))) as i32) as u32);
}

unsafe fn toggle_open_pref() {
    let mut v: u32 = ((!((g_reconnectOpen != 0)) as i32) as u32);
    if !((putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("ReconectarAoAbrir1"), ((&raw mut v) as *mut u8), 4u32, 0i32) != 0)) {
        say(w!("Não foi possível salvar a preferência de reconexão."), 1i32);
        return ;
    }
    g_reconnectOpen = v;
    say((if (v != 0) { w!("Também reconectar ao abrir o Brisa pelo atalho. Use Cancelar para interromper.") } else { w!("Abertura comum sem conexão. A tarefa de login continua ativa.") }), 0i32);
}

static mut g_pathRetryAt: u64 = 0;

static mut g_pathRetryUntil: u64 = 0;

static mut g_retryingPath: i32 = 0;

unsafe fn login_backoff() -> u32 {
    if (g_loginAttempts >= 25i32) {
        return 10000u32;
    }
    return (if (g_loginAttempts >= 5i32) { 4000u32 } else { (400u32 << (if (g_loginAttempts != 0) { (g_loginAttempts - 1i32) } else { 0i32 })) });
}

unsafe fn start_command(mut out: [u16; 300]) -> i32 {
    let mut path: [u16; 256] = unsafe { core::mem::zeroed::<[u16; 256]>() };
    let mut n: u32 = GetModuleFileNameW(core::ptr::null_mut::<u8>(), (&raw mut path as *mut u16), (((512u64 / 2u64) as i32) as u32));
    if ((!((n != 0)) || (n >= (((512u64 / 2u64) as i32) as u32))) || ((n + 10u32) >= 260u32)) {
        return 0i32;
    }
    return ((wsprintfW(out, w!("\"%s\" --login"), (&raw mut path as *mut u16)) > 0i32) as i32);
}

unsafe fn login_record(mut task: i32) -> i32 {
    let mut val: [u16; 300] = unsafe { core::mem::zeroed::<[u16; 300]>() };
    let mut expected: [u16; 300] = unsafe { core::mem::zeroed::<[u16; 300]>() };
    let mut cb: u32 = 600u32;
    if (RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), (if (task != 0) { w!("Software\\BrisaDNS") } else { w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run") }), (if (task != 0) { w!("TarefaLogin1") } else { w!("Brisa DNS") }), 2u32, core::ptr::null_mut::<u32>(), ((&raw mut val as *mut u16) as *mut u8), (&raw mut cb)) != 0) {
        return 0i32;
    }
    val[299usize] = 0u16;
    if !((start_command((&raw mut expected as *mut u16)) != 0)) {
        return (-1i32);
    }
    if (same_path((&raw mut val as *mut u16), (&raw mut expected as *mut u16)) != 0) {
        return 1i32;
    }
    if !((task != 0)) {
        let mut exe: [u16; 256] = unsafe { core::mem::zeroed::<[u16; 256]>() };
        let mut k: u32 = GetModuleFileNameW(core::ptr::null_mut::<u8>(), (&raw mut exe as *mut u16), (((512u64 / 2u64) as i32) as u32));
        if ((k != 0) && (k < (((512u64 / 2u64) as i32) as u32))) {
            expected[(k + 2u32) as usize] = 0u16;
            if ((same_path((&raw mut val as *mut u16), (&raw mut expected as *mut u16)) != 0) || (same_path((&raw mut val as *mut u16), (&raw mut exe as *mut u16)) != 0)) {
                return 1i32;
            }
        }
    }
    return (-1i32);
}

unsafe fn registration() -> i32 {
    let mut task: i32 = login_record(1i32);
    let mut run: i32 = login_record(0i32);
    g_fastLogin = ((task == 1i32) as i32);
    g_loginMoved = (((task < 0i32) || (run < 0i32)) as i32);
    return (if ((g_fastLogin != 0) || (run == 1i32)) { 1i32 } else { (if (g_loginMoved != 0) { (-1i32) } else { 0i32 }) });
}

unsafe fn write_login(mut task: i32, mut enable: i32) -> i32 {
    let mut key: *mut u8 = core::ptr::null_mut::<u8>();
    let mut cmd: [u16; 300] = unsafe { core::mem::zeroed::<[u16; 300]>() };
    let mut value: *mut u16 = (if (task != 0) { w!("TarefaLogin1") } else { w!("Brisa DNS") });
    if ((enable != 0) && !((start_command((&raw mut cmd as *mut u16)) != 0))) {
        return 0i32;
    }
    if (RegCreateKeyExW((((2147483649u32 as i32) as i64) as usize as *mut u8), (if (task != 0) { w!("Software\\BrisaDNS") } else { w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run") }), 0u32, core::ptr::null_mut::<u16>(), 0u32, 2u32, core::ptr::null_mut::<u8>(), (&raw mut key), core::ptr::null_mut::<u32>()) != 0) {
        return 0i32;
    }
    let mut rc: i32 = 0;
    if (enable != 0) {
        let mut chars: u32 = 0u32;
        while (cmd[chars as usize] != 0) {
            chars += 1;
        }
        rc = RegSetValueExW(key, value, 0u32, 1u32, ((&raw mut cmd as *mut u16) as *mut u8), ((chars + 1u32) * 2u32));
    } else {
        rc = RegDeleteValueW(key, value);
    }
    RegCloseKey(key);
    return (((!((rc != 0)) || (!((enable != 0)) && (rc == 2i32))) && (login_record(task) == enable)) as i32);
}

unsafe fn prioritize_login() -> i32 {
    if (((login_record(0i32) != 1i32) || (login_record(1i32) != 0)) || !((schedule_login(TASK_ADD) != 0))) {
        return 0i32;
    }
    g_loginHealth = schedule_login(TASK_CHECK);
    if (((g_loginHealth == TASK_VALID) && (write_login(1i32, 1i32) != 0)) && (write_login(0i32, 0i32) != 0)) {
        g_fastLogin = 1i32;
        return 1i32;
    }
    if (schedule_login(TASK_REMOVE) != 0) {
        write_login(1i32, 0i32);
    } else {
        write_login(1i32, 1i32);
    }
    if !((login_record(0i32) != 0)) {
        write_login(0i32, 1i32);
    }
    registration();
    return 0i32;
}

unsafe fn change_registration(mut enable: i32) -> i32 {
    if (enable != 0) {
        if !((write_login(0i32, 1i32) != 0)) {
            return 0i32;
        }
        prioritize_login();
    } else {
        if ((login_record(1i32) != 0) && (!((schedule_login(TASK_REMOVE) != 0)) || !((write_login(1i32, 0i32) != 0)))) {
            return 0i32;
        }
        if ((login_record(0i32) != 0) && !((write_login(0i32, 0i32) != 0))) {
            return 0i32;
        }
    }
    return ((registration() == enable) as i32);
}

unsafe fn check_registration() {
    let mut registered: i32 = registration();
    g_loginEnabled = ((registered == 1i32) as i32);
    g_loginHealth = (if (g_fastLogin != 0) { schedule_login(TASK_CHECK) } else { TASK_UNKNOWN });
}

unsafe fn repair_registration() -> i32 {
    if !((write_login(0i32, 1i32) != 0)) {
        return 0i32;
    }
    if (login_record(1i32) != 0) {
        if (!((schedule_login(TASK_REMOVE) != 0)) || !((write_login(1i32, 0i32) != 0))) {
            if ((login_record(1i32) == 1i32) && (schedule_login(TASK_CHECK) == TASK_VALID)) {
                write_login(0i32, 0i32);
            }
            check_registration();
            return 0i32;
        }
    }
    prioritize_login();
    check_registration();
    return (((g_loginEnabled != 0) && (!((g_fastLogin != 0)) || (g_loginHealth == TASK_VALID))) as i32);
}

unsafe fn store_last() -> i32 {
    if !((g_last.valid != 0)) {
        return 0i32;
    }
    g_profileSaved = 0i32;
    let mut plain: Blob = Blob { n: ((if (g_last.data.version >= 5u32) { 62280u64 } else { 62200u64 }) as u32), ptr: ((&raw mut g_last) as *mut u8) };
    let mut cipher: Blob = unsafe { core::mem::zeroed::<Blob>() };
    if !((CryptProtectData((&raw mut plain), w!("Brisa DNS"), core::ptr::null_mut::<Blob>(), core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), 1u32, (&raw mut cipher)) != 0)) {
        return 0i32;
    }
    let mut ok: i32 = putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("UltimaConexao2"), cipher.ptr, cipher.n, 0i32);
    LocalFree(cipher.ptr);
    g_profileSaved = ok;
    if (ok != 0) {
        g_profileLocked = 0i32;
    }
    return ok;
}

unsafe fn load_last() -> i32 {
    let mut temp: [u8; 100000] = unsafe { core::mem::zeroed::<[u8; 100000]>() };
    let mut size: u32 = 100000u32;
    ({ let __slot = &raw mut g_profileLocked; *__slot = ({ let __slot = &raw mut g_profileSaved; *__slot = 0i32; *__slot }); *__slot });
    let mut rc: i32 = RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("UltimaConexao2"), 8u32, core::ptr::null_mut::<u32>(), (&raw mut temp as *mut u8), (&raw mut size));
    if (rc != 0) {
        g_profileLocked = ((((rc != 2i32) && (rc != 3i32)) && (rc != 234i32)) as i32);
        return 0i32;
    }
    let mut enc: Blob = Blob { n: size, ptr: (&raw mut temp as *mut u8) };
    let mut plain: Blob = unsafe { core::mem::zeroed::<Blob>() };
    if !((CryptUnprotectData((&raw mut enc), core::ptr::null_mut::<*mut u16>(), core::ptr::null_mut::<Blob>(), core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), 1u32, (&raw mut plain)) != 0)) {
        g_profileLocked = 1i32;
        return 0i32;
    }
    let mut ok: i32 = ((((plain.n as u64) == 62280u64) || ((plain.n as u64) == 62200u64)) as i32);
    zero(((&raw mut g_last) as *mut u8), 62280i32);
    if (ok != 0) {
        bytes(((&raw mut g_last) as *mut u8), plain.ptr, (plain.n as i32));
    }
    LocalFree(plain.ptr);
    if (((((((((((!((ok != 0)) || (g_last.valid != 1u32)) || ((g_last.data.version < 1u32) || (g_last.data.version > ((GAME_SINGLE + 2i32) as u32)))) || (g_last.data.idx >= (((4256u64 / 304u64) as i32) as u32))) || ((g_last.data.version == ((GAME_SINGLE + 2i32) as u32)) && ((((plain.n as u64) != 62280u64) || (g_last.local != 0)) || (((*(&raw mut g_last.lanGuid as *mut u16)) as i32) != 0)))) || (((g_last.data.version >= 5u32) && (g_last.data.version <= 6u32)) && ((((((plain.n as u64) != 62280u64) || (g_last.local != 0)) || !(((*(&raw mut g_last.lanGuid as *mut u16)) != 0))) || ((g_last.lanGuid[38usize] as i32) != 0)) || (same_path((&raw mut g_last.lanGuid as *mut u16), (&raw mut g_last.guid as *mut u16)) != 0)))) || (g_last.local > 1u32)) || (!((g_last.local != 0)) && (!(((*(&raw mut g_last.guid as *mut u16)) != 0)) || ((g_last.guid[38usize] as i32) != 0)))) || ((g_last.adapter[129usize] as i32) != 0)) || ((g_last.data.url[769usize] as i32) != 0)) || ((g_last.data.ips[149usize] as i32) != 0)) || ((g_last.data.rules[30000usize] as i32) != 0)) {
        zero(((&raw mut g_last) as *mut u8), 62280i32);
        return 0i32;
    }
    g_profileSaved = 1i32;
    return 1i32;
}

unsafe fn remember_attempt() {
    zero(((&raw mut g_attempt) as *mut u8), 62280i32);
    g_attempt.data = g_prefs;
    g_attempt.valid = 1u32;
    g_attempt.local = (g_localOnly as u32);
    if !((g_localOnly != 0)) {
        g_attempt.data.version = (2u32 + g_options.mode);
        if (two_links((g_options.mode as i32)) != 0) {
            wcopy((&raw mut g_attempt.lanGuid as *mut u16), 40i32, (&raw mut g_cards[g_lanChosen as usize].guid as *mut u16));
        }
        wcopy((&raw mut g_attempt.guid as *mut u16), 40i32, (&raw mut g_cards[g_chosen as usize].guid as *mut u16));
        wcopy((&raw mut g_attempt.adapter as *mut u16), 130i32, (&raw mut g_cards[g_chosen as usize].label as *mut u16));
    } else {
        wcopy((&raw mut g_attempt.adapter as *mut u16), 130i32, w!("Somente proxy local"));
    }
}

unsafe fn match_card(mut saved: *mut Last, mut list: *mut Card, mut count_arg: i32) -> i32 {
    if !(((*saved).valid != 0)) {
        return (-1i32);
    }
    if ((*saved).local != 0) {
        return count_arg;
    }
    {
        let mut i: i32 = 0i32;
        while (i < count_arg) {
            if (same_path((&raw mut (*saved).guid as *mut u16), (&raw mut (*(list).wrapping_offset(i as isize)).guid as *mut u16)) != 0) {
                return i;
            }
            i += 1;
        }
    }
    if ((((*saved).data.version < 4u32) || ((*saved).data.version > 6u32)) || (!((contains_ci((&raw mut (*saved).adapter as *mut u16), cstr!("x-vpn")) != 0)) && !((contains_ci((&raw mut (*saved).adapter as *mut u16), cstr!("xvpn")) != 0)))) {
        return (-1i32);
    }
    let mut found: i32 = (-1i32);
    {
        let mut i: i32 = 0i32;
        while (i < count_arg) {
            {
                let mut c: *mut Card = (list).wrapping_offset((i as isize));
                if !((same_path((&raw mut (*c).label as *mut u16), (&raw mut (*saved).adapter as *mut u16)) != 0)) {
                    i += 1;
                    continue;
                }
                if ((((((((found >= 0i32) || !(((*c).tunnel != 0))) || ((*c).lan != 0)) || !(((*c).idx != 0))) || !(((*c).luid != 0))) || !((((*c).mask & 1u32) != 0))) || !(((*(&raw mut (*c).guid as *mut u16)) != 0))) || (same_path((&raw mut (*c).guid as *mut u16), (&raw mut (*saved).lanGuid as *mut u16)) != 0)) {
                    return (-1i32);
                }
                found = i;
            }
            i += 1;
        }
    }
    return found;
}

unsafe fn connected() {
    session_reset();
    let mut sameSaved: i32 = ((((((((((((g_profileSaved != 0) && (g_last.valid != 0)) && (g_last.data.version == g_attempt.data.version)) && (g_last.data.idx == g_attempt.data.idx)) && (g_last.local == g_attempt.local)) && (same_path((&raw mut g_last.guid as *mut u16), (&raw mut g_attempt.guid as *mut u16)) != 0)) && (same_path((&raw mut g_last.lanGuid as *mut u16), (&raw mut g_attempt.lanGuid as *mut u16)) != 0)) && (weq((&raw mut g_last.adapter as *mut u16), (&raw mut g_attempt.adapter as *mut u16)) != 0)) && (weq((&raw mut g_last.data.url as *mut u16), (&raw mut g_attempt.data.url as *mut u16)) != 0)) && (weq((&raw mut g_last.data.ips as *mut u16), (&raw mut g_attempt.data.ips as *mut u16)) != 0)) && (weq((&raw mut g_last.data.rules as *mut u16), (&raw mut g_attempt.data.rules as *mut u16)) != 0)) as i32);
    g_last = g_attempt;
    if (((g_loginEnabled != 0) && !((sameSaved != 0))) && !((store_last() != 0))) {
        if !((putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("UltimaConexao2"), core::ptr::null_mut::<u8>(), 0u32, 0i32) != 0)) {
            change_registration(0i32);
            g_loginEnabled = 0i32;
        }
        say(w!("Conectado. Perfil não salvo. Confira Opções e repare o início antes de sair."), 1i32);
        g_loginLaunching = 0i32;
    }
    ({ let __slot = &raw mut g_loginLaunching; *__slot = ({ let __slot = &raw mut g_loginPending; *__slot = 0i32; *__slot }); *__slot });
}

unsafe fn change_login() {
    if ((g_loginEnabled != 0) || (registration() != 0i32)) {
        if !((change_registration(0i32) != 0)) {
            say(w!("O Windows não permitiu remover a inicialização."), 1i32);
            return ;
        }
        g_loginEnabled = 0i32;
        ({ let __slot = &raw mut g_loginPending; *__slot = ({ let __slot = &raw mut g_profileSaved; *__slot = ({ let __slot = &raw mut g_profileLocked; *__slot = 0i32; *__slot }); *__slot }); *__slot });
        putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("UltimaConexao2"), core::ptr::null_mut::<u8>(), 0u32, 0i32);
        say(w!("Inicialização automática desativada. A conexão atual foi mantida."), 0i32);
    } else {
        if (MessageBoxW(g_mainwin, w!("Iniciar o Brisa ao entrar no Windows e reconectar o último DNS e adaptador usados com sucesso?\n\nO Brisa tentará criar uma tarefa de login sem atraso para esta conta. Se o Agendador recusar, será usada a inicialização padrão. A prioridade alta dura só durante a abertura.\n\nO perfil será salvo com proteção do Windows. A opção Ao abrir também reconecta pelo atalho comum. O mesmo modo de proteção e seus filtros serão reaplicados após o login. Para alterar o adaptador, o Windows pode pedir permissão no login. Não mova esta pasta depois de ativar."), w!("Brisa DNS"), 292u32) != 6i32) {
            return ;
        }
        if ((g_last.valid != 0) && !((store_last() != 0))) {
            say(w!("Falha ao guardar o perfil. Inicialização não ativada."), 1i32);
            return ;
        }
        if !((g_last.valid != 0)) {
            putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("UltimaConexao2"), core::ptr::null_mut::<u8>(), 0u32, 0i32);
        }
        if !((change_registration(1i32) != 0)) {
            putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("UltimaConexao2"), core::ptr::null_mut::<u8>(), 0u32, 0i32);
            say(w!("Não foi possível iniciar com o Windows. Confira permissões e o tamanho do caminho."), 1i32);
            return ;
        }
        g_loginEnabled = 1i32;
        say((if !((g_last.valid != 0)) { w!("Ativado. Conecte uma vez para salvar o DNS e a placa usados na entrada.") } else { (if !((g_fastLogin != 0)) { w!("Agendamento indisponível. Início padrão ativado com prioridade alta durante a abertura.") } else { w!("Início prioritário ativo. A reconexão começará no login.") }) }), 0i32);
    }
}
