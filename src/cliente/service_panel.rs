unsafe fn display_service(mut row: i32) {
    if ((row < 0i32) || (row >= (g_book.count as i32))) {
        row = (-1i32);
    }
    g_editing = row;
    SendMessageW(g_ctrl[SAVEDLIST as usize], 390u32, (row as u64), 0i64);
    let mut empty: Service = Service { preset: (CUSTOM_PRESET as u32), ..unsafe { core::mem::zeroed::<Service>() } };
    let mut s: *mut Service = (if (row < 0i32) { (&raw mut empty) } else { ((&raw mut g_book.rows as *mut Service)).wrapping_offset((row as isize)) });
    sel(SVTEMPLATE, ((*s).preset as i32));
    SetWindowTextW(g_ctrl[SVNAME as usize], (&raw mut (*s).name as *mut u16));
    fill_address(SVURL, (&raw mut (*s).url as *mut u16));
    SetWindowTextW(g_ctrl[SVIPS as usize], (&raw mut (*s).ips as *mut u16));
}

unsafe fn list_services(mut row: i32) {
    SendMessageW(g_ctrl[SAVEDLIST as usize], 388u32, 0u64, 0i64);
    {
        let mut i: u32 = 0u32;
        while (i < g_book.count) {
            SendMessageW(g_ctrl[SAVEDLIST as usize], 384u32, 0u64, ((&raw mut g_book.rows[i as usize].name as *mut u16) as usize as i64));
            i += 1;
        }
    }
    display_service(row);
}

unsafe fn nextdns_name() {
    let mut name: [u16; 33] = utf16::<33>("NextDNS");
    {
        let mut n: i32 = 2i32;
        while (n <= (24i32 + 2i32)) {
            {
                let mut used: i32 = 0i32;
                {
                    let mut i: i32 = 0i32;
                    while (i < (g_book.count as i32)) {
                        if ((i != g_editing) && (same_label((&raw mut name as *mut u16), (&raw mut g_book.rows[i as usize].name as *mut u16)) != 0)) {
                            used = 1i32;
                            break;
                        }
                        i += 1;
                    }
                }
                if !((used != 0)) {
                    break;
                }
                wsprintfW((&raw mut name as *mut u16), w!("NextDNS %d"), n);
            }
            n += 1;
        }
    }
    SetWindowTextW(g_ctrl[SVNAME as usize], (&raw mut name as *mut u16));
}

unsafe fn service_template() {
    let mut k: i32 = current(SVTEMPLATE);
    if ((k < 0i32) || (k >= ((4256u64 / 304u64) as i32))) {
        return ;
    }
    let mut b: [u16; 256] = unsafe { core::mem::zeroed::<[u16; 256]>() };
    wide((&raw mut b as *mut u16), 256i32, (&raw mut g_presets[k as usize].url as *mut i8));
    fill_address(SVURL, (&raw mut b as *mut u16));
    wide((&raw mut b as *mut u16), 256i32, (&raw mut g_presets[k as usize].ips as *mut i8));
    SetWindowTextW(g_ctrl[SVIPS as usize], (&raw mut b as *mut u16));
    update_controls();
    if (k == 9i32) {
        let mut name: [u16; 33] = unsafe { core::mem::zeroed::<[u16; 33]>() };
        GetWindowTextW(g_ctrl[SVNAME as usize], (&raw mut name as *mut u16), 33i32);
        if !((name[0usize] != 0)) {
            nextdns_name();
        }
        fill_address(SVURL, w!(""));
        SetFocus(g_ctrl[SVURL as usize]);
        say(nextdns_help(), 0i32);
    } else {
        if (k == 10i32) {
            say(w!("Substitua SEU-ID pelo identificador do seu perfil antes de salvar."), 0i32);
        } else {
            if (k == CD_OPEN_PRESET) {
                say(w!("Control D p0 não filtra. Use p2 para anúncios e rastreadores ou informe o ID do perfil."), 0i32);
            } else {
                if (k == CD_ADS_PRESET) {
                    let mut name: [u16; 33] = unsafe { core::mem::zeroed::<[u16; 33]>() };
                    GetWindowTextW(g_ctrl[SVNAME as usize], (&raw mut name as *mut u16), 33i32);
                    if !((name[0usize] != 0)) {
                        SetWindowTextW(g_ctrl[SVNAME as usize], w!("Control D p2"));
                    }
                    say(w!("Filtro público de anúncios e rastreadores. Para usar suas regras, escolha ID do perfil."), 0i32);
                } else {
                    if (k == 11i32) {
                        say(w!("DNS sem criptografia só pode ser usado em Compatibilidade ou no proxy local."), 1i32);
                    } else {
                        say(w!("Confira o nome e os dados do serviço antes de salvar."), 0i32);
                    }
                }
            }
        }
    }
}

unsafe fn new_nextdns() {
    if ((g_bookLocked != 0) || (g_changeDNS.active != 0)) {
        return ;
    }
    if (g_book.count >= 24u32) {
        say(w!("Exclua um atalho para incluir um perfil NextDNS."), 1i32);
        return ;
    }
    display_service((-1i32));
    sel(SVTEMPLATE, 9i32);
    goto_page(7i32);
    service_template();
}

unsafe fn copy_active_service() {
    sync_active();
    if (g_activeService >= 0i32) {
        display_service(g_activeService);
    } else {
        if !((getpref() != 0)) {
            device_error(URL);
            return ;
        }
        display_service((-1i32));
        sel(SVTEMPLATE, (g_prefs.idx as i32));
        if (g_prefs.idx == 9u32) {
            nextdns_name();
        }
        fill_address(SVURL, (&raw mut g_prefs.url as *mut u16));
        SetWindowTextW(g_ctrl[SVIPS as usize], (&raw mut g_prefs.ips as *mut u16));
    }
    goto_page(7i32);
    say((if (g_activeService < 0i32) { w!("Dê um nome ao serviço e salve para criar um atalho.") } else { w!("Este serviço já está na lista. Você pode alterar o nome.") }), 0i32);
    SetFocus(g_ctrl[(if (current(SVTEMPLATE) == 9i32) { SVURL } else { SVNAME }) as usize]);
}

unsafe fn service_fields(mut s: *mut Service) -> i32 {
    zero((s as *mut u8), 1912i32);
    (*s).preset = (current(SVTEMPLATE) as u32);
    GetWindowTextW(g_ctrl[SVNAME as usize], (&raw mut (*s).name as *mut u16), 33i32);
    GetWindowTextW(g_ctrl[SVIPS as usize], (&raw mut (*s).ips as *mut u16), 150i32);
    return read_address(SVURL, (&raw mut (*s).url as *mut u16));
}

unsafe fn saved_unchanged() -> i32 {
    if ((g_editing < 0i32) || (g_editing >= (g_book.count as i32))) {
        return 0i32;
    }
    let mut fields: Service = unsafe { core::mem::zeroed::<Service>() };
    if !((service_fields((&raw mut fields)) != 0)) {
        return 0i32;
    }
    let mut s: *mut Service = ((&raw mut g_book.rows as *mut Service)).wrapping_offset((g_editing as isize));
    return ((((weq((&raw mut fields.name as *mut u16), (&raw mut (*s).name as *mut u16)) != 0) && (weq((&raw mut fields.url as *mut u16), (&raw mut (*s).url as *mut u16)) != 0)) && (weq((&raw mut fields.ips as *mut u16), (&raw mut (*s).ips as *mut u16)) != 0)) as i32);
}

unsafe fn change_list(mut removing: i32) {
    if ((g_bookLocked != 0) || (g_changeDNS.active != 0)) {
        return ;
    }
    let mut next: ServiceList = g_book;
    let mut target: i32 = 0i32;
    if (removing != 0) {
        if ((g_editing < 0i32) || (g_editing >= (g_book.count as i32))) {
            return ;
        }
        let mut prompt: [u16; 290] = unsafe { core::mem::zeroed::<[u16; 290]>() };
        wsprintfW((&raw mut prompt as *mut u16), w!("Excluir o atalho “%s”? A seleção atual e a última conexão de login serão mantidas."), (&raw mut g_book.rows[g_editing as usize].name as *mut u16));
        if (MessageBoxW(g_mainwin, (&raw mut prompt as *mut u16), w!("Brisa DNS"), 292u32) != 6i32) {
            return ;
        }
        if !((remove_service((&raw mut next), g_editing) != 0)) {
            return ;
        }
        target = (if (g_editing < ((next.count as i32) - 1i32)) { g_editing } else { ((next.count as i32) - 1i32) });
    } else {
        let mut s: Service = unsafe { core::mem::zeroed::<Service>() };
        let mut e: Endpoint = unsafe { core::mem::zeroed::<Endpoint>() };
        if !((service_fields((&raw mut s)) != 0)) {
            device_error(SVURL);
            return ;
        }
        if (s.preset == 9u32) {
            if !((nextdns_url((&raw mut s.url as *mut u16)) != 0)) {
                say(nextdns_help(), 1i32);
                SetFocus(g_ctrl[SVURL as usize]);
                return ;
            }
            if !((s.ips[0usize] != 0)) {
                wide((&raw mut s.ips as *mut u16), 150i32, (&raw mut g_presets[9usize].ips as *mut i8));
            }
        }
        if !((valid_label((&raw mut s.name as *mut u16)) != 0)) {
            say(w!("Use um nome com até 32 caracteres, sem & nem espaços nas pontas."), 1i32);
            return ;
        }
        if !((service_endpoint((&raw mut s), (&raw mut e)) != 0)) {
            say(w!("Confira endereço, ID e IPs. Use um nome TLS válido ou um IP para udp://."), 1i32);
            return ;
        }
        if ((g_editing < 0i32) && (g_book.count >= 24u32)) {
            say(w!("Limite de 24 serviços. Exclua um atalho para adicionar outro."), 1i32);
            return ;
        }
        if !((place_service((&raw mut next), g_editing, (&raw mut s)) != 0)) {
            say(w!("Este nome ou conjunto de endereço e IPs já está na lista."), 1i32);
            return ;
        }
    }
    if !((store_book((&raw mut next)) != 0)) {
        say(w!("Não foi possível gravar a lista. Os atalhos anteriores foram mantidos."), 1i32);
        return ;
    }
    g_quickOffset = 0i32;
    list_services(target);
    update_controls();
    say((if (removing != 0) { w!("Atalho removido. A conexão foi mantida.") } else { w!("Salvo no primeiro atalho. Clique em Usar agora para torná-lo principal.") }), 0i32);
}

unsafe fn setup_services(mut hasPrefs: i32) {
    init_book(hasPrefs);
    btn(MYDNS, 8i32, w!("Meus DNS"), 14i32, 157i32, 176i32, 43i32);
    {
        let mut i: i32 = 0i32;
        while (i < 4i32) {
            btn((QUICK1 + i), 0i32, w!(""), (236i32 + (193i32 * i)), 362i32, 181i32, 65i32);
            i += 1;
        }
    }
    btn(MOREQUICK, 0i32, w!("Mais serviços"), 1009i32, 372i32, 39i32, 45i32);
    btn(SVFROM, 1i32, w!("Salvar em Meus DNS"), 760i32, 146i32, 262i32, 39i32);
    btn(SVNEXT, 7i32, w!("+ NextDNS"), 521i32, 22i32, 138i32, 39i32);
    btn(SVNEW, 7i32, w!("+ Novo DNS"), 671i32, 22i32, 147i32, 39i32);
    create_control(SAVEDLIST, 7i32, w!("LISTBOX"), w!(""), 2097409u32, 257i32, 162i32, 220i32, 398i32, 2i32);
    edit(SVNAME, 7i32, w!(""), 548i32, 145i32, 462i32, 24i32, 32i32, 0i32);
    combo(SVTEMPLATE, 7i32, 536i32, 224i32, 486i32);
    {
        let mut k: i32 = 0i32;
        while (k < ((4256u64 / 304u64) as i32)) {
            {
                let mut name: [u16; 96] = unsafe { core::mem::zeroed::<[u16; 96]>() };
                wide((&raw mut name as *mut u16), 96i32, (&raw mut g_presets[k as usize].name as *mut i8));
                add(SVTEMPLATE, (&raw mut name as *mut u16));
            }
            k += 1;
        }
    }
    edit(SVURL, 7i32, w!(""), 548i32, 315i32, 462i32, 24i32, 769i32, 0i32);
    edit(SVIPS, 7i32, w!(""), 548i32, 400i32, 462i32, 24i32, 149i32, 0i32);
    edit(SVDEVICE, 7i32, w!(""), 548i32, 494i32, 264i32, 24i32, (512i32 - 1i32), 0i32);
    btn(SVPCNAME, 7i32, w!("Usar nome do PC"), 837i32, 486i32, 185i32, 39i32);
    btn(SVCLEARPC, 7i32, w!("Limpar"), 934i32, 446i32, 88i32, 30i32);
    btn(SVDELETE, 7i32, w!("Excluir"), 257i32, 590i32, 220i32, 41i32);
    btn(SVSAVE, 7i32, w!("Salvar"), 536i32, 590i32, 229i32, 41i32);
    btn(SVUSE, 7i32, w!("Usar agora"), 778i32, 590i32, 244i32, 41i32);
    sync_active();
    list_services((if (g_activeService >= 0i32) { g_activeService } else { (if (g_book.count != 0) { 0i32 } else { (-1i32) }) }));
    if (g_activeService >= 0i32) {
        g_quickOffset = ((g_activeService / 4i32) * 4i32);
    }
}

unsafe fn panel_services(mut dc: *mut u8) {
    let mut title: [u16; 75] = unsafe { core::mem::zeroed::<[u16; 75]>() };
    wsprintfW((&raw mut title as *mut u16), w!("Serviços    %u / 24"), g_book.count);
    card(dc, 236i32, 84i32, 262i32, 572i32);
    card(dc, 514i32, 84i32, 534i32, 572i32);
    label(dc, rect(258i32, 106i32, 221i32, 33i32), 3i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (&raw mut title as *mut u16), 0i32);
    fillbox(dc, rect(257i32, 148i32, 220i32, 1i32), ((if (g_options.dark != 0) { ((((2768201i32 & 255i32) << 16i32) | (2768201i32 & 65280i32)) | ((2768201i32 >> 16i32) & 255i32)) } else { ((((14476776i32 & 255i32) << 16i32) | (14476776i32 & 65280i32)) | ((14476776i32 >> 16i32) & 255i32)) }) as u32));
    label(dc, rect(536i32, 105i32, 486i32, 26i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), w!("Nome do atalho"), 0i32);
    field(dc, 536i32, 137i32, 486i32);
    label(dc, rect(536i32, 191i32, 486i32, 26i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), w!("Modelo de serviço"), 0i32);
    let mut next: i32 = address_mode(SVURL);
    label(dc, rect(536i32, 275i32, 486i32, 26i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (if (next != 0) { w!("ID do NextDNS   ·   6 caracteres ou URL DoH") } else { w!("Endereço do DNS") }), 0i32);
    field(dc, 536i32, 307i32, 486i32);
    label(dc, rect(536i32, 360i32, 486i32, 26i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), w!("IPs do servidor   ·   separados por espaço"), 0i32);
    field(dc, 536i32, 392i32, 486i32);
    if (next != 0) {
        label(dc, rect(536i32, 448i32, 393i32, 26i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), w!("Nome enviado ao NextDNS   ·   opcional"), 0i32);
        field(dc, 536i32, 486i32, 289i32);
    } else {
        label(dc, rect(536i32, 468i32, 486i32, 26i32), 1i32, ((if (g_options.dark != 0) { ((((15791863i32 & 255i32) << 16i32) | (15791863i32 & 65280i32)) | ((15791863i32 >> 16i32) & 255i32)) } else { ((((1060408i32 & 255i32) << 16i32) | (1060408i32 & 65280i32)) | ((1060408i32 >> 16i32) & 255i32)) }) as u32), (if (g_editing < 0i32) { w!("Salvar cria um atalho na tela de conexão.") } else { w!("Salvar move o atalho para o início da lista.") }), 0i32);
        label(dc, rect(536i32, 498i32, 486i32, 26i32), 7i32, ((if (g_options.dark != 0) { ((((10993095i32 & 255i32) << 16i32) | (10993095i32 & 65280i32)) | ((10993095i32 >> 16i32) & 255i32)) } else { ((((5400948i32 & 255i32) << 16i32) | (5400948i32 & 65280i32)) | ((5400948i32 >> 16i32) & 255i32)) }) as u32), w!("Regras e proteção são compartilhadas por todos os serviços."), 0i32);
    }
    fillbox(dc, rect(536i32, 564i32, 486i32, 1i32), ((if (g_options.dark != 0) { ((((2768201i32 & 255i32) << 16i32) | (2768201i32 & 65280i32)) | ((2768201i32 >> 16i32) & 255i32)) } else { ((((14476776i32 & 255i32) << 16i32) | (14476776i32 & 65280i32)) | ((14476776i32 >> 16i32) & 255i32)) }) as u32));
}
