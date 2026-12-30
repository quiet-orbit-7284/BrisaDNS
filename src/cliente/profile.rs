#[repr(C)]
#[derive(Copy, Clone)]
struct FileDialog {
    size: u32,
    owner: *mut u8,
    inst: *mut u8,
    filter: *mut u16,
    custom: *mut u16,
    maxCustom: u32,
    index: u32,
    file: *mut u16,
    max: u32,
    name: *mut u16,
    nameMax: u32,
    dir: *mut u16,
    title: *mut u16,
    flags: u32,
    offset: u16,
    ext: u16,
    suffix: *mut u16,
    data: i64,
    hook: *mut u8,
    tpl: *mut u16,
    reserved: *mut u8,
    dw: u32,
    flagsEx: u32,
}
const _: () = assert!(core::mem::size_of::<FileDialog>() == 152);

#[repr(C)]
#[derive(Copy, Clone)]
struct Transfer {
    head: [i8; 12],
    url: [i8; 770],
    ips: [i8; 150],
    text: [i8; 30001],
}
const _: () = assert!(core::mem::size_of::<Transfer>() == 30933);

unsafe fn encode_profile(mut out: *mut i8, mut mode_arg: i32, mut cache: i32, mut dark: i32, mut cap: i32, mut url: *mut u16, mut ips: *mut u16, mut editor: *mut u16) -> i32 {
    let mut h: [i8; 13] = utf8::<13>("BRISA1 0000\n");
    h[7usize] += (mode_arg as i8);
    h[8usize] += (cache as i8);
    h[9usize] += (dark as i8);
    h[10usize] += (cap as i8);
    let mut at: i32 = ((13u64 - 1u64) as i32);
    bytes((out as *mut u8), ((&raw mut h as *mut i8) as *mut u8), at);
    if !((to_ascii_text((out).wrapping_offset((at as isize)), 770i32, url) != 0)) {
        return 0i32;
    }
    at += len((out).wrapping_offset((at as isize)));
    (*(out).wrapping_offset(({ let __at = &raw mut at; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = 10i8;
    if !((to_ascii_text((out).wrapping_offset((at as isize)), 150i32, ips) != 0)) {
        return 0i32;
    }
    at += len((out).wrapping_offset((at as isize)));
    (*(out).wrapping_offset(({ let __at = &raw mut at; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = 10i8;
    if !((to_ascii_text((out).wrapping_offset((at as isize)), (30000i32 + 1i32), editor) != 0)) {
        return 0i32;
    }
    return (at + len((out).wrapping_offset((at as isize))));
}

unsafe fn decode_profile(mut data: *mut i8, mut n: i32, mut t: *mut Transfer, mut p: *mut Plan) -> i32 {
    if ((n < 15i32) || (n >= (30000i32 + 1200i32))) {
        return 0i32;
    }
    {
        let mut i: i32 = 0i32;
        while (i < n) {
            if (((((((*(data).wrapping_offset(i as isize)) as i32) < 32i32) && (((*(data).wrapping_offset(i as isize)) as i32) != 10i32)) && (((*(data).wrapping_offset(i as isize)) as i32) != 13i32)) && (((*(data).wrapping_offset(i as isize)) as i32) != 9i32)) || ((((*(data).wrapping_offset(i as isize)) as u8) as i32) > 126i32)) {
                return 0i32;
            }
            i += 1;
        }
    }
    (*(data).wrapping_offset(n as isize)) = 0i8;
    let mut parts: [*mut i8; 3] = [(&raw mut (*t).head as *mut i8), (&raw mut (*t).url as *mut i8), (&raw mut (*t).ips as *mut i8)];
    let mut limits: [i32; 3] = [12i32, 770i32, 150i32];
    let mut at: i32 = 0i32;
    {
        let mut i: i32 = 0i32;
        while (i < 3i32) {
            {
                let mut from: i32 = at;
                while (((at < n) && (((*(data).wrapping_offset(at as isize)) as i32) != 10i32)) && (((*(data).wrapping_offset(at as isize)) as i32) != 13i32)) {
                    at += 1;
                }
                if !((slice(parts[i as usize], limits[i as usize], (data).wrapping_offset((from as isize)), (at - from)) != 0)) {
                    return 0i32;
                }
                if (((*(data).wrapping_offset(at as isize)) as i32) == 13i32) {
                    at += 1;
                }
                if ((at >= n) || (((*(data).wrapping_offset(({ let __at = &raw mut at; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) as i32) != 10i32)) {
                    return 0i32;
                }
            }
            i += 1;
        }
    }
    if (((len((&raw mut (*t).head as *mut i8)) != 11i32) || !((begins((&raw mut (*t).head as *mut i8), cstr!("BRISA1 ")) != 0))) || !((slice((&raw mut (*t).text as *mut i8), ((30001u64 / 1u64) as i32), (data).wrapping_offset((at as isize)), len((data).wrapping_offset((at as isize)))) != 0))) {
        return 0i32;
    }
    let mut max: [i32; 4] = [GAME_SINGLE, 1i32, 1i32, (((20u64 / 4u64) as i32) - 1i32)];
    {
        let mut j: i32 = 0i32;
        while (j < 4i32) {
            if ((((*t).head[(7i32 + j) as usize] as i32) < 48i32) || (((*t).head[(7i32 + j) as usize] as i32) > (48i32 + max[j as usize]))) {
                return 0i32;
            }
            j += 1;
        }
    }
    if (!((endpoint((&raw mut (*p).primary), (&raw mut (*t).url as *mut i8), (&raw mut (*t).ips as *mut i8)) != 0)) || (((*p).primary.proto == PLAIN) && (((*p).primary.port == 5354i32) || (((*t).head[7usize] as i32) != 48i32)))) {
        return 0i32;
    }
    return (!((rules(p, (&raw mut (*t).text as *mut i8)) != 0)) as i32);
}

unsafe fn choose_path(mut path: *mut u16, mut importing: i32) -> i32 {
    let mut d: FileDialog = FileDialog { size: 152u32, owner: g_mainwin, filter: w!("Perfil do Brisa DNS (*.brisa)\0*.brisa\0"), index: 1u32, file: path, max: 1024u32, title: (if (importing != 0) { w!("Importar perfil") } else { w!("Exportar perfil") }), flags: (((((524288i32 | 2048i32) | 8i32) | 4i32) | (if (importing != 0) { 4096i32 } else { 2i32 })) as u32), suffix: w!("brisa"), ..unsafe { core::mem::zeroed::<FileDialog>() } };
    return (if (importing != 0) { GetOpenFileNameW(((&raw mut d) as *mut u8)) } else { GetSaveFileNameW(((&raw mut d) as *mut u8)) });
}

unsafe fn transfer_profile(mut importing: i32) {
    if ((g_loginPending != 0) || ((g_state != IDLE) && ((importing != 0) || (g_state != ONLINE)))) {
        return ;
    }
    let mut path: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
    let mut data: [i8; 31200] = unsafe { core::mem::zeroed::<[i8; 31200]>() };
    let mut t: Transfer = unsafe { core::mem::zeroed::<Transfer>() };
    static mut s_check: Plan = unsafe { core::mem::zeroed::<Plan>() };
    let mut size: i32 = 0i32;
    if !((importing != 0)) {
        if !((prepare((&raw mut s_check), 0i32) != 0)) {
            return ;
        }
        if ((g_options.mode != 0) && (s_check.primary.proto == PLAIN)) {
            say(w!("Escolha um DNS criptografado ou o modo Compatibilidade."), 1i32);
            return ;
        }
        size = encode_profile((&raw mut data as *mut i8), (g_options.mode as i32), (g_options.cache as i32), (g_options.dark as i32), (g_choices.index as i32), (&raw mut g_prefs.url as *mut u16), (&raw mut g_prefs.ips as *mut u16), (&raw mut g_prefs.rules as *mut u16));
        if !((size != 0)) {
            say(w!("Perfil inválido."), 1i32);
            return ;
        }
        if (MessageBoxW(g_mainwin, w!("O arquivo contém servidor, IPs, regras, modo de proteção, cache, tema e limite. O ID do DNS e o nome do dispositivo podem aparecer em texto simples. Guarde em local privado. Continuar?"), w!("Brisa DNS"), 292u32) != 6i32) {
            return ;
        }
        wcopy((&raw mut path as *mut u16), 1024i32, w!("Meu-DNS.brisa"));
    }
    if !((choose_path((&raw mut path as *mut u16), importing) != 0)) {
        return ;
    }
    let mut z: i32 = 0i32;
    while (path[z as usize] != 0) {
        z += 1;
    }
    if ((z < 7i32) || !((weq((((&raw mut path as *mut u16)).wrapping_offset((z as isize))).wrapping_offset(-(6isize)), w!(".brisa")) != 0))) {
        say(w!("Use a extensão .brisa em letras minúsculas."), 1i32);
        return ;
    }
    let mut file: *mut u8 = CreateFileW((&raw mut path as *mut u16), (if (importing != 0) { 2147483648u32 } else { 1073741824u32 }), 0u32, core::ptr::null_mut::<u8>(), ((if (importing != 0) { 3i32 } else { 2i32 }) as u32), 128u32, core::ptr::null_mut::<u8>());
    if (file == ((-1i32) as usize as *mut u8)) {
        say(w!("Não foi possível abrir o arquivo."), 1i32);
        return ;
    }
    let mut done: u32 = 0u32;
    if !((importing != 0)) {
        let mut ok: i32 = ((((WriteFile(file, ((&raw mut data as *mut i8) as *mut u8), (size as u32), (&raw mut done), core::ptr::null_mut::<u8>()) != 0) && (done == (size as u32))) && (FlushFileBuffers(file) != 0)) as i32);
        CloseHandle(file);
        say((if (ok != 0) { w!("Perfil exportado. Guarde o arquivo em local privado.") } else { w!("Erro de gravação. Descarte a cópia incompleta.") }), (!((ok != 0)) as i32));
        return ;
    }
    let mut total: i64 = 0i64;
    let mut ok: i32 = ((((((GetFileSizeEx(file, (&raw mut total)) != 0) && (total > 0i64)) && (total < 31200i64)) && (ReadFile(file, ((&raw mut data as *mut i8) as *mut u8), (total as u32), (&raw mut done), core::ptr::null_mut::<u8>()) != 0)) && (done == (total as u32))) as i32);
    CloseHandle(file);
    if (!((ok != 0)) || !((decode_profile((&raw mut data as *mut i8), (total as i32), (&raw mut t), (&raw mut s_check)) != 0))) {
        say(w!("Arquivo inválido ou versão desconhecida. O perfil foi mantido."), 1i32);
        return ;
    }
    let mut host: [u16; 256] = unsafe { core::mem::zeroed::<[u16; 256]>() };
    let mut url: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    let mut ips: [u16; 150] = unsafe { core::mem::zeroed::<[u16; 150]>() };
    let mut editor: [u16; 30001] = unsafe { core::mem::zeroed::<[u16; 30001]>() };
    let mut prompt: [u16; 850] = unsafe { core::mem::zeroed::<[u16; 850]>() };
    wide((&raw mut host as *mut u16), 256i32, (&raw mut s_check.primary.host as *mut i8));
    wide((&raw mut url as *mut u16), 770i32, (&raw mut t.url as *mut i8));
    wide((&raw mut ips as *mut u16), 150i32, (&raw mut t.ips as *mut i8));
    wide((&raw mut editor as *mut u16), ((60002u64 / 2u64) as i32), (&raw mut t.text as *mut i8));
    let mut mode: i32 = ((t.head[7usize] as i32) - 48i32);
    let mut idx: i32 = ((t.head[10usize] as i32) - 48i32);
    wsprintfW((&raw mut prompt as *mut u16), w!("Importar o servidor %s (%s) e %d regras?\nIPs    %s\nModo    %s\n\nVerifique se a URL inclui um nome de dispositivo antes de conectar. As preferências serão substituídas. O limite pode cortar entradas antigas. A inicialização e o último DNS conectado não mudam. Conecte uma vez para atualizar o perfil de login."), (&raw mut host as *mut u16), protocol(s_check.primary.proto), s_check.count, (&raw mut ips as *mut u16), (if (mode == GAME_SINGLE) { w!("Jogos / X-VPN sem placa virtual, túnel não verificado") } else { (if (mode == GAME_PAIR) { w!("Jogos / Compatibilidade, duas placas sem filtros globais") } else { (if (mode == VPN_SPLIT) { w!("Jogos com túnel dividido") } else { (if (mode == VPN_FULL) { w!("X-VPN") } else { (if (mode != 0) { w!("Exclusivo") } else { w!("Compatibilidade, sem filtros") }) }) }) }) }));
    if (MessageBoxW(g_mainwin, (&raw mut prompt as *mut u16), w!("Brisa DNS"), 292u32) != 6i32) {
        return ;
    }
    if !((resize_history(idx) != 0)) {
        say(w!("Memória insuficiente. Perfil mantido."), 1i32);
        return ;
    }
    let mut preset: i32 = CUSTOM_PRESET;
    {
        let mut i: i32 = 0i32;
        while (i < ((4256u64 / 304u64) as i32)) {
            if ((same((&raw mut t.url as *mut i8), (&raw mut g_presets[i as usize].url as *mut i8)) != 0) && (same((&raw mut t.ips as *mut i8), (&raw mut g_presets[i as usize].ips as *mut i8)) != 0)) {
                preset = i;
            }
            i += 1;
        }
    }
    let mut testURL: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    wcopy((&raw mut testURL as *mut u16), 770i32, (&raw mut url as *mut u16));
    if (((s_check.primary.proto == DOH) && (same((&raw mut s_check.primary.host as *mut i8), cstr!("dns.nextdns.io")) != 0)) && (nextdns_url((&raw mut testURL as *mut u16)) != 0)) {
        preset = 9i32;
    }
    sel(PROFILE, preset);
    fill_address(URL, (&raw mut url as *mut u16));
    SetWindowTextW(g_ctrl[IPS as usize], (&raw mut ips as *mut u16));
    SetWindowTextW(g_ctrl[EDITOR as usize], (&raw mut editor as *mut u16));
    g_choices.index = (idx as u32);
    sel(CAPACITY, idx);
    sel(MODE, mode);
    g_modeMissing = 0i32;
    g_options.mode = (mode as u32);
    g_options.cache = (((t.head[8usize] as i32) - 48i32) as u32);
    set_theme(((t.head[9usize] as i32) - 48i32));
    ok = save_options();
    ok = (((settings_save() != 0) && (ok != 0)) as i32);
    ok = (((savepref() != 0) && (ok != 0)) as i32);
    refresh();
    reset_test();
    update_controls();
    say((if (ok != 0) { w!("Perfil importado. Confira o servidor e o adaptador antes de conectar.") } else { w!("Perfil carregado. Algumas preferências não foram salvas.") }), (!((ok != 0)) as i32));
}
