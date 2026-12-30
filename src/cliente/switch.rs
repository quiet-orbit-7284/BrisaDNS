unsafe fn switch_notice(mut msg: *mut u16, mut problem: i32) {
    say(msg, problem);
    if !((IsWindowVisible(g_mainwin) != 0)) {
        tray_notice(w!("Brisa DNS"), msg, problem);
    }
}

unsafe fn select_endpoint(mut s: *mut Service) {
    sel(PROFILE, ((*s).preset as i32));
    fill_address(URL, (&raw mut (*s).url as *mut u16));
    SetWindowTextW(g_ctrl[IPS as usize], (&raw mut (*s).ips as *mut u16));
    reset_test();
    sync_active();
    if (g_activeService >= 0i32) {
        g_quickOffset = ((g_activeService / 4i32) * 4i32);
    }
}

unsafe fn valid_candidate(mut p: *mut Plan) -> i32 {
    if (((*p).mode != 0) && ((*p).primary.proto == PLAIN)) {
        return 0i32;
    }
    if (((*p).mode >= VPN_FULL) && !((vpn_path((&raw mut (*p).primary), (*p).mode) != 0))) {
        return 0i32;
    }
    return 1i32;
}

unsafe extern "C" fn test_change(mut unused: *mut u8) -> u32 {
    let _ = unused;
    let mut q: [u8; 320] = unsafe { core::mem::zeroed::<[u8; 320]>() };
    let mut a: [u8; 65535] = unsafe { core::mem::zeroed::<[u8; 65535]>() };
    let mut r: Result = unsafe { core::mem::zeroed::<Result>() };
    let mut n: i32 = makequery((&raw mut q as *mut u8), cstr!("example.com"), 1i32, 19314i32);
    let mut m: i32 = resolve((&raw mut g_changeDNS.candidate), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 1i32, (&raw mut r));
    g_changeDNS.ok = ((((((m > 0i32) && (r.code == 0i32)) && !((r.block != 0))) && (((*(&raw mut r.ip as *mut i8)) as i32) != 0)) && !((r.cached != 0))) as i32);
    g_changeDNS.ms = r.ms;
    return 0u32;
}

unsafe fn session_ready() -> i32 {
    return ((((((((g_state == ONLINE) && !((g_leaving != 0))) && !((is_paused() != 0))) && !((g_pathRequired != 0))) && !(!(g_diagThread).is_null())) && !((core::sync::atomic::AtomicI32::from_ptr((&raw mut g_engine.broken)).load(Ordering::Acquire) != 0))) && ((g_localOnly != 0) || ((!(g_guard).is_null() && (WaitForSingleObject(g_guard, 0u32) == 258u32)) && (!((g_engine.plan.mode != 0)) || (session_matches() != 0))))) as i32);
}

unsafe fn use_service(mut index: i32) {
    if (((index < 0i32) || (index >= (g_book.count as i32))) || !((can_change() != 0))) {
        return ;
    }
    let mut s: *mut Service = ((&raw mut g_book.rows as *mut Service)).wrapping_offset((index as isize));
    sync_active();
    if (index == g_activeService) {
        switch_notice(w!("Este já é o serviço principal."), 0i32);
        return ;
    }
    let mut p: *mut Plan = (&raw mut g_changeDNS.candidate);
    (*p).count = 0i32;
    (*p).cache = 0i32;
    (*p).mode = (if (g_state == ONLINE) { g_engine.plan.mode } else { (g_options.mode as i32) });
    if !((service_endpoint(s, (&raw mut (*p).primary)) != 0)) {
        switch_notice(w!("Endereço inválido. Confira o serviço em Meus DNS."), 1i32);
        return ;
    }
    if (((*p).mode != 0) && ((*p).primary.proto == PLAIN)) {
        switch_notice(w!("Troca recusada. A proteção exige um serviço com HTTPS ou TLS."), 1i32);
        return ;
    }
    if (g_state == IDLE) {
        select_endpoint(s);
        let mut ok: i32 = savepref();
        update_controls();
        let mut message: [u16; 160] = unsafe { core::mem::zeroed::<[u16; 160]>() };
        wsprintfW((&raw mut message as *mut u16), w!("%s selecionado. Clique em Conectar para ativar."), (&raw mut (*s).name as *mut u16));
        switch_notice((if (ok != 0) { (&raw mut message as *mut u16) } else { w!("Selecionado só nesta sessão. Não foi possível salvar a preferência.") }), (!((ok != 0)) as i32));
        return ;
    }
    if ((*p).mode >= VPN_FULL) {
        (*p).primary.systemRoute = g_engine.plan.primary.systemRoute;
        (*p).primary.pin = g_engine.plan.primary.pin;
        (*p).primary.luid = g_engine.plan.primary.luid;
    }
    if (!((session_ready() != 0)) || !((valid_candidate(p) != 0))) {
        switch_notice(w!("Troca cancelada. Confira a rota do DNS e o adaptador selecionado."), 1i32);
        return ;
    }
    if (((*p).primary.proto == PLAIN) && (g_engine.plan.primary.proto != PLAIN)) {
        if ((MessageBoxW(g_mainwin, w!("Este serviço envia consultas sem criptografia. Continuar?"), w!("Brisa DNS"), 292u32) != 6i32) || !((session_ready() != 0))) {
            return ;
        }
    }
    g_changeDNS.item = (*s);
    g_changeDNS.ok = 0i32;
    g_changeDNS.deadline = 0u64;
    g_changeDNS.thread = thread((test_change as *const () as *mut u8), core::ptr::null_mut::<u8>());
    if !(!(g_changeDNS.thread).is_null()) {
        switch_notice(w!("Falha ao iniciar o teste. O DNS anterior foi mantido."), 1i32);
        return ;
    }
    g_changeDNS.active = 1i32;
    let mut message: [u16; 200] = unsafe { core::mem::zeroed::<[u16; 200]>() };
    wsprintfW((&raw mut message as *mut u16), w!("Testando %s. O DNS atual continua atendendo."), (&raw mut (*s).name as *mut u16));
    say((&raw mut message as *mut u16), 0i32);
    update_controls();
}

unsafe fn release_switch() {
    core::sync::atomic::AtomicI32::from_ptr((&raw mut g_switchingGate)).store(0i32, Ordering::Release);
    g_changeDNS.active = 0i32;
}

unsafe fn cancel_switch(mut reason: *mut u16) {
    release_switch();
    update_controls();
    if ((g_state == ONLINE) && !((is_paused() != 0))) {
        switch_notice(reason, 1i32);
    }
}

unsafe fn change_tick() {
    if !((g_changeDNS.active != 0)) {
        return ;
    }
    if !(g_changeDNS.thread).is_null() {
        if (WaitForSingleObject(g_changeDNS.thread, 0u32) != 0u32) {
            return ;
        }
        CloseHandle(g_changeDNS.thread);
        g_changeDNS.thread = core::ptr::null_mut::<u8>();
        if !((g_changeDNS.ok != 0)) {
            cancel_switch(w!("O novo DNS não passou no teste de example.com. O anterior foi mantido."));
            return ;
        }
    }
    if (!((session_ready() != 0)) || !((valid_candidate((&raw mut g_changeDNS.candidate)) != 0))) {
        cancel_switch(w!("A conexão ou a rota mudou durante o teste. Troca cancelada."));
        return ;
    }
    if !((TryAcquireSRWLockExclusive(((&raw mut g_replyLock) as *mut u8)) != 0)) {
        if !((g_changeDNS.deadline != 0)) {
            g_changeDNS.deadline = (now() + 1400u64);
            core::sync::atomic::AtomicI32::from_ptr((&raw mut g_switchingGate)).store(1i32, Ordering::Release);
        } else {
            if (now() >= g_changeDNS.deadline) {
                cancel_switch(w!("Consultas antigas ainda em andamento. O DNS foi mantido. Tente novamente."));
            }
        }
        return ;
    }
    set_game_ipv4(0i32);
    g_engine.plan.primary = g_changeDNS.candidate.primary;
    flush_cache();
    session_reset();
    ReleaseSRWLockExclusive(((&raw mut g_replyLock) as *mut u8));
    release_switch();
    let mut cleared: i32 = (((g_localOnly != 0) || (DnsFlushResolverCache() != 0)) as i32);
    select_endpoint((&raw mut g_changeDNS.item));
    wide((&raw mut g_selectedHost as *mut u16), ((520u64 / 2u64) as i32), (&raw mut g_engine.plan.primary.host as *mut i8));
    g_latency = g_changeDNS.ms;
    let mut saved: i32 = savepref();
    remember_attempt();
    g_last = g_attempt;
    let mut resumed: i32 = ((!((g_loginEnabled != 0)) || (store_last() != 0)) as i32);
    if !((resumed != 0)) {
        if !((putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("UltimaConexao2"), core::ptr::null_mut::<u8>(), 0u32, 0i32) != 0)) {
            change_registration(0i32);
            g_loginEnabled = 0i32;
        }
    }
    update_controls();
    let mut message: [u16; 200] = unsafe { core::mem::zeroed::<[u16; 200]>() };
    wsprintfW((&raw mut message as *mut u16), w!("%s agora é o principal. Teste em %d ms. Nova sessão de estatísticas."), (&raw mut g_changeDNS.item.name as *mut u16), g_latency);
    if !((resumed != 0)) {
        switch_notice(w!("DNS alterado. Falha ao atualizar o perfil do login. Confira a inicialização."), 1i32);
    } else {
        if !((saved != 0)) {
            switch_notice(w!("DNS alterado. Não foi possível salvar a preferência de abertura."), 1i32);
        } else {
            if !((cleared != 0)) {
                switch_notice(w!("DNS alterado. O Windows não confirmou a limpeza do cache do sistema."), 1i32);
            } else {
                switch_notice((&raw mut message as *mut u16), 0i32);
            }
        }
    }
}

unsafe fn menu_services(mut menu: *mut u8) {
    sync_active();
    if !((g_book.count != 0)) {
        return ;
    }
    AppendMenuW(menu, 2048u32, 0u64, core::ptr::null_mut::<u16>());
    AppendMenuW(menu, 1u32, 0u64, (if (g_changeDNS.active != 0) { w!("Testando serviço...") } else { (if (g_state == ONLINE) { w!("Trocar DNS principal") } else { w!("Selecionar para conectar") }) }));
    {
        let mut i: u32 = 0u32;
        while (i < g_book.count) {
            {
                let mut active: i32 = (((i as i32) == g_activeService) as i32);
                AppendMenuW(menu, (((if (active != 0) { 8i32 } else { 0i32 }) | (if (!((can_change() != 0)) || (active != 0)) { 1i32 } else { 0i32 })) as u32), ((610u32 + i) as u64), (&raw mut g_book.rows[i as usize].name as *mut u16));
            }
            i += 1;
        }
    }
    AppendMenuW(menu, 2048u32, 0u64, core::ptr::null_mut::<u16>());
}
