#[repr(C)]
#[derive(Copy, Clone)]
struct Choices {
    version: u32,
    index: u32,
    resume: u32,
}
const _: () = assert!(core::mem::size_of::<Choices>() == 12);

static mut g_choices: Choices = Choices { version: 1u32, index: 2u32, resume: 0u32 };

static mut g_rankRevision: u32 = 0;

unsafe fn settings_save() -> i32 {
    return putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Painel2"), ((&raw mut g_choices) as *mut u8), 12u32, 0i32);
}

unsafe fn settings_load() {
    let mut edgeFile: [u16; 320] = unsafe { core::mem::zeroed::<[u16; 320]>() };
    let mut allowEdge: u32 = 0u32;
    let mut cb: u32 = 4u32;
    g_edgeFound = edge_path((&raw mut edgeFile as *mut u16));
    let mut err: i32 = RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("EdgeDoH1"), 8u32, core::ptr::null_mut::<u32>(), ((&raw mut allowEdge) as *mut u8), (&raw mut cb));
    g_edgeEnabled = (((g_edgeFound != 0) && ((err == 2i32) || ((!((err != 0)) && ((cb as u64) == 4u64)) && (allowEdge == 1u32)))) as i32);
    let mut c: Choices = unsafe { core::mem::zeroed::<Choices>() };
    let mut n: u32 = 12u32;
    if ((((!((RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("Painel2"), 8u32, core::ptr::null_mut::<u32>(), ((&raw mut c) as *mut u8), (&raw mut n)) != 0)) && ((n as u64) == 12u64)) && (c.version == 1u32)) && (c.index < (((20u64 / 4u64) as i32) as u32))) && (c.resume <= 1u32)) {
        g_choices = c;
    }
    if ((g_choices.resume != 0) && !((resize_history((g_choices.index as i32)) != 0))) {
        g_choices.index = 0u32;
        resize_history(0i32);
    }
    if ((g_choices.resume != 0) && !(g_stats.ring).is_null()) {
        g_stats.record = 1i32;
    }
    read_open_pref();
    g_loginEnabled = ((registration() == 1i32) as i32);
    if ((g_loginEnabled != 0) || (g_loginMoved != 0)) {
        load_last();
    }
}

unsafe fn set_capacity() {
    let mut idx: i32 = current(CAPACITY);
    if ((idx < 0i32) || (idx >= ((20u64 / 4u64) as i32))) {
        return ;
    }
    if (idx < (g_choices.index as i32)) {
        AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
        let mut loss: i32 = (g_stats.saved - g_capacities[idx as usize]);
        ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
        if ((loss > 0i32) && (MessageBoxW(g_mainwin, w!("Reduzir o limite remove as consultas mais antigas sem afetar os rankings. Continuar?"), w!("Brisa DNS"), 292u32) != 6i32)) {
            sel(CAPACITY, (g_choices.index as i32));
            return ;
        }
    }
    if !((resize_history(idx) != 0)) {
        sel(CAPACITY, (g_choices.index as i32));
        say(w!("Memória insuficiente. O limite anterior foi mantido."), 1i32);
        return ;
    }
    g_choices.index = (idx as u32);
    if (settings_save() != 0) {
        say(w!("Limite salvo. O ranking continua contando a sessão inteira."), 0i32);
    } else {
        say(w!("Limite alterado apenas nesta sessão. Não foi possível salvar."), 1i32);
    }
    history();
}

unsafe fn setup_panels() {
    settings_load();
    load_tray_prefs();
    btn(RANK, 8i32, w!("Rankings"), 14i32, 385i32, 176i32, 43i32);
    btn(SETTINGS, 8i32, w!("Opções"), 14i32, 519i32, 176i32, 43i32);
    btn(RECORD, 3i32, (if (g_stats.record != 0) { w!("Parar registro") } else { w!("Registrar consultas") }), 260i32, 108i32, 221i32, 41i32);
    combo(CAPACITY, 3i32, 685i32, 109i32, 134i32);
    add(CAPACITY, w!("200"));
    add(CAPACITY, w!("1.000"));
    add(CAPACITY, w!("5.000"));
    add(CAPACITY, w!("10.000"));
    add(CAPACITY, w!("50.000"));
    sel(CAPACITY, (g_choices.index as i32));
    btn(CLEAR, 3i32, w!("Limpar"), 837i32, 108i32, 187i32, 41i32);
    init_list();
    btn(DETAIL, 3i32, w!("Detalhes"), 260i32, 593i32, 135i32, 40i32);
    btn(GEO, 3i32, w!("País do IP"), 406i32, 593i32, 141i32, 40i32);
    btn(EGRESS, 3i32, w!("País de saída"), 558i32, 593i32, 168i32, 40i32);
    btn(MARK_PAGE, 3i32, w!("Marcar IP"), 737i32, 593i32, 135i32, 40i32);
    btn(LATEST, 3i32, w!("Ir à última"), 883i32, 593i32, 141i32, 40i32);
    combo(RANKFILTER, 4i32, 743i32, 117i32, 281i32);
    add(RANKFILTER, w!("Todas as fontes"));
    add(RANKFILTER, w!("DNS principal"));
    add(RANKFILTER, w!("Regras locais"));
    add(RANKFILTER, w!("DNS por regra"));
    add(RANKFILTER, w!("Só confirmados"));
    add(RANKFILTER, w!("Só prováveis"));
    sel(RANKFILTER, 0i32);
    btn(RANK_RESET, 4i32, w!("Zerar sessão"), 659i32, 22i32, 159i32, 39i32);
    btn(AUTO_OPEN, 5i32, w!("Ao abrir"), 262i32, 240i32, 242i32, 42i32);
    btn(FIX_LOGIN, 5i32, w!("Reparar início"), 518i32, 240i32, 204i32, 42i32);
    btn(TRY_LOGIN, 5i32, w!("Testar agora"), 736i32, 240i32, 286i32, 42i32);
    btn(FAST_LOGIN, 5i32, w!("Priorizar"), 716i32, 109i32, 128i32, 40i32);
    btn(STARTUP, 5i32, w!("Ativar"), 857i32, 109i32, 165i32, 40i32);
    btn(BACKGROUND, 5i32, w!("Ativar"), 857i32, 366i32, 165i32, 40i32);
    btn(ALERTS, 5i32, w!("Ativar"), 857i32, 471i32, 165i32, 40i32);
    btn(RESUME, 5i32, w!("Ativar"), 857i32, 576i32, 165i32, 40i32);
}

unsafe fn switch_labels() {
    SetWindowTextW(g_ctrl[AUTO_OPEN as usize], (if (g_reconnectOpen != 0) { w!("Ao abrir · Conectar") } else { w!("Ao abrir · Aguardar") }));
    SetWindowTextW(g_ctrl[STARTUP as usize], (if (g_loginEnabled != 0) { w!("Desativar") } else { (if (g_loginMoved != 0) { w!("Remover antigo") } else { w!("Ativar") }) }));
    SetWindowTextW(g_ctrl[ALERTS as usize], (if (g_trayPrefs.alerts != 0) { w!("Desativar") } else { w!("Ativar") }));
    SetWindowTextW(g_ctrl[BACKGROUND as usize], (if (g_trayPrefs.background != 0) { w!("Desativar") } else { w!("Ativar") }));
    SetWindowTextW(g_ctrl[RESUME as usize], (if (g_choices.resume != 0) { w!("Desativar") } else { w!("Ativar") }));
}

unsafe fn rank_bar(mut dc: *mut u8, mut x: i32, mut y: i32, mut w: i32, mut text_arg: *mut u16, mut amount: i32, mut max: i32, mut color: u32) {
    let mut num: [u16; 24] = unsafe { core::mem::zeroed::<[u16; 24]>() };
    wsprintfW((&raw mut num as *mut u16), w!("%d"), amount);
    label(dc, rect(x, y, (w - 64i32), 21i32), 7i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), text_arg, 0i32);
    label(dc, rect(((x + w) - 64i32), y, 64i32, 21i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (&raw mut num as *mut u16), 2i32);
    fillbox(dc, rect(x, (y + 24i32), w, 4i32), ((if (g_options.dark != 0) { ((((857886i32 & 255i32) << 16i32) | (857886i32 & 65280i32)) | ((857886i32 >> 16i32) & 255i32)) } else { ((((16054264i32 & 255i32) << 16i32) | (16054264i32 & 65280i32)) | ((16054264i32 >> 16i32) & 255i32)) }) as u32));
    let mut span: i32 = ((((((w as u64) * (amount as u64)) + (max as u64)) - 1u64) / (max as u64)) as i32);
    fillbox(dc, rect(x, (y + 24i32), span, 4i32), color);
}

unsafe fn session_label() -> *mut u16 {
    if !((g_last.valid != 0)) {
        return w!("Nenhuma conexão registrada");
    }
    let mut row: i32 = service_index((&raw mut g_book), (&raw mut g_last.data.url as *mut u16), (&raw mut g_last.data.ips as *mut u16));
    if (row >= 0i32) {
        return (&raw mut g_book.rows[row as usize].name as *mut u16);
    }
    if (weq((&raw mut g_last.data.url as *mut u16), w!("https://freedns.controld.com/p2")) != 0) {
        return w!("Control D p2");
    }
    let mut service: Service = Service { preset: g_last.data.idx, ..unsafe { core::mem::zeroed::<Service>() } };
    let mut e: Endpoint = unsafe { core::mem::zeroed::<Endpoint>() };
    wcopy((&raw mut service.url as *mut u16), ((1540u64 / 2u64) as i32), (&raw mut g_last.data.url as *mut u16));
    wcopy((&raw mut service.ips as *mut u16), ((300u64 / 2u64) as i32), (&raw mut g_last.data.ips as *mut u16));
    if !((service_endpoint((&raw mut service), (&raw mut e)) != 0)) {
        return w!("Perfil personalizado");
    }
    if (provider_id((&raw mut e)) == CD_OPEN) {
        return w!("Control D p0");
    }
    if (provider_id((&raw mut e)) == CONTROLD_DNS) {
        return w!("Control D");
    }
    if (provider_id((&raw mut e)) == NEXT_DNS) {
        return w!("NextDNS");
    }
    if (within_name((&raw mut e.host as *mut i8), cstr!("adguard-dns.com")) != 0) {
        return w!("AdGuard DNS");
    }
    return protocol(e.proto);
}

unsafe fn rank_panel(mut dc: *mut u8) {
    let mut r: Ranking = unsafe { core::mem::zeroed::<Ranking>() };
    let mut filter: i32 = current(RANKFILTER);
    if ((filter < 0i32) || (filter >= FILTERS)) {
        filter = 0i32;
    }
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    r = g_stats.rank[filter as usize];
    g_rankRevision = g_stats.count;
    let mut samples: i32 = (g_stats.count as i32);
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    let mut b: [u16; 380] = unsafe { core::mem::zeroed::<[u16; 380]>() };
    card(dc, 236i32, 84i32, 812i32, 102i32);
    badge(dc, 261i32, 115i32, IC_SHIELD, ((if (g_options.dark != 0) { ((((7267529i32 & 255i32) << 16i32) | (7267529i32 & 65280i32)) | ((7267529i32 >> 16i32) & 255i32)) } else { ((((27484i32 & 255i32) << 16i32) | (27484i32 & 65280i32)) | ((27484i32 >> 16i32) & 255i32)) }) as u32), ((if (g_options.dark != 0) { ((((1261114i32 & 255i32) << 16i32) | (1261114i32 & 65280i32)) | ((1261114i32 >> 16i32) & 255i32)) } else { ((((14546671i32 & 255i32) << 16i32) | (14546671i32 & 65280i32)) | ((14546671i32 >> 16i32) & 255i32)) }) as u32));
    label(dc, rect(313i32, 96i32, 409i32, 24i32), 10i32, ((if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) as u32), session_label(), 0i32);
    wsprintfW((&raw mut b as *mut u16), w!("%d confirmados   ·   %d prováveis"), (r.total - r.possible), r.possible);
    label(dc, rect(313i32, 121i32, 413i32, 28i32), 3i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (&raw mut b as *mut u16), 0i32);
    wsprintfW((&raw mut b as *mut u16), w!("%d consultas na sessão    ·    %d sem empresa"), samples, r.unknown);
    label(dc, rect(313i32, 152i32, 411i32, 21i32), 7i32, ((if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) as u32), (&raw mut b as *mut u16), 0i32);
    {
        let mut j: i32 = 0i32;
        while (j < 2i32) {
            {
                let mut x: i32 = (236i32 + (416i32 * j));
                let mut top: [i32; 7] = unsafe { core::mem::zeroed::<[i32; 7]>() };
                card(dc, x, 204i32, 396i32, 412i32);
                let mut freq: *mut i32 = (if (j != 0) { (&raw mut r.nation as *mut i32) } else { (&raw mut r.company as *mut i32) });
                let mut n: i32 = top_items(freq, (if (j != 0) { NATIONS } else { ((42624u64 / 592u64) as i32) }), (&raw mut top as *mut i32), ((28u64 / 4u64) as i32));
                badge(dc, (x + 21i32), 223i32, (if (j != 0) { IC_GLOBE } else { IC_LAYERS }), ((if (j != 0) { (if (g_options.dark != 0) { ((((8763135i32 & 255i32) << 16i32) | (8763135i32 & 65280i32)) | ((8763135i32 >> 16i32) & 255i32)) } else { ((((3172038i32 & 255i32) << 16i32) | (3172038i32 & 65280i32)) | ((3172038i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((7267529i32 & 255i32) << 16i32) | (7267529i32 & 65280i32)) | ((7267529i32 >> 16i32) & 255i32)) } else { ((((27484i32 & 255i32) << 16i32) | (27484i32 & 65280i32)) | ((27484i32 >> 16i32) & 255i32)) }) }) as u32), ((if (j != 0) { (if (g_options.dark != 0) { ((((1717586i32 & 255i32) << 16i32) | (1717586i32 & 65280i32)) | ((1717586i32 >> 16i32) & 255i32)) } else { ((((15331839i32 & 255i32) << 16i32) | (15331839i32 & 65280i32)) | ((15331839i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((1261114i32 & 255i32) << 16i32) | (1261114i32 & 65280i32)) | ((1261114i32 >> 16i32) & 255i32)) } else { ((((14546671i32 & 255i32) << 16i32) | (14546671i32 & 65280i32)) | ((14546671i32 >> 16i32) & 255i32)) }) }) as u32));
                label(dc, rect((x + 72i32), 222i32, 300i32, 40i32), 9i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (if (j != 0) { w!("Países das empresas") } else { w!("Empresas mais bloqueadas") }), 0i32);
                {
                    let mut k: i32 = 0i32;
                    while (k < n) {
                        {
                            let mut idx: i32 = top[k as usize];
                            if (j != 0) {
                                wcopy((&raw mut b as *mut u16), 380i32, country_label(idx));
                            } else {
                                wide((&raw mut b as *mut u16), 380i32, (&raw mut g_owners[idx as usize].name as *mut i8));
                            }
                            rank_bar(dc, (x + 23i32), (280i32 + (45i32 * k)), 350i32, (&raw mut b as *mut u16), (*(freq).wrapping_offset(idx as isize)), (*(freq).wrapping_offset(top[0usize] as isize)), ((if (j != 0) { (if (g_options.dark != 0) { ((((8763135i32 & 255i32) << 16i32) | (8763135i32 & 65280i32)) | ((8763135i32 >> 16i32) & 255i32)) } else { ((((3172038i32 & 255i32) << 16i32) | (3172038i32 & 65280i32)) | ((3172038i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((7267529i32 & 255i32) << 16i32) | (7267529i32 & 65280i32)) | ((7267529i32 >> 16i32) & 255i32)) } else { ((((27484i32 & 255i32) << 16i32) | (27484i32 & 65280i32)) | ((27484i32 >> 16i32) & 255i32)) }) }) as u32));
                        }
                        k += 1;
                    }
                }
                if !((n != 0)) {
                    badge(dc, (x + 179i32), 371i32, IC_CHART, ((if (g_options.dark != 0) { ((((9480631i32 & 255i32) << 16i32) | (9480631i32 & 65280i32)) | ((9480631i32 >> 16i32) & 255i32)) } else { ((((6584452i32 & 255i32) << 16i32) | (6584452i32 & 65280i32)) | ((6584452i32 >> 16i32) & 255i32)) }) as u32), ((if (g_options.dark != 0) { ((((857886i32 & 255i32) << 16i32) | (857886i32 & 65280i32)) | ((857886i32 >> 16i32) & 255i32)) } else { ((((16054264i32 & 255i32) << 16i32) | (16054264i32 & 65280i32)) | ((16054264i32 >> 16i32) & 255i32)) }) as u32));
                    label(dc, rect((x + 12i32), 423i32, 372i32, 30i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (if !((r.total != 0)) { w!("Nenhum bloqueio neste filtro") } else { w!("Sem identificação disponível") }), 1i32);
                    label(dc, rect((x + 12i32), 454i32, 372i32, 26i32), 7i32, ((if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) as u32), (if (r.total != 0) { w!("Empresa fora do catálogo local.") } else { w!("Só entram consultas feitas pelo Brisa.") }), 1i32);
                }
            }
            j += 1;
        }
    }
    let mut noFilters: i32 = (((g_last.valid != 0) && ((weq((&raw mut g_last.data.url as *mut u16), w!("https://freedns.controld.com/p0")) != 0) || (weq((&raw mut g_last.data.url as *mut u16), w!("tls://p0.freedns.controld.com")) != 0))) as i32);
    label(dc, rect(236i32, 623i32, 812i32, 34i32), 7i32, ((if (noFilters != 0) { (if (g_options.dark != 0) { ((((16751000i32 & 255i32) << 16i32) | (16751000i32 & 65280i32)) | ((16751000i32 >> 16i32) & 255i32)) } else { ((((11548484i32 & 255i32) << 16i32) | (11548484i32 & 65280i32)) | ((11548484i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) }) as u32), (if (noFilters != 0) { w!("Control D p0 não filtra. Em Meus DNS, use o modelo p2 ou o ID do seu perfil.") } else { (if ((g_edgeEnabled != 0) && (has_filters((g_options.mode as i32)) != 0)) { w!("O DNS próprio do Edge fica fora do ranking. O país é uma estimativa pela empresa.") } else { w!("País estimado pela empresa. Só entram consultas feitas pelo Brisa.") }) }), 0i32);
}

unsafe fn settings_row(mut dc: *mut u8, mut y: i32, mut icon: i32, mut title: *mut u16, mut subtitle: *mut u16, mut enabled: i32) {
    badge(dc, 262i32, (y + 10i32), icon, ((if (enabled != 0) { (if (g_options.dark != 0) { ((((7267529i32 & 255i32) << 16i32) | (7267529i32 & 65280i32)) | ((7267529i32 >> 16i32) & 255i32)) } else { ((((27484i32 & 255i32) << 16i32) | (27484i32 & 65280i32)) | ((27484i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) }) as u32), ((if (enabled != 0) { (if (g_options.dark != 0) { ((((1261114i32 & 255i32) << 16i32) | (1261114i32 & 65280i32)) | ((1261114i32 >> 16i32) & 255i32)) } else { ((((14546671i32 & 255i32) << 16i32) | (14546671i32 & 65280i32)) | ((14546671i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((857886i32 & 255i32) << 16i32) | (857886i32 & 65280i32)) | ((857886i32 >> 16i32) & 255i32)) } else { ((((16054264i32 & 255i32) << 16i32) | (16054264i32 & 65280i32)) | ((16054264i32 >> 16i32) & 255i32)) }) }) as u32));
    label(dc, rect(316i32, y, 516i32, 27i32), 9i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), title, 0i32);
    label(dc, rect(316i32, (y + 30i32), 535i32, 25i32), 7i32, ((if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) as u32), subtitle, 0i32);
}

unsafe fn login_status() -> *mut u16 {
    if (g_loginMoved != 0) {
        return w!("O caminho mudou. Abra a cópia instalada e use Reparar início.");
    }
    if !((g_loginEnabled != 0)) {
        return w!("Desativado. Ative para reconectar o último DNS ao entrar na conta.");
    }
    if ((g_fastLogin != 0) && (g_loginHealth == TASK_OFF)) {
        return w!("Tarefa desativada no Windows. Use Reparar início para reativar.");
    }
    if ((g_fastLogin != 0) && (g_loginHealth == TASK_ABSENT)) {
        return w!("Tarefa ausente no Windows. Clique em Reparar início.");
    }
    if ((g_fastLogin != 0) && (g_loginHealth == TASK_CHANGED)) {
        return w!("Comando ou gatilho alterado. Confira a tarefa e use Reparar início.");
    }
    if ((g_fastLogin != 0) && (g_loginHealth == TASK_UNKNOWN)) {
        return w!("Agendador indisponível. Confira o início automático no Windows.");
    }
    if ((g_profileLocked != 0) && !((g_last.valid != 0))) {
        return w!("O Windows ainda não liberou o perfil. Confira a conta e tente novamente.");
    }
    if (!((g_last.valid != 0)) || !((g_profileSaved != 0))) {
        return w!("Falta o perfil. Conecte ao servidor e à placa desejados uma vez.");
    }
    if (g_loginPending != 0) {
        return w!("Reconexão em andamento. Veja a mensagem na parte inferior da janela.");
    }
    if ((!((g_last.local != 0)) && (g_last.data.version >= 2u32)) && (g_last.data.version != (g_options.mode + 2u32))) {
        return w!("Modo alterado. Reconecte manualmente para salvar o novo modo de proteção.");
    }
    if (g_last.local != 0) {
        return w!("Somente proxy local. Conecte a uma placa para alterar o DNS do Windows.");
    }
    return (if (g_fastLogin != 0) { w!("Tarefa de login verificada. O Windows pode pedir permissão para aplicar o DNS.") } else { w!("Início padrão. Em Inicialização do Windows, confira se o Brisa está ativo.") });
}

unsafe fn panel_settings(mut dc: *mut u8) {
    card(dc, 236i32, 84i32, 812i32, 226i32);
    let mut issue: i32 = (((g_loginMoved != 0) || ((g_loginEnabled != 0) && (((!((g_last.valid != 0)) || !((g_profileSaved != 0))) || ((!((g_last.local != 0)) && (g_last.data.version >= 2u32)) && (g_last.data.version != (g_options.mode + 2u32)))) || ((g_fastLogin != 0) && (g_loginHealth != TASK_VALID))))) as i32);
    let mut color: u32 = ((if (issue != 0) { (if (g_options.dark != 0) { ((((16751000i32 & 255i32) << 16i32) | (16751000i32 & 65280i32)) | ((16751000i32 >> 16i32) & 255i32)) } else { ((((11548484i32 & 255i32) << 16i32) | (11548484i32 & 65280i32)) | ((11548484i32 >> 16i32) & 255i32)) }) } else { (if (g_loginEnabled != 0) { (if (g_options.dark != 0) { ((((7267529i32 & 255i32) << 16i32) | (7267529i32 & 65280i32)) | ((7267529i32 >> 16i32) & 255i32)) } else { ((((27484i32 & 255i32) << 16i32) | (27484i32 & 65280i32)) | ((27484i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) }) }) as u32);
    badge(dc, 262i32, 108i32, IC_MONITOR, ((if (issue != 0) { (if (g_options.dark != 0) { ((((16751000i32 & 255i32) << 16i32) | (16751000i32 & 65280i32)) | ((16751000i32 >> 16i32) & 255i32)) } else { ((((11548484i32 & 255i32) << 16i32) | (11548484i32 & 65280i32)) | ((11548484i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((7267529i32 & 255i32) << 16i32) | (7267529i32 & 65280i32)) | ((7267529i32 >> 16i32) & 255i32)) } else { ((((27484i32 & 255i32) << 16i32) | (27484i32 & 65280i32)) | ((27484i32 >> 16i32) & 255i32)) }) }) as u32), ((if (issue != 0) { (if (g_options.dark != 0) { ((((4204593i32 & 255i32) << 16i32) | (4204593i32 & 65280i32)) | ((4204593i32 >> 16i32) & 255i32)) } else { ((((16772586i32 & 255i32) << 16i32) | (16772586i32 & 65280i32)) | ((16772586i32 >> 16i32) & 255i32)) }) } else { (if (g_options.dark != 0) { ((((1261114i32 & 255i32) << 16i32) | (1261114i32 & 65280i32)) | ((1261114i32 >> 16i32) & 255i32)) } else { ((((14546671i32 & 255i32) << 16i32) | (14546671i32 & 65280i32)) | ((14546671i32 >> 16i32) & 255i32)) }) }) as u32));
    label(dc, rect(315i32, 110i32, 392i32, 34i32), 3i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), w!("Iniciar com o Windows"), 0i32);
    label(dc, rect(262i32, 156i32, 760i32, 26i32), 7i32, color, login_status(), 0i32);
    let mut b: [u16; 470] = unsafe { core::mem::zeroed::<[u16; 470]>() };
    if (g_last.valid != 0) {
        wsprintfW((&raw mut b as *mut u16), w!("%s   ·   %s"), (&raw mut g_last.adapter as *mut u16), session_label());
    } else {
        wcopy((&raw mut b as *mut u16), 470i32, w!("Conecte uma vez para definir o DNS e o adaptador."));
    }
    label(dc, rect(262i32, 188i32, 760i32, 29i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (&raw mut b as *mut u16), 0i32);
    if (!((g_loginEnabled != 0)) && !((g_loginMoved != 0))) {
        label(dc, rect(262i32, 239i32, 751i32, 41i32), 2i32, ((if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) as u32), w!("Ative o início automático para testar e ajustar a reconexão."), 0i32);
    }
    card(dc, 236i32, 329i32, 812i32, 327i32);
    fillbox(dc, rect(262i32, 440i32, 760i32, 1i32), ((if (g_options.dark != 0) { ((((2768201i32 & 255i32) << 16i32) | (2768201i32 & 65280i32)) | ((2768201i32 >> 16i32) & 255i32)) } else { ((((14476776i32 & 255i32) << 16i32) | (14476776i32 & 65280i32)) | ((14476776i32 >> 16i32) & 255i32)) }) as u32));
    fillbox(dc, rect(262i32, 545i32, 760i32, 1i32), ((if (g_options.dark != 0) { ((((2768201i32 & 255i32) << 16i32) | (2768201i32 & 65280i32)) | ((2768201i32 >> 16i32) & 255i32)) } else { ((((14476776i32 & 255i32) << 16i32) | (14476776i32 & 65280i32)) | ((14476776i32 >> 16i32) & 255i32)) }) as u32));
    settings_row(dc, 357i32, IC_MOON, w!("Abrir em segundo plano"), (if (g_trayPrefs.background != 0) { w!("Ao entrar no Windows, o Brisa vai direto para a bandeja.") } else { w!("A janela ficará visível no início automático.") }), (g_trayPrefs.background as i32));
    settings_row(dc, 462i32, IC_BELL, w!("Notificações de conexão"), (if (g_trayPrefs.alerts != 0) { w!("O Windows pode avisar quando o estado do DNS mudar.") } else { w!("O ícone da bandeja continua mostrando o estado da conexão.") }), (g_trayPrefs.alerts as i32));
    settings_row(dc, 567i32, IC_FILE, w!("Registrar consultas ao abrir"), (if (g_choices.resume != 0) { w!("Os domínios ficam na memória até limpar o histórico ou sair.") } else { w!("Para registrar apenas nesta sessão, abra Atividade.") }), (g_choices.resume as i32));
}
