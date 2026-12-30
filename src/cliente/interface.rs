unsafe fn mode_label() -> *mut u16 {
    return (if (g_options.mode == (GAME_SINGLE as u32)) { w!("Jogos · Uma placa") } else { (if (g_options.mode == (GAME_PAIR as u32)) { w!("Jogos · Compatível") } else { (if (g_options.mode == (VPN_SPLIT as u32)) { w!("Jogos · X-VPN") } else { (if (g_options.mode == (VPN_FULL as u32)) { w!("X-VPN") } else { (if (g_options.mode != 0) { w!("Exclusivo") } else { w!("Compatibilidade") }) }) }) }) });
}

unsafe fn nav_page(mut id: i32) -> i32 {
    if ((id >= HOME) && (id <= LOG)) {
        return (id - 1i32);
    }
    return (if (id == MYDNS) { 7i32 } else { (if (id == SETTINGS) { 5i32 } else { (if (id == RANK) { 4i32 } else { (if (id == SECURITY) { 6i32 } else { (-1i32) }) }) }) });
}

unsafe fn quick_button(mut d: *mut Draw, mut text_arg: *mut u16, mut hover: i32, mut dis: i32) {
    let mut dc: *mut u8 = (*d).dc;
    let mut r: Rect = (*d).r;
    let mut k: i32 = ((((*d).id as i32) - QUICK1) + g_quickOffset);
    let mut selected: i32 = ((k == g_activeService) as i32);
    let mut c: u32 = ((if (selected != 0) { cor_soft() } else { (if (hover != 0) { cor_hover() } else { cor_paper() }) }) as u32);
    fillbox(dc, r, (cor_bg() as u32));
    shape(dc, r, 24i32, c, ((if (selected != 0) { cor_green() } else { (if (hover != 0) { cor_field() } else { cor_line() }) }) as u32));
    if ((k < 0i32) || (k >= (g_book.count as i32))) {
        return ;
    }
    let mut p: i32 = (g_book.rows[k as usize].preset as i32);
    let mut cloud: i32 = (((p == 0i32) || (p == 5i32)) as i32);
    let mut guarded: i32 = (((p == 1i32) || (p == 6i32)) as i32);
    let mut glyph: i32 = (if (cloud != 0) { IC_CLOUD } else { (if (guarded != 0) { IC_SHIELD } else { (if (p == 9i32) { IC_LAYERS } else { (if (((p == 10i32) || (p == 4i32)) || (p == 13i32)) { IC_TUNE } else { IC_GLOBE }) }) }) });
    let mut ink: u32 = ((if (cloud != 0) { cor_gold() } else { (if (guarded != 0) { cor_green() } else { (if ((p == 2i32) || (p == 7i32)) { cor_lav() } else { cor_blue() }) }) }) as u32);
    let mut bg: u32 = ((if (cloud != 0) { cor_goldbg() } else { (if (guarded != 0) { cor_soft() } else { (if ((p == 2i32) || (p == 7i32)) { cor_lavbg() } else { cor_bluebg() }) }) }) as u32);
    if ((dis != 0) && !((selected != 0))) {
        ink = (cor_muted() as u32);
        bg = (cor_bg() as u32);
    }
    if (selected != 0) {
        ink = (cor_green() as u32);
        bg = (cor_paper() as u32);
    }
    let mut cy: i32 = (r.b / 2i32);
    shape(dc, Rect { l: px(12i32), t: (cy - px(17i32)), r: px(46i32), b: (cy + px(17i32)) }, 18i32, bg, bg);
    draw_glyph(dc, glyph, px(19i32), (cy - px(10i32)), px(20i32), ink, bg);
    if (selected != 0) {
        let mut x: i32 = (r.r - px(22i32));
        shape(dc, Rect { l: (x - px(9i32)), t: (cy - px(9i32)), r: (x + px(9i32)), b: (cy + px(9i32)) }, (-1i32), (colorref(0x7867) as u32), (colorref(0x7867) as u32));
        draw_glyph(dc, IC_CHECK, (x - px(6i32)), (cy - px(6i32)), px(12i32), (colorref(0xffffff) as u32), (colorref(0x7867) as u32));
    }
    r.l = px(55i32);
    r.r -= px((if (selected != 0) { 35i32 } else { 9i32 }));
    label(dc, r, 1i32, ((if (selected != 0) { cor_green() } else { (if (dis != 0) { cor_sub() } else { cor_ink() }) }) as u32), text_arg, 0i32);
}

unsafe fn draw_button(mut di: *mut Draw) {
    let mut dc: *mut u8 = (*di).dc;
    let mut r: Rect = (*di).r;
    let mut id: i32 = ((*di).id as i32);
    let mut s: [u16; 100] = unsafe { core::mem::zeroed::<[u16; 100]>() };
    GetWindowTextW((*di).win, (&raw mut s as *mut u16), 100i32);
    let mut down: i32 = (((*di).state & 1u32) as i32);
    let mut dis: i32 = (((*di).state & 4u32) as i32);
    let mut hover: i32 = ((!((dis != 0)) && ((g_hot[id as usize] != 0) || (down != 0))) as i32);
    let mut tab: i32 = nav_page(id);
    let mut cy: i32 = (r.b / 2i32);
    if (tab >= 0i32) {
        let mut icons: [i32; 8] = [IC_HOME, IC_SERVER, IC_RULES, IC_PULSE, IC_CHART, IC_SETTINGS, IC_SHIELD, IC_GRID];
        let mut active: i32 = ((tab == g_page) as i32);
        let mut bg: u32 = ((if (active != 0) { cor_soft() } else { (if (hover != 0) { cor_hover() } else { cor_nav() }) }) as u32);
        let mut ink: u32 = ((if (dis != 0) { cor_muted() } else { (if (active != 0) { cor_green() } else { (if (hover != 0) { cor_ink() } else { cor_sub() }) }) }) as u32);
        fillbox(dc, r, (cor_nav() as u32));
        if ((active != 0) || (hover != 0)) {
            shape(dc, r, 20i32, bg, bg);
        }
        draw_glyph(dc, icons[tab as usize], px(14i32), (cy - px(10i32)), px(20i32), ink, bg);
        r.l = px(47i32);
        label(dc, r, 1i32, ink, (&raw mut s as *mut u16), 0i32);
    } else {
        if ((id >= QUICK1) && (id <= QUICK4)) {
            quick_button(di, (&raw mut s as *mut u16), hover, dis);
        } else {
            if ((id == MODE_LINK) || (id == BOOK_LINK)) {
                let mut isMode: i32 = ((id == MODE_LINK) as i32);
                let mut base: u32 = ((if (isMode != 0) { cor_paper() } else { cor_bg() }) as u32);
                let mut bg: u32 = (if (hover != 0) { (cor_soft() as u32) } else { base });
                let mut fg: u32 = ((if (dis != 0) { cor_muted() } else { (if (isMode != 0) { cor_ink() } else { cor_green() }) }) as u32);
                fillbox(dc, r, base);
                if (hover != 0) {
                    shape(dc, r, 16i32, bg, bg);
                }
                if (isMode != 0) {
                    draw_glyph(dc, IC_SHIELD, px(4i32), (cy - px(10i32)), px(20i32), ((if (dis != 0) { cor_muted() } else { cor_green() }) as u32), bg);
                }
                draw_glyph(dc, IC_ARROW, (r.r - px(19i32)), (cy - px(7i32)), px(14i32), ((if (dis != 0) { cor_muted() } else { cor_green() }) as u32), bg);
                r.l += px((if (isMode != 0) { 33i32 } else { 2i32 }));
                r.r -= px(24i32);
                label(dc, r, 1i32, fg, (if (isMode != 0) { mode_label() } else { (&raw mut s as *mut u16) }), (if (isMode != 0) { 0i32 } else { 2i32 }));
            } else {
                if (((((id == STARTUP) && ((g_loginEnabled != 0) || !((g_loginMoved != 0)))) || (id == ALERTS)) || (id == BACKGROUND)) || (id == RESUME)) {
                    let mut on: i32 = ((if (id == STARTUP) { (g_loginEnabled as u32) } else { (if (id == ALERTS) { g_trayPrefs.alerts } else { (if (id == BACKGROUND) { g_trayPrefs.background } else { g_choices.resume }) }) }) as i32);
                    let mut base: u32 = ((if (hover != 0) { cor_hover() } else { cor_paper() }) as u32);
                    fillbox(dc, r, (cor_paper() as u32));
                    if (hover != 0) {
                        shape(dc, r, 18i32, base, base);
                    }
                    let mut track: u32 = ((if (dis != 0) { cor_field() } else { (if (on != 0) { colorref(0x7867) } else { cor_muted() }) }) as u32);
                    let mut x: i32 = (r.r - px(57i32));
                    shape(dc, Rect { l: x, t: (cy - px(12i32)), r: (x + px(46i32)), b: (cy + px(12i32)) }, 26i32, track, track);
                    x += px((if (on != 0) { 34i32 } else { 12i32 }));
                    shape(dc, Rect { l: (x - px(9i32)), t: (cy - px(9i32)), r: (x + px(9i32)), b: (cy + px(9i32)) }, (-1i32), (colorref(0xffffff) as u32), (colorref(0xffffff) as u32));
                    r.r -= px(70i32);
                    label(dc, r, 7i32, ((if ((on != 0) && !((dis != 0))) { cor_green() } else { cor_sub() }) as u32), (if (on != 0) { w!("Ativado") } else { w!("Desativado") }), 2i32);
                } else {
                    let mut hero: i32 = (((id == CONNECT) || (id == CHOOSE)) as i32);
                    let mut primary: i32 = ((((((((id == SAVE) || (id == SAVERULES)) || (id == TEST)) || (id == DIAG)) || (id == SVUSE)) || (id == GAME_PREP)) || (id == TRY_LOGIN)) as i32);
                    let mut top: i32 = ((((((((((id == GAME_IPV4) || (id == SAVE)) || (id == SAVERULES)) || (id == RANK_RESET)) || (id == SVNEW)) || (id == SVNEXT)) || (id == THEME)) || (id == FULL)) || (id == MOREQUICK)) as i32);
                    let mut on: i32 = (((((((id == GAME_IPV4) && (game_ipv4() != 0)) || (((id == EDGE_DNS) && (g_edgeEnabled != 0)) && (has_filters((g_options.mode as i32)) != 0))) || ((id == CACHEBTN) && (g_options.cache != 0))) || ((id == RECORD) && (g_stats.record != 0))) || ((id == AUTO_OPEN) && (g_reconnectOpen != 0))) as i32);
                    let mut icon: i32 = (if (id == FULL) { (if (g_full != 0) { IC_SHRINK } else { IC_FULL }) } else { (if (id == REFRESH) { IC_REFRESH } else { (if (id == MOREQUICK) { IC_ARROW } else { (if (id == THEME) { (if (g_options.dark != 0) { IC_SUN } else { IC_MOON }) } else { (if (id == RECOVER) { IC_RESTORE } else { (if (id == CONNECT) { (if ((g_loginPending != 0) && (g_state == IDLE)) { IC_CANCEL } else { (if (can_resume() != 0) { IC_RESTORE } else { IC_HOME }) }) } else { (-1i32) }) }) }) }) }) });
                    let mut base: u32 = ((if (hero != 0) { cor_hero() } else { (if (id == RECOVER) { cor_nav() } else { (if (top != 0) { cor_bg() } else { cor_paper() }) }) }) as u32);
                    let mut color: u32 = ((if (hover != 0) { cor_hover() } else { cor_paper() }) as u32);
                    let mut edge: u32 = ((if (hover != 0) { cor_muted() } else { cor_line() }) as u32);
                    let mut fg: u32 = (cor_ink() as u32);
                    if (primary != 0) {
                        ({ let __slot = &raw mut color; *__slot = ({ let __slot = &raw mut edge; *__slot = ((if (hover != 0) { colorref(0x695e) } else { colorref(0x7867) }) as u32); *__slot }); *__slot });
                        fg = (colorref(0xffffff) as u32);
                    }
                    if ((on != 0) || (id == SVNEXT)) {
                        color = (if (hover != 0) { blend((cor_soft() as u32), (cor_green() as u32), 32i32) } else { (cor_soft() as u32) });
                        edge = color;
                        fg = (cor_green() as u32);
                    }
                    if ((id == SVDELETE) || ((id == RECOVER) && (g_state == NEEDS_RESTORE))) {
                        fg = (cor_red() as u32);
                        ({ let __slot = &raw mut edge; *__slot = ({ let __slot = &raw mut color; *__slot = (if (hover != 0) { blend((cor_danger() as u32), (cor_red() as u32), 28i32) } else { (cor_danger() as u32) }); *__slot }); *__slot });
                    }
                    if (id == CONNECT) {
                        ({ let __slot = &raw mut color; *__slot = ({ let __slot = &raw mut edge; *__slot = ((if (hover != 0) { colorref(0xb0ffe0) } else { colorref(0x83f3cd) }) as u32); *__slot }); *__slot });
                        fg = (colorref(0x92f31) as u32);
                    }
                    if (id == CHOOSE) {
                        color = ((if (hover != 0) { colorref(0x325961) } else { cor_hero() }) as u32);
                        edge = (colorref(0x639195) as u32);
                        fg = (colorref(0xffffff) as u32);
                    }
                    if (dis != 0) {
                        ({ let __slot = &raw mut color; *__slot = ({ let __slot = &raw mut edge; *__slot = (if (hero != 0) { blend((cor_hero() as u32), (colorref(0xffffff) as u32), 25i32) } else { (cor_bg() as u32) }); *__slot }); *__slot });
                        fg = ((if (hero != 0) { colorref(0xa5c4c7) } else { cor_muted() }) as u32);
                    }
                    if ((down != 0) && !((dis != 0))) {
                        ({ let __slot = &raw mut color; *__slot = ({ let __slot = &raw mut edge; *__slot = blend(color, fg, 42i32); *__slot }); *__slot });
                    }
                    fillbox(dc, r, base);
                    shape(dc, r, (if (hero != 0) { 24i32 } else { 18i32 }), color, edge);
                    let mut single: i32 = ((((id == FULL) || (id == REFRESH)) || (id == MOREQUICK)) as i32);
                    if (icon >= 0i32) {
                        let mut x: i32 = (if (single != 0) { ((r.r - px(18i32)) / 2i32) } else { px((if (id == CONNECT) { (if (g_state == ONLINE) { 16i32 } else { 24i32 }) } else { 14i32 })) });
                        draw_glyph(dc, icon, x, (cy - px(9i32)), px(18i32), fg, color);
                        r.l += px((if (id == CONNECT) { 24i32 } else { 28i32 }));
                    }
                    if !((single != 0)) {
                        label(dc, r, (if (id == CONNECT) { 9i32 } else { 1i32 }), fg, (&raw mut s as *mut u16), 1i32);
                    }
                }
            }
        }
    }
    if (((*di).state & 16u32) != 0) {
        r = (*di).r;
        r.l += 3i32;
        r.t += 3i32;
        r.r -= 3i32;
        r.b -= 3i32;
        DrawFocusRect(dc, (&raw mut r));
    }
}

unsafe fn shell(mut dc: *mut u8) {
    let mut area: Rect = unsafe { core::mem::zeroed::<Rect>() };
    GetClientRect(g_mainwin, (&raw mut area));
    fillbox(dc, area, (cor_bg() as u32));
    area.r = (g_ox + px(204i32));
    fillbox(dc, area, (cor_nav() as u32));
    area.l = (area.r - 1i32);
    fillbox(dc, area, (cor_line() as u32));
    shape(dc, rect(24i32, 22i32, 40i32, 40i32), 24i32, (colorref(0x8273) as u32), (colorref(0x8273) as u32));
    symbol(dc, IC_WIND, 31i32, 29i32, 26i32, (colorref(0xffffff) as u32), (colorref(0x8273) as u32));
    label(dc, rect(75i32, 19i32, 64i32, 42i32), 4i32, (cor_ink() as u32), w!("Brisa"), 0i32);
    label(dc, rect(139i32, 25i32, 52i32, 36i32), 9i32, (cor_green() as u32), w!("DNS"), 0i32);
    label(dc, rect(28i32, 81i32, 162i32, 21i32), 0i32, (cor_muted() as u32), w!("REDE"), 0i32);
    label(dc, rect(28i32, 309i32, 165i32, 21i32), 0i32, (cor_muted() as u32), w!("MONITORAMENTO"), 0i32);
    label(dc, rect(28i32, 443i32, 165i32, 21i32), 0i32, (cor_muted() as u32), w!("SISTEMA"), 0i32);
    fillbox(dc, rect(24i32, 585i32, 156i32, 1i32), (cor_line() as u32));
    label(dc, rect(28i32, 676i32, 166i32, 31i32), 10i32, (cor_sub() as u32), w!("v0.23.0   ·   Beta"), 0i32);
    let mut titles: [*mut u16; 8] = [w!("Conexão"), w!("Servidores"), w!("Regras por domínio"), w!("Atividade"), w!("Rankings"), w!("Opções"), w!("Proteção"), w!("Meus DNS")];
    label(dc, rect(236i32, 15i32, 396i32, 48i32), 5i32, (cor_ink() as u32), titles[g_page as usize], 0i32);
    if ((g_page != 0) && (g_page != 7i32)) {
        let mut status: i32 = session_view();
        let mut color: u32 = ((if ((status == TS_ON) || (status == TS_LOCAL)) { cor_green() } else { (if ((status == TS_REPAIR) || (status == TS_PAUSE)) { cor_red() } else { cor_sub() }) }) as u32);
        label(dc, rect(237i32, 54i32, 398i32, 21i32), 10i32, color, tray_caption(status), 0i32);
    }
}

unsafe fn status_line(mut dc: *mut u8) {
    fillbox(dc, rect(236i32, 673i32, 812i32, 1i32), (cor_line() as u32));
    symbol(dc, (if (g_errorText != 0) { IC_ALERT } else { IC_INFO }), 237i32, 689i32, 17i32, ((if (g_errorText != 0) { cor_red() } else { cor_muted() }) as u32), (cor_bg() as u32));
    let mut bounds: Rect = rect(264i32, 679i32, 783i32, 37i32);
    let mut prev: *mut u8 = SelectObject(dc, g_font[7usize]);
    SetBkMode(dc, 1i32);
    SetTextColor(dc, ((if (g_errorText != 0) { cor_red() } else { cor_sub() }) as u32));
    let mut measured: Rect = bounds;
    let mut h: i32 = DrawTextW(dc, (&raw mut g_note as *mut u16), (-1i32), (&raw mut measured), (((1024i32 | 16i32) | 2048i32) as u32));
    if ((h > 0i32) && (h < (bounds.b - bounds.t))) {
        bounds.t += (((bounds.b - bounds.t) - h) / 2i32);
    }
    DrawTextW(dc, (&raw mut g_note as *mut u16), (-1i32), (&raw mut bounds), (((16i32 | 2048i32) | 32768i32) as u32));
    SelectObject(dc, prev);
}

unsafe fn panel_metrics(mut dc: *mut u8) {
    let mut s: [u16; 32] = unsafe { core::mem::zeroed::<[u16; 32]>() };
    card(dc, 236i32, 562i32, 812i32, 94i32);
    let mut counts: [u32; 4] = unsafe { core::mem::zeroed::<[u32; 4]>() };
    AcquireSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    counts[0usize] = g_stats.count;
    counts[1usize] = g_stats.blocked;
    counts[2usize] = g_stats.failed;
    counts[3usize] = g_stats.hits;
    ReleaseSRWLockExclusive(((&raw mut g_statslock) as *mut u8));
    let mut icons: [i32; 4] = [IC_PULSE, IC_SHIELD, IC_ALERT, IC_BOLT];
    let mut labels: [*mut u16; 4] = [w!("Consultas"), w!("Bloq. e prováveis"), w!("Falhas"), w!("Via cache")];
    let mut ink: [u32; 4] = [(cor_blue() as u32), (cor_green() as u32), (cor_red() as u32), (cor_lav() as u32)];
    let mut bg: [u32; 4] = [(cor_bluebg() as u32), (cor_soft() as u32), (cor_danger() as u32), (cor_lavbg() as u32)];
    {
        let mut i: i32 = 0i32;
        while (i < 4i32) {
            {
                let mut x: i32 = (236i32 + (i * 203i32));
                if (i != 0) {
                    fillbox(dc, rect(x, 586i32, 1i32, 46i32), (cor_line() as u32));
                }
                badge(dc, (x + 20i32), 590i32, icons[i as usize], ink[i as usize], bg[i as usize]);
                label(dc, rect((x + 70i32), 574i32, 129i32, 26i32), 7i32, (cor_sub() as u32), labels[i as usize], 0i32);
                wsprintfW((&raw mut s as *mut u16), w!("%u"), counts[i as usize]);
                label(dc, rect((x + 70i32), 598i32, 129i32, 40i32), (if (counts[i as usize] > 9999999u32) { 3i32 } else { 4i32 }), (cor_ink() as u32), (&raw mut s as *mut u16), 0i32);
            }
            i += 1;
        }
    }
}

unsafe fn panel_home(mut dc: *mut u8) {
    landscape(dc);
    let mut phase: i32 = session_view();
    let mut tone: u32 = ((if ((phase == TS_REPAIR) || (phase == TS_PAUSE)) { colorref(0xffb5a2) } else { (if ((phase == TS_ON) || (phase == TS_LOCAL)) { colorref(0x83f3cd) } else { (if (phase == TS_WAIT) { colorref(0xffd292) } else { colorref(0xe4eff0) }) }) }) as u32);
    shape(dc, rect(267i32, 114i32, 10i32, 10i32), (-1i32), tone, tone);
    label(dc, rect(287i32, 105i32, 339i32, 28i32), 1i32, tone, (if (g_changeDNS.active != 0) { w!("Testando novo DNS") } else { tray_caption(phase) }), 0i32);
    let mut idx: i32 = current(PROFILE);
    let mut title: *mut u16 = (if (g_activeService >= 0i32) { (&raw mut g_book.rows[g_activeService as usize].name as *mut u16) } else { (if (g_state == ONLINE) { public_provider() } else { (if (idx == 9i32) { w!("NextDNS") } else { (if ((idx == 10i32) || (idx == 13i32)) { w!("Control D") } else { w!("DNS personalizado") }) }) }) });
    label(dc, rect(264i32, 134i32, 371i32, 49i32), 8i32, (colorref(0xffffff) as u32), title, 0i32);
    let mut url: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    let mut info: [u16; 200] = unsafe { core::mem::zeroed::<[u16; 200]>() };
    GetWindowTextW(g_ctrl[URL as usize], (&raw mut url as *mut u16), ((1540u64 / 2u64) as i32));
    let mut proto: i32 = (if (g_state == ONLINE) { g_engine.plan.primary.proto } else { (if ((contains_ci((&raw mut url as *mut u16), cstr!("https://")) != 0) || (idx == 9i32)) { DOH } else { (if (contains_ci((&raw mut url as *mut u16), cstr!("tls://")) != 0) { DOT } else { (if (contains_ci((&raw mut url as *mut u16), cstr!("udp://")) != 0) { PLAIN } else { 0i32 }) }) }) });
    let mut desc: *mut u16 = (if (proto == DOH) { w!("DNS sobre HTTPS") } else { (if (proto == DOT) { w!("DNS sobre TLS") } else { (if (proto == PLAIN) { w!("DNS sem criptografia") } else { w!("Configure o servidor") }) }) });
    if ((g_state == ONLINE) && (g_latency >= 0i32)) {
        wsprintfW((&raw mut info as *mut u16), w!("%s    ·    %d ms no teste"), desc, g_latency);
    } else {
        wcopy((&raw mut info as *mut u16), ((400u64 / 2u64) as i32), desc);
    }
    label(dc, rect(267i32, 184i32, 355i32, 26i32), 2i32, (colorref(0xd1e8e9) as u32), (&raw mut info as *mut u16), 0i32);
    label(dc, rect(236i32, 316i32, 200i32, 35i32), 3i32, (cor_ink() as u32), w!("Troca rápida"), 0i32);
    let mut s: [u16; 120] = unsafe { core::mem::zeroed::<[u16; 120]>() };
    if (g_book.count > 4u32) {
        wsprintfW((&raw mut s as *mut u16), w!("%d / %d"), (1i32 + (g_quickOffset / 4i32)), (((g_book.count + 4u32) - 1u32) / 4u32));
        label(dc, rect(371i32, 318i32, 100i32, 32i32), 7i32, (cor_sub() as u32), (&raw mut s as *mut u16), 0i32);
    }
    if !((g_book.count != 0)) {
        label(dc, rect(237i32, 363i32, 719i32, 59i32), 2i32, (cor_sub() as u32), w!("Adicione um serviço em Meus DNS para criar o primeiro atalho."), 0i32);
    }
    card(dc, 236i32, 447i32, 812i32, 96i32);
    label(dc, rect(257i32, 456i32, (if (g_options.mode == (GAME_SINGLE as u32)) { 514i32 } else { 248i32 }), 26i32), 10i32, (cor_sub() as u32), (if (g_options.mode == (GAME_SINGLE as u32)) { w!("Wi-Fi ou Ethernet   ·   Túnel da VPN não verificado") } else { (if (two_links((g_options.mode as i32)) != 0) { w!("Adaptador da X-VPN") } else { w!("Adaptador de rede") }) }), 0i32);
    if (two_links((g_options.mode as i32)) != 0) {
        label(dc, rect(519i32, 456i32, 261i32, 26i32), 10i32, (cor_sub() as u32), w!("Rede direta do jogo"), 0i32);
    }
    fillbox(dc, rect(831i32, 466i32, 1i32, 57i32), (cor_line() as u32));
    label(dc, rect(849i32, 456i32, 181i32, 26i32), 10i32, (cor_sub() as u32), w!("Modo de proteção"), 0i32);
    panel_metrics(dc);
}

unsafe fn panel_servers(mut dc: *mut u8) {
    card(dc, 236i32, 84i32, 812i32, 367i32);
    label(dc, rect(262i32, 104i32, 481i32, 33i32), 3i32, (cor_ink() as u32), w!("Servidor principal"), 0i32);
    label(dc, rect(262i32, 194i32, 750i32, 28i32), 1i32, (cor_ink() as u32), (if (current(PROFILE) == 9i32) { w!("ID do NextDNS   ·   6 caracteres ou endereço HTTPS completo") } else { w!("Endereço do servidor   ·   https://, tls:// ou udp://") }), 0i32);
    field(dc, 262i32, 224i32, 760i32);
    label(dc, rect(262i32, 272i32, 760i32, 28i32), 1i32, (cor_ink() as u32), w!("IPs do servidor TLS   ·   separe o principal e o reserva com um espaço"), 0i32);
    field(dc, 262i32, 302i32, 760i32);
    if (address_mode(URL) != 0) {
        label(dc, rect(262i32, 350i32, 737i32, 27i32), 1i32, (cor_ink() as u32), w!("Nome do dispositivo enviado ao NextDNS   ·   opcional"), 0i32);
        field(dc, 262i32, 380i32, 431i32);
    } else {
        badge(dc, 262i32, 374i32, IC_GRID, (cor_green() as u32), (cor_soft() as u32));
        label(dc, rect(316i32, 366i32, 691i32, 27i32), 1i32, (cor_ink() as u32), w!("Quer alternar entre servidores?"), 0i32);
        label(dc, rect(316i32, 394i32, 702i32, 25i32), 7i32, (cor_sub() as u32), w!("Clique em Salvar em Meus DNS para criar um atalho de troca rápida."), 0i32);
    }
    card(dc, 236i32, 471i32, 812i32, 185i32);
    label(dc, rect(262i32, 490i32, 646i32, 33i32), 3i32, (cor_ink() as u32), w!("Consulta de teste"), 0i32);
    field(dc, 262i32, 541i32, 408i32);
    label(dc, rect(262i32, 598i32, 760i32, 34i32), 1i32, ((if !(((*(&raw mut g_testText as *mut u16)) != 0)) { cor_sub() } else { (if (g_latency == (-2i32)) { cor_red() } else { cor_green() }) }) as u32), (if (((*(&raw mut g_testText as *mut u16)) as i32) != 0) { (&raw mut g_testText as *mut u16) } else { w!("O teste usa suas regras e mantém a configuração de rede.") }), 0i32);
}

unsafe fn panel_rules(mut dc: *mut u8) {
    card(dc, 236i32, 84i32, 812i32, 572i32);
    label(dc, rect(262i32, 102i32, 754i32, 35i32), 3i32, (cor_ink() as u32), w!("Uma regra por linha"), 0i32);
    label(dc, rect(262i32, 141i32, 750i32, 26i32), 2i32, (cor_sub() as u32), w!("A primeira regra vale. Use + para permitir, - para bloquear e *. para subdomínios."), 0i32);
    shape(dc, rect(262i32, 177i32, 760i32, 43i32), 18i32, (cor_soft() as u32), (cor_soft() as u32));
    label(dc, rect(278i32, 181i32, 728i32, 35i32), 6i32, (cor_green() as u32), w!("+ loja.exemplo.com      - exemplo.com      quad9 *.empresa.com"), 0i32);
    shape(dc, rect(262i32, 239i32, 760i32, 321i32), 18i32, (cor_paper() as u32), (cor_field() as u32));
    label(dc, rect(457i32, 580i32, 565i32, 28i32), 1i32, (cor_ink() as u32), w!("Salve as regras junto com o servidor."), 0i32);
    label(dc, rect(457i32, 609i32, 556i32, 26i32), 7i32, (cor_sub() as u32), (if (g_options.mode != 0) { w!("As regras de redirecionamento usam o DNS principal neste modo.") } else { w!("Destinos incluem adguard, cloudflare, controld e google.") }), 0i32);
}

unsafe fn panel_activity(mut dc: *mut u8) {
    card(dc, 236i32, 84i32, 812i32, 572i32);
    label(dc, rect(590i32, 109i32, 81i32, 37i32), 1i32, (cor_sub() as u32), w!("Limite"), 0i32);
    let mut count: [u16; 220] = unsafe { core::mem::zeroed::<[u16; 220]>() };
    wsprintfW((&raw mut count as *mut u16), w!("%d consultas    ·    Ref. indica o país da empresa. Selecione uma linha para ver detalhes."), g_displayed);
    label(dc, rect(261i32, 159i32, 754i32, 34i32), 7i32, (cor_sub() as u32), (&raw mut count as *mut u16), 0i32);
    fillbox(dc, rect(260i32, 199i32, 764i32, 1i32), (cor_line() as u32));
}

unsafe fn panel_security(mut dc: *mut u8) {
    card(dc, 236i32, 84i32, 812i32, 262i32);
    badge(dc, 262i32, 103i32, IC_SHIELD, (cor_green() as u32), (cor_soft() as u32));
    label(dc, rect(314i32, 104i32, 621i32, 32i32), 3i32, (cor_ink() as u32), w!("Modo de proteção"), 0i32);
    label(dc, rect(262i32, 205i32, 765i32, 27i32), 1i32, ((if ((two_links((g_options.mode as i32)) != 0) || (g_options.mode == (GAME_SINGLE as u32))) { cor_red() } else { cor_ink() }) as u32), (if (g_options.mode == (GAME_SINGLE as u32)) { w!("Escolha Wi-Fi ou Ethernet. O Brisa não consegue confirmar o túnel.") } else { (if (two_links((g_options.mode as i32)) != 0) { w!("O jogo fora da VPN expõe seu IP. Mantenha Brisa e Edge dentro do túnel.") } else { (if (g_options.mode == (VPN_FULL as u32)) { w!("Ative o Kill Switch do sistema na X-VPN e desligue o túnel dividido.") } else { (if (g_options.mode != 0) { w!("Use o servidor escolhido via HTTPS ou TLS.") } else { w!("Permite DNS comum e roteamento por domínio, sem filtros de saída.") }) }) }) }), 0i32);
    label(dc, rect(262i32, 234i32, 765i32, 25i32), 7i32, (cor_sub() as u32), (if (g_options.mode == (GAME_SINGLE as u32)) { w!("Deixe o Brisa na X-VPN. O jogo excluído usa seu IP real. DNS externo e IPv6 público restritos.") } else { (if ((two_links((g_options.mode as i32)) != 0) && (current(ADAPTER) < 0i32)) { w!("Se a X-VPN não aparece, use Jogos / X-VPN sem placa virtual e escolha sua rede em Conexão.") } else { (if (g_options.mode == (GAME_PAIR as u32)) { w!("As duas placas usam o Brisa pela VPN. Outros apps podem usar DNS próprio. O IPv6 fica livre.") } else { (if (two_links((g_options.mode as i32)) != 0) { w!("Em Conexão, escolha o adaptador virtual e a rede direta. O IPv6 público fica restrito.") } else { (if (g_options.mode == (VPN_FULL as u32)) { w!("Selecione o adaptador virtual. O Brisa restringe o IPv6 público durante a sessão.") } else { (if (g_options.mode != 0) { w!("Restringe as portas 53 e 853 e IPs DoH conhecidos para o computador durante a sessão.") } else { w!("Para limitar saídas de DNS, selecione Exclusivo ou X-VPN.") }) }) }) }) }) }), 0i32);
    fillbox(dc, rect(262i32, 267i32, 760i32, 1i32), (cor_line() as u32));
    label(dc, rect(262i32, 276i32, 544i32, 23i32), 1i32, (cor_ink() as u32), w!("DNS do Microsoft Edge"), 0i32);
    label(dc, rect(262i32, 299i32, 557i32, 25i32), 7i32, (cor_sub() as u32), (if !((has_filters((g_options.mode as i32)) != 0)) { w!("Neste modo, o Edge pode usar o próprio servidor.") } else { (if (g_edgeEnabled != 0) { w!("O DNS próprio do Edge fica fora dos rankings. Desconecte para alterar.") } else { (if !((g_edgeFound != 0)) { w!("Edge estável não localizado. Sem exceções.") } else { w!("Para permitir outro DNS no Edge, desconecte e escolha Edge restrito.") }) }) }), 0i32);
    {
        let mut i: i32 = 0i32;
        while (i < 3i32) {
            {
                let mut y: i32 = (362i32 + (i * 103i32));
                card(dc, 236i32, y, 812i32, 88i32);
                badge(dc, 262i32, (y + 25i32), (if (i == 0i32) { IC_PULSE } else { (if (i == 1i32) { IC_BOLT } else { IC_FILE }) }), ((if (i == 0i32) { cor_blue() } else { (if (i == 1i32) { cor_lav() } else { cor_green() }) }) as u32), ((if (i == 0i32) { cor_bluebg() } else { (if (i == 1i32) { cor_lavbg() } else { cor_soft() }) }) as u32));
                label(dc, rect(315i32, (y + 14i32), 255i32, 30i32), 9i32, (cor_ink() as u32), (if (i == 0i32) { w!("Jogos e X-VPN") } else { (if (i == 1i32) { w!("Cache DNS") } else { w!("Perfil e configurações") }) }), 0i32);
                label(dc, rect(315i32, (y + 44i32), (if (i == 2i32) { 341i32 } else { 270i32 }), 25i32), 7i32, (cor_sub() as u32), (if (i == 0i32) { (if (game_filter((g_options.mode as i32)) != 0) { (if (game_ipv4() != 0) { w!("Preferência IPv4 nesta sessão.") } else { w!("Erro 2100? Teste Preferir IPv4.") }) } else { w!("Confira a rota antes de jogar.") }) } else { (if (i == 1i32) { w!("Até 512 respostas por 2 minutos.") } else { w!("O arquivo pode incluir seu ID privado.") }) }), 0i32);
            }
            i += 1;
        }
    }
}

unsafe fn paint_body(mut dc: *mut u8) {
    shell(dc);
    'sair: {
        match g_page {
            0 => {
                panel_home(dc);
                break 'sair;
            },
            1 => {
                panel_servers(dc);
                break 'sair;
            },
            2 => {
                panel_rules(dc);
                break 'sair;
            },
            3 => {
                panel_activity(dc);
                break 'sair;
            },
            4 => {
                rank_panel(dc);
                break 'sair;
            },
            5 => {
                panel_settings(dc);
                break 'sair;
            },
            6 => {
                panel_security(dc);
                break 'sair;
            },
            7 => {
                panel_services(dc);
                break 'sair;
            },
            _ => {},
        }
    }
    status_line(dc);
}
