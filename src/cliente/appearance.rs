// Mesma paleta da interface original. GDI recebe COLORREF no formato BGR.
const fn colorref(rgb: i32) -> i32 {
    ((rgb & 255) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 255)
}
unsafe fn tema(claro: i32, escuro: i32) -> i32 {
    colorref(if g_options.dark == 0 { claro } else { escuro })
}
unsafe fn cor_nav() -> i32 { tema(0xffffff, 0x111e27) }
unsafe fn cor_bg() -> i32 { tema(0xf4f7f8, 0x0d171e) }
unsafe fn cor_ink() -> i32 { tema(0x102e38, 0xf0f6f7) }
unsafe fn cor_sub() -> i32 { tema(0x526974, 0xa7bdc7) }
unsafe fn cor_line() -> i32 { tema(0xdce5e8, 0x2a3d49) }
unsafe fn cor_paper() -> i32 { tema(0xffffff, 0x162631) }
unsafe fn cor_green() -> i32 { tema(0x006b5c, 0x6ee4c9) }
unsafe fn cor_red() -> i32 { tema(0xb03744, 0xff9998) }
unsafe fn cor_soft() -> i32 { tema(0xddf6ef, 0x133e3a) }
unsafe fn cor_hero() -> i32 { tema(0x0b4148, 0x112936) }
unsafe fn cor_hover() -> i32 { tema(0xeaf0f2, 0x203843) }
unsafe fn cor_field() -> i32 { tema(0xc8d6da, 0x40535e) }
unsafe fn cor_muted() -> i32 { tema(0x647884, 0x90a9b7) }
unsafe fn cor_danger() -> i32 { tema(0xffedea, 0x402831) }
unsafe fn cor_blue() -> i32 { tema(0x3066c6, 0x85b6ff) }
unsafe fn cor_bluebg() -> i32 { tema(0xe9f1ff, 0x1a3552) }
unsafe fn cor_gold() -> i32 { tema(0xa9660c, 0xffc368) }
unsafe fn cor_goldbg() -> i32 { tema(0xfff2d9, 0x413427) }
unsafe fn cor_lav() -> i32 { tema(0x7156c3, 0xb8a0ff) }
unsafe fn cor_lavbg() -> i32 { tema(0xf0ebff, 0x352f4f) }

#[repr(C)]
#[derive(Copy, Clone)]
struct Monitor {
    size: u32,
    screen: Rect,
    work: Rect,
    flags: u32,
}
const _: () = assert!(core::mem::size_of::<Monitor>() == 40);

unsafe fn apply_palette() {
    DwmSetWindowAttribute(g_mainwin, 20u32, ((&raw mut g_options.dark) as *mut u8), 4u32);
    SendMessageW(g_ctrl[HIST as usize], 4097u32, 0u64, (cor_paper() as i64));
    SendMessageW(g_ctrl[HIST as usize], 4134u32, 0u64, (cor_paper() as i64));
    SendMessageW(g_ctrl[HIST as usize], 4132u32, 0u64, (cor_ink() as i64));
    {
        let mut i: i32 = 1i32;
        while (i < LASTID) {
            if !(g_ctrl[i as usize]).is_null() {
                InvalidateRect(g_ctrl[i as usize], core::ptr::null_mut::<Rect>(), 1i32);
            }
            i += 1;
        }
    }
    invalidate();
}

unsafe fn save_options() -> i32 {
    let mut ok: i32 = putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Protecao3"), ((&raw mut g_options) as *mut u8), 16u32, 0i32);
    say((if (ok != 0) { w!("Preferências salvas neste computador.") } else { w!("Falha ao salvar. Preferências válidas apenas nesta sessão.") }), (!((ok != 0)) as i32));
    return ok;
}

unsafe fn change_mode() {
    let mut i: i32 = current(MODE);
    if (((((g_state != IDLE) || (g_loginPending != 0)) || !(g_geoThread).is_null()) || (i < 0i32)) || (i > GAME_SINGLE)) {
        sel(MODE, (g_options.mode as i32));
        return ;
    }
    g_modeMissing = 0i32;
    g_options.mode = (i as u32);
    if ((save_options() != 0) && (i >= VPN_FULL)) {
        say((if (i == GAME_SINGLE) { w!("Em Conexão, escolha o Wi-Fi ou Ethernet em uso. O túnel depende da X-VPN.") } else { (if (two_links(i) != 0) { w!("Em Conexão, escolha a X-VPN e a rede direta do jogo.") } else { w!("Conecte a X-VPN e confira o adaptador virtual em Conexão.") }) }), 0i32);
    }
    refresh();
    reset_test();
    update_controls();
}

unsafe fn set_theme(mut dark: i32) {
    g_options.dark = (dark as u32);
    let mut brush: *mut u8 = CreateSolidBrush((cor_paper() as u32));
    if !(brush).is_null() {
        DeleteObject(g_white);
        g_white = brush;
    }
    apply_palette();
}

unsafe fn toggle_theme() {
    set_theme((!((g_options.dark != 0)) as i32));
    save_options();
    update_controls();
}

unsafe fn toggle_full() {

    let mut m: Monitor = Monitor { size: 40u32, ..unsafe { core::mem::zeroed::<Monitor>() } };
    let mut target: Rect = unsafe { core::mem::zeroed::<Rect>() };
    if !((g_full != 0)) {
        if (!((GetWindowRect(g_mainwin, (&raw mut g_windowed)) != 0)) || !((GetMonitorInfoW(MonitorFromWindow(g_mainwin, 2u32), ((&raw mut m) as *mut u8)) != 0))) {
            return ;
        }
        g_normalScale = g_scale;
        target = m.screen;
        let mut width: i32 = (target.r - target.l);
        let mut height: i32 = (target.b - target.t);
        g_scale = (if (((width * 100i32) / 1080i32) < ((height * 100i32) / 722i32)) { ((width * 100i32) / 1080i32) } else { ((height * 100i32) / 722i32) });
        g_ox = ((width - px(1080i32)) / 2i32);
        g_oy = ((height - px(722i32)) / 2i32);
    } else {
        g_scale = g_normalScale;
        ({ let __slot = &raw mut g_ox; *__slot = ({ let __slot = &raw mut g_oy; *__slot = 0i32; *__slot }); *__slot });
        target = g_windowed;
    }
    g_full = (!((g_full != 0)) as i32);
    SetWindowLongW(g_mainwin, (-16i32), ((if (g_full != 0) { 2449473536u32 } else { (46792704u32 | 268435456u32) }) as i32));
    SetWindowPos(g_mainwin, core::ptr::null_mut::<u8>(), target.l, target.t, (target.r - target.l), (target.b - target.t), 36u32);
    let mut prev: [*mut u8; 11] = unsafe { core::mem::zeroed::<[*mut u8; 11]>() };
    {
        let mut i: i32 = 0i32;
        while (i < ((88u64 / 8u64) as i32)) {
            {
                prev[i as usize] = g_font[i as usize];
                let mut f: *mut u8 = make_font(i);
                if !(f).is_null() {
                    g_font[i as usize] = f;
                }
            }
            i += 1;
        }
    }
    {
        let mut i: i32 = 1i32;
        while (i < LASTID) {
            if !(g_ctrl[i as usize]).is_null() {
                let mut g: Rect = g_geometry[i as usize];
                SendMessageW(g_ctrl[i as usize], 48u32, (g_font[g_face[i as usize] as usize] as usize as u64), 0i64);
                if (g_isCombo[i as usize] != 0) {
                    size_combo(i);
                }
                MoveWindow(g_ctrl[i as usize], (g_ox + px(g.l)), (g_oy + px(g.t)), px(g.r), px(g.b), 1i32);
            }
            i += 1;
        }
    }
    {
        let mut i: i32 = 0i32;
        while (i < ((88u64 / 8u64) as i32)) {
            if (prev[i as usize] != g_font[i as usize]) {
                DeleteObject(prev[i as usize]);
            }
            i += 1;
        }
    }
    let mut widths: [i32; 10] = [75i32, 195i32, 101i32, 119i32, 54i32, 77i32, 190i32, 70i32, 101i32, 65i32];
    {
        let mut j: i32 = 0i32;
        while (j < ((40u64 / 4u64) as i32)) {
            SendMessageW(g_ctrl[HIST as usize], 4126u32, (j as u64), (px(widths[j as usize]) as i64));
            j += 1;
        }
    }
    update_controls();
}
