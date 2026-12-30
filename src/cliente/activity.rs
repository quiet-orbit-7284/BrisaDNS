static mut g_displayed: i32 = 0i32;

static mut g_stickEnd: i32 = 1i32;

static mut g_loadingRows: i32 = 0;

static mut g_displayRev: u32 = ((-1i32) as u32);

static mut g_firstSerial: u64 = 0;

unsafe fn country_label(mut country: i32) -> *mut u16 {
    static mut s_labels: [*mut u16; 22] = [w!("Sem dados"), w!("Estados Unidos"), w!("Brasil"), w!("França"), w!("Alemanha"), w!("Reino Unido"), w!("China"), w!("Coreia do Sul"), w!("Japão"), w!("Canadá"), w!("Israel"), w!("Países Baixos"), w!("Rússia"), w!("Índia"), w!("Suécia"), w!("Irlanda"), w!("Espanha"), w!("Dinamarca"), w!("Polônia"), w!("Suíça"), w!("Austrália"), w!("Singapura")];
    return (if ((country >= 0i32) && (country < ((176u64 / 8u64) as i32))) { s_labels[country as usize] } else { s_labels[0usize] });
}

unsafe fn status_text(mut r: *mut Result) -> *mut u16 {
    if ((*r).block == LOCAL_BLOCK) {
        return w!("Regra local");
    }
    if ((*r).block == DNS_BLOCK) {
        return w!("Bloq. DNS");
    }
    if ((*r).block == LIKELY_BLOCK) {
        return w!("Provável");
    }
    if ((*r).v4hint != 0) {
        return w!("Pref. IPv4");
    }
    return rcode((*r).code);
}

unsafe fn type_text(mut out: *mut u16, mut type_: i32) {
    let mut s: *mut u16 = (if (type_ == 1i32) { w!("A") } else { (if (type_ == 28i32) { w!("AAAA") } else { (if (type_ == 65i32) { w!("HTTPS") } else { (if (type_ == 5i32) { w!("CNAME") } else { (if (type_ == 12i32) { w!("PTR") } else { (if (type_ == 15i32) { w!("MX") } else { (if (type_ == 16i32) { w!("TXT") } else { (if (type_ == 33i32) { w!("SRV") } else { core::ptr::null_mut::<u16>() }) }) }) }) }) }) }) });
    if !(s).is_null() {
        wcopy(out, 16i32, s);
    } else {
        wsprintfW(out, w!("%d"), type_);
    }
}

unsafe fn dest_text(mut d: *mut u16, mut r: *mut Result) {
    if ((*r).cached != 0) {
        wcopy(d, 40i32, w!("Cache"));
    } else {
        if ((*r).dest > 0i32) {
            wide(d, 40i32, (&raw mut g_presets[((*r).dest - 1i32) as usize].key as *mut i8));
        } else {
            wcopy(d, 40i32, (if ((*r).dest < 0i32) { w!("Local") } else { protocol((*r).proto) }));
        }
    }
}

unsafe fn entry_for(mut row: i32, mut out: *mut Entry) -> i32 {
    if ((row < 0i32) || (row >= g_displayed)) {
        return 0i32;
    }
    let mut found: i32 = 0i32;
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    if (g_stats.saved != 0) {
        let mut serial: u64 = (g_firstSerial + (row as u64));
        let mut oldest: u64 = ((g_stats.next - (g_stats.saved as u64)) + 1u64);
        if ((serial >= oldest) && (serial <= g_stats.next)) {
            (*out) = (*(g_stats.ring).wrapping_offset(logindex((&raw mut g_stats), ((serial - oldest) as i32)) as isize));
            found = 1i32;
        }
    }
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    return found;
}

unsafe fn cell_text(mut info: *mut DisplayInfo) {
    let mut it: *mut LVItem = (&raw mut (*info).item);
    if ((!((((*it).mask & 1u32) != 0)) || !(!((*it).text).is_null())) || ((*it).cap <= 0i32)) {
        return ;
    }
    (*((*it).text).wrapping_offset(0isize)) = 0u16;
    let mut e: Entry = unsafe { core::mem::zeroed::<Entry>() };
    if !((entry_for((*it).item, (&raw mut e)) != 0)) {
        return ;
    }
    let mut r: *mut Result = (&raw mut e.r);
    let mut text: [u16; 320] = unsafe { core::mem::zeroed::<[u16; 320]>() };
    'sair: {
        match (*it).sub {
            0 => {
                wsprintfW((&raw mut text as *mut u16), w!("%02u:%02u:%02u"), (e.when.hour as i32), (e.when.min as i32), (e.when.sec as i32));
                break 'sair;
            },
            1 => {
                wide((&raw mut text as *mut u16), 320i32, (&raw mut (*r).name as *mut i8));
                break 'sair;
            },
            2 => {
                wcopy((&raw mut text as *mut u16), 320i32, status_text(r));
                break 'sair;
            },
            3 => {
                wide((&raw mut text as *mut u16), 320i32, (&raw mut g_owners[e.owner as usize].name as *mut i8));
                break 'sair;
            },
            4 => {
                wide((&raw mut text as *mut u16), 320i32, (&raw mut g_countries[g_owners[e.owner as usize].country as usize].iso as *mut i8));
                break 'sair;
            },
            5 => {
                wide((&raw mut text as *mut u16), 320i32, (if ((e.geo[0usize] as i32) != 0) { (&raw mut e.geo as *mut i8) } else { cstr!("--") }));
                break 'sair;
            },
            6 => {
                wide((&raw mut text as *mut u16), 320i32, (&raw mut (*r).ip as *mut i8));
                break 'sair;
            },
            7 => {
                type_text((&raw mut text as *mut u16), (*r).type_);
                break 'sair;
            },
            8 => {
                dest_text((&raw mut text as *mut u16), r);
                break 'sair;
            },
            9 => {
                wsprintfW((&raw mut text as *mut u16), w!("%d"), (*r).ms);
                break 'sair;
            },
            _ => {},
        }
    }
    wcopy((*it).text, (*it).cap, (&raw mut text as *mut u16));
}

unsafe fn init_list() {
    create_control(HIST, 3i32, w!("SysListView32"), w!(""), 4109u32, 260i32, 207i32, 764i32, 365i32, 7i32);
    let mut list: *mut u8 = g_ctrl[HIST as usize];
    SendMessageW(list, 8197u32, 1u64, 0i64);
    SendMessageW(list, 4150u32, 0u64, 65568i64);
    let mut headers: [*mut u16; 10] = [w!("Hora"), w!("Domínio"), w!("Resposta"), w!("Empresa"), w!("Ref."), w!("IP país"), w!("IP de resposta"), w!("Tipo"), w!("Via"), w!("ms")];
    let mut widths: [i32; 10] = [75i32, 195i32, 101i32, 119i32, 54i32, 77i32, 190i32, 70i32, 101i32, 65i32];
    {
        let mut i: i32 = 0i32;
        while (i < ((80u64 / 8u64) as i32)) {
            {
                let mut c: LVColumn = LVColumn { mask: 14u32, width: px(widths[i as usize]), text: headers[i as usize], sub: i, ..unsafe { core::mem::zeroed::<LVColumn>() } };
                SendMessageW(list, 4193u32, (i as u64), ((&raw mut c) as usize as i64));
            }
            i += 1;
        }
    }
}

unsafe fn selected_row() -> i32 {
    return (SendMessageW(g_ctrl[HIST as usize], 4108u32, ((-1i32) as u64), 2i64) as i32);
}

unsafe fn history() {
    let mut list: *mut u8 = g_ctrl[HIST as usize];
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    let mut count: i32 = g_stats.saved;
    let mut rev: u32 = g_stats.revision;
    let mut serial: u64 = ((g_stats.next - (g_stats.saved as u64)) + 1u64);
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    if (rev == g_displayRev) {
        return ;
    }
    g_loadingRows = 1i32;
    let mut chosenRow: i32 = selected_row();
    let mut top: i32 = (SendMessageW(list, 4135u32, 0u64, 0i64) as i32);
    let mut shown: i32 = (SendMessageW(list, 4136u32, 0u64, 0i64) as i32);
    let mut follow: i32 = ((((g_stickEnd != 0) && (chosenRow < 0i32)) && (!((g_displayed != 0)) || (((top + shown) + 1i32) >= g_displayed))) as i32);
    let mut old: u64 = g_firstSerial;
    g_firstSerial = serial;
    g_displayed = count;
    g_displayRev = rev;
    SendMessageW(list, 4143u32, (count as u64), 2i64);
    if ((chosenRow >= 0i32) && (old != serial)) {
        let mut mark: LVItem = LVItem { maskstate: 3u32, ..unsafe { core::mem::zeroed::<LVItem>() } };
        SendMessageW(list, 4139u32, ((-1i32) as u64), ((&raw mut mark) as usize as i64));
        if (((old + (chosenRow as u64)) >= serial) && ((old + (chosenRow as u64)) < (serial + (count as u64)))) {
            mark.state = 3u32;
            SendMessageW(list, 4139u32, ((old + (chosenRow as u64)) - serial), ((&raw mut mark) as usize as i64));
        }
    }
    if ((follow != 0) && (count != 0)) {
        SendMessageW(list, 4115u32, ((count - 1i32) as u64), 0i64);
    }
    InvalidateRect(list, core::ptr::null_mut::<Rect>(), 0i32);
    g_loadingRows = 0i32;
    let mut caption: Rect = rect(236i32, 141i32, 660i32, 39i32);
    InvalidateRect(g_mainwin, (&raw mut caption), 0i32);
}

unsafe fn details(mut iponly: i32) {
    let mut e: Entry = unsafe { core::mem::zeroed::<Entry>() };
    if !((entry_for(selected_row(), (&raw mut e)) != 0)) {
        say(w!("Selecione uma consulta na lista."), 1i32);
        return ;
    }
    let mut r: *mut Result = (&raw mut e.r);
    let mut domainW: [u16; 256] = unsafe { core::mem::zeroed::<[u16; 256]>() };
    let mut ip: [u16; 64] = unsafe { core::mem::zeroed::<[u16; 64]>() };
    let mut company: [u16; 40] = unsafe { core::mem::zeroed::<[u16; 40]>() };
    let mut geo: [u16; 4] = unsafe { core::mem::zeroed::<[u16; 4]>() };
    let mut via: [u16; 40] = unsafe { core::mem::zeroed::<[u16; 40]>() };
    let mut type_: [u16; 16] = unsafe { core::mem::zeroed::<[u16; 16]>() };
    let mut text: [u16; 1000] = unsafe { core::mem::zeroed::<[u16; 1000]>() };
    wide((&raw mut domainW as *mut u16), 256i32, (&raw mut (*r).name as *mut i8));
    wide((&raw mut ip as *mut u16), 64i32, (&raw mut (*r).ip as *mut i8));
    wide((&raw mut company as *mut u16), 40i32, (&raw mut g_owners[e.owner as usize].name as *mut i8));
    wide((&raw mut geo as *mut u16), 4i32, (if ((e.geo[0usize] as i32) != 0) { (&raw mut e.geo as *mut i8) } else { cstr!("--") }));
    dest_text((&raw mut via as *mut u16), r);
    type_text((&raw mut type_ as *mut u16), (*r).type_);
    if !((iponly != 0)) {
        let mut ede: [u16; 44] = unsafe { core::mem::zeroed::<[u16; 44]>() };
        if ((*r).ede != 0) {
            wsprintfW((&raw mut ede as *mut u16), w!("  (EDE %d)"), (*r).ede);
        } else {
            if ((*r).sign == NEXT_PAGE) {
                wcopy((&raw mut ede as *mut u16), 44i32, w!("  (página de bloqueio do NextDNS)"));
            } else {
                if ((*r).sign == EMPTY_NEGATIVE) {
                    wcopy((&raw mut ede as *mut u16), 44i32, w!("  (negativa vazia do Control D)"));
                } else {
                    if ((*r).sign == KNOWN_PAGE) {
                        wcopy((&raw mut ede as *mut u16), 44i32, w!("  (IP marcado nesta sessão)"));
                    } else {
                        if ((*r).sign == NULL_IP) {
                            wcopy((&raw mut ede as *mut u16), 44i32, w!("  (endereço nulo)"));
                        }
                    }
                }
            }
        }
        wsprintfW((&raw mut text as *mut u16), w!("%s\n%02u/%02u/%04u   %02u:%02u:%02u    ·    %s    ·    %d ms\n\nOrigem da consulta    Este computador\nVia    %s%s\nResultado    %s%s\nResposta DNS    %s\nPrimeiro IP    %s\nPaís estimado do IP    %s\n\nEmpresa associada    %s\nPaís de referência    %s\n\nO país da empresa é uma estimativa por domínio. Para localizar um IP público, use País do IP."), (&raw mut domainW as *mut u16), (e.when.day as i32), (e.when.month as i32), (e.when.year as i32), (e.when.hour as i32), (e.when.min as i32), (e.when.sec as i32), (&raw mut type_ as *mut u16), (*r).ms, (&raw mut via as *mut u16), (if ((*r).backup != 0) { w!("  (reserva)") } else { w!("") }), status_text(r), (&raw mut ede as *mut u16), rcode((*r).code), (if (((*(&raw mut ip as *mut u16)) as i32) != 0) { (&raw mut ip as *mut u16) } else { w!("—") }), (&raw mut geo as *mut u16), (&raw mut company as *mut u16), country_label(g_owners[e.owner as usize].country));
        MessageBoxW(g_mainwin, (&raw mut text as *mut u16), w!("Detalhes da consulta"), 64u32);
        return ;
    }
    if !(g_geoThread).is_null() {
        say(w!("Aguarde a localização do IP anterior."), 0i32);
        return ;
    }
    if (!((public_ip((&raw mut (*r).ip as *mut i8)) != 0)) || ((*r).block != 0)) {
        say(w!("Sem IP público disponível. Domínios bloqueados não são consultados de novo."), 1i32);
        return ;
    }
    if (e.geo[0usize] != 0) {
        wsprintfW((&raw mut text as *mut u16), w!("País estimado de %s   ·   %s"), (&raw mut ip as *mut u16), (&raw mut geo as *mut u16));
        say((&raw mut text as *mut u16), 0i32);
        return ;
    }
    wsprintfW((&raw mut text as *mut u16), w!("Enviar o IP %s a api.country.is para estimar o país?\n\nO serviço recebe o IP escolhido e vê o seu IP de saída. O Brisa não envia o domínio nem a lista de consultas. O resultado pode indicar um servidor de distribuição de conteúdo."), (&raw mut ip as *mut u16));
    if (MessageBoxW(g_mainwin, (&raw mut text as *mut u16), w!("Localizar o IP de resposta"), 292u32) != 6i32) {
        return ;
    }
    let mut currentRow: Entry = unsafe { core::mem::zeroed::<Entry>() };
    if (!((entry_for(selected_row(), (&raw mut currentRow)) != 0)) || (currentRow.serial != e.serial)) {
        return ;
    }
    zero(((&raw mut g_lookup) as *mut u8), 88i32);
    slice((&raw mut g_lookup.ip as *mut i8), ((64u64 / 1u64) as i32), (&raw mut (*r).ip as *mut i8), len((&raw mut (*r).ip as *mut i8)));
    g_lookup.epoch = g_stats.epoch;
    g_geoThread = thread((lookup_worker as *const () as *mut u8), ((&raw mut g_lookup) as *mut u8));
    say((if !(g_geoThread).is_null() { w!("Consultando o país do IP selecionado...") } else { w!("Falha ao iniciar a consulta.") }), (!(!(g_geoThread).is_null()) as i32));
}

unsafe fn egress_country() {
    if !(g_geoThread).is_null() {
        say(w!("Aguarde a verificação de país em andamento."), 0i32);
        return ;
    }
    if (MessageBoxW(g_mainwin, w!("Verificar o país estimado da sua saída atual para a internet?\n\nO serviço api.country.is verá seu IP público. Nenhum domínio do histórico será enviado. Uma VPN ou uma rota específica do DNS pode mudar o resultado."), w!("País de saída"), 292u32) != 6i32) {
        return ;
    }
    zero(((&raw mut g_lookup) as *mut u8), 88i32);
    g_lookup.self_ = 1i32;
    g_lookup.epoch = g_stats.epoch;
    g_geoThread = thread((lookup_worker as *const () as *mut u8), ((&raw mut g_lookup) as *mut u8));
    say((if !(g_geoThread).is_null() { w!("Consultando o país da saída atual...") } else { w!("Falha ao iniciar a consulta.") }), (!(!(g_geoThread).is_null()) as i32));
}

unsafe fn geo_finished() {
    CloseHandle(g_geoThread);
    g_geoThread = core::ptr::null_mut::<u8>();
    if (g_lookup.epoch != g_stats.epoch) {
        zero(((&raw mut g_lookup) as *mut u8), 88i32);
        return ;
    }
    if !((g_lookup.out[0usize] != 0)) {
        say(w!("País indisponível. Confira se o DNS permite api.country.is."), 1i32);
    } else {
        if (g_lookup.self_ != 0) {
            let mut cc: [u16; 4] = unsafe { core::mem::zeroed::<[u16; 4]>() };
            let mut msg: [u16; 480] = unsafe { core::mem::zeroed::<[u16; 480]>() };
            wide((&raw mut cc as *mut u16), 4i32, (&raw mut g_lookup.out as *mut i8));
            let mut country: *mut u16 = (&raw mut cc as *mut u16);
            {
                let mut i: i32 = 1i32;
                while (i < NATIONS) {
                    if (same((&raw mut g_lookup.out as *mut i8), (&raw mut g_countries[i as usize].iso as *mut i8)) != 0) {
                        country = country_label(i);
                    }
                    i += 1;
                }
            }
            wsprintfW((&raw mut msg as *mut u16), w!("País de saída estimado agora    %s  (%s)\n\nO Brisa recebe as consultas deste PC. Esta estimativa usa o IP público visto pelo serviço Country.is. A rota até o provedor DNS pode ser diferente."), country, (&raw mut cc as *mut u16));
            MessageBoxW(g_mainwin, (&raw mut msg as *mut u16), w!("País de saída"), 64u32);
            wsprintfW((&raw mut msg as *mut u16), w!("Última verificação de saída   ·   %s   ·   Dados de Country.is"), (&raw mut cc as *mut u16));
            say((&raw mut msg as *mut u16), 0i32);
        } else {
            AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
            {
                let mut i: i32 = 0i32;
                while (i < g_stats.saved) {
                    {
                        let mut e: *mut Entry = (&raw mut (*(g_stats.ring).wrapping_offset(logindex((&raw mut g_stats), i) as isize)));
                        if (!(((*e).r.block != 0)) && (same((&raw mut (*e).r.ip as *mut i8), (&raw mut g_lookup.ip as *mut i8)) != 0)) {
                            slice((&raw mut (*e).geo as *mut i8), ((3u64 / 1u64) as i32), (&raw mut g_lookup.out as *mut i8), len((&raw mut g_lookup.out as *mut i8)));
                        }
                    }
                    i += 1;
                }
            }
            ({ let __at = &raw mut g_stats.revision; let __old = *__at; *__at = __old.wrapping_add(1); __old });
            ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
            let mut msg: [u16; 180] = unsafe { core::mem::zeroed::<[u16; 180]>() };
            let mut ip: [u16; 64] = unsafe { core::mem::zeroed::<[u16; 64]>() };
            let mut cc: [u16; 4] = unsafe { core::mem::zeroed::<[u16; 4]>() };
            wide((&raw mut ip as *mut u16), 64i32, (&raw mut g_lookup.ip as *mut i8));
            wide((&raw mut cc as *mut u16), 4i32, (&raw mut g_lookup.out as *mut i8));
            wsprintfW((&raw mut msg as *mut u16), w!("País estimado de %s   ·   %s   ·   Dados de Country.is"), (&raw mut ip as *mut u16), (&raw mut cc as *mut u16));
            say((&raw mut msg as *mut u16), 0i32);
        }
    }
    zero(((&raw mut g_lookup) as *mut u8), 88i32);
}

unsafe fn mark_page() {
    let mut e: Entry = unsafe { core::mem::zeroed::<Entry>() };
    if ((((g_state != ONLINE) || (g_changeDNS.active != 0)) || !((entry_for(selected_row(), (&raw mut e)) != 0))) || (page_slot((&raw mut e.r)) < 0i32)) {
        say(w!("Selecione uma resposta A ou AAAA com o IP da página de bloqueio do Control D ou NextDNS."), 1i32);
        return ;
    }
    let mut ip: [u16; 64] = unsafe { core::mem::zeroed::<[u16; 64]>() };
    let mut msg: [u16; 560] = unsafe { core::mem::zeroed::<[u16; 560]>() };
    wide((&raw mut ip as *mut u16), 64i32, (&raw mut e.r.ip as *mut i8));
    wsprintfW((&raw mut msg as *mut u16), w!("Você confirmou no painel do provedor que %s é o IP da página de bloqueio?\n\nRespostas futuras com esse primeiro IP contarão como prováveis até mudar o DNS ou zerar a sessão. Um IP compartilhado pode gerar falsos positivos. Isso só muda o ranking e a identificação na atividade."), (&raw mut ip as *mut u16));
    if (MessageBoxW(g_mainwin, (&raw mut msg as *mut u16), w!("Brisa DNS"), 292u32) != 6i32) {
        return ;
    }
    let mut cur: Entry = unsafe { core::mem::zeroed::<Entry>() };
    if ((((g_state != ONLINE) || (g_changeDNS.active != 0)) || !((entry_for(selected_row(), (&raw mut cur)) != 0))) || (cur.serial != e.serial)) {
        say(w!("A consulta mudou. Selecione novamente."), 1i32);
        return ;
    }
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    slice((&raw mut g_stats.pageIP[page_slot((&raw mut e.r)) as usize] as *mut i8), ((64u64 / 1u64) as i32), (&raw mut e.r.ip as *mut i8), len((&raw mut e.r.ip as *mut i8)));
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    say(w!("IP marcado para esta sessão. Para remover, use Rankings e Zerar sessão."), 0i32);
}
