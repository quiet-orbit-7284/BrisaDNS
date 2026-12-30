#[repr(C)]
#[derive(Copy, Clone)]
struct DeviceDraft {
    saved: [u16; 770],
    base: [u16; 770],
    name: [u16; 512],
}
const _: () = assert!(core::mem::size_of::<DeviceDraft>() == 4104);

unsafe fn device_input_ok(mut s: *mut u16) -> i32 {
    if !(((*s) != 0)) {
        return 1i32;
    }
    if (((((*s) as i32) == 32i32) || (weq(s, w!(".")) != 0)) || (weq(s, w!("..")) != 0)) {
        return 0i32;
    }
    let mut i: i32 = 0i32;
    {
        while ((*(s).wrapping_offset(i as isize)) != 0) {
            {
                let mut c: u32 = ((*(s).wrapping_offset(i as isize)) as u32);
                if ((((((c < 32u32) || ((c >= 127u32) && (c < 160u32))) || (c == 47u32)) || (c == 92u32)) || ((c >= 8232u32) && (c <= 8238u32))) || ((c >= 8294u32) && (c <= 8297u32))) {
                    return 0i32;
                }
            }
            i += 1;
        }
    }
    return ((((*(s).wrapping_offset((i - 1i32) as isize)) as i32) != 32i32) as i32);
}

unsafe fn with_device(mut url: [u16; 770], mut label_arg: *mut u16) -> i32 {
    let mut tmp: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    let mut utf8: [i8; 512] = unsafe { core::mem::zeroed::<[i8; 512]>() };
    static mut s_digits: [u16; 17] = utf16::<17>("0123456789ABCDEF");
    wcopy((&raw mut tmp as *mut u16), ((1540u64 / 2u64) as i32), (&raw mut url as *mut u16));
    if (!((nextdns_url((&raw mut tmp as *mut u16)) != 0)) || !((device_input_ok(label_arg) != 0))) {
        return 0i32;
    }
    let mut n: i32 = ((((48u64 / 2u64) as i32) - 1i32) + 6i32);
    if ((*label_arg) != 0) {
        let mut local_len: i32 = WideCharToMultiByte(65001u32, 128u32, label_arg, (-1i32), (&raw mut utf8 as *mut i8), ((512u64 / 1u64) as i32), core::ptr::null_mut::<i8>(), core::ptr::null_mut::<i32>());
        if (local_len <= 1i32) {
            return 0i32;
        }
        tmp[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = 47u16;
        {
            let mut i: i32 = 0i32;
            while (i < (local_len - 1i32)) {
                {
                    let mut c: u32 = ((utf8[i as usize] as u8) as u32);
                    let mut plain: i32 = (((c < 128u32) && (((islabel((c as i8)) != 0) || (c == 46u32)) || (c == 126u32))) as i32);
                    if ((n + (if (plain != 0) { 1i32 } else { 3i32 })) >= ((1540u64 / 2u64) as i32)) {
                        return 0i32;
                    }
                    if (plain != 0) {
                        tmp[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = (c as u16);
                    } else {
                        tmp[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = 37u16;
                        tmp[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = s_digits[(c >> 4i32) as usize];
                        tmp[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = s_digits[(c & 15u32) as usize];
                    }
                }
                i += 1;
            }
        }
    }
    tmp[n as usize] = 0u16;
    if !((nextdns_url((&raw mut tmp as *mut u16)) != 0)) {
        return 0i32;
    }
    wcopy(url, 770i32, (&raw mut tmp as *mut u16));
    return 1i32;
}

unsafe fn extract_device(mut url: *mut u16, mut label_arg: [u16; 512]) -> i32 {
    let mut tmp: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    let mut utf8: [i8; 512] = unsafe { core::mem::zeroed::<[i8; 512]>() };
    label_arg[0usize] = 0u16;
    wcopy((&raw mut tmp as *mut u16), 770i32, url);
    if !((nextdns_url((&raw mut tmp as *mut u16)) != 0)) {
        return 0i32;
    }
    let mut p: *mut u16 = ((&raw mut tmp as *mut u16)).wrapping_offset((((((48u64 / 2u64) as i32) - 1i32) + 6i32) as isize));
    if (!(((*p) != 0)) || !(((*(p).wrapping_offset(1isize)) != 0))) {
        return 1i32;
    }
    p = p.wrapping_add(1);
    let mut n: i32 = 0i32;
    while ((*p) != 0) {
        if (n >= (512i32 - 1i32)) {
            return 0i32;
        }
        if (((*p) as i32) == 37i32) {
            let mut a: i32 = hex_digit((*(p).wrapping_offset(1isize)));
            let mut b: i32 = hex_digit((*(p).wrapping_offset(2isize)));
            if ((a < 0i32) || (b < 0i32)) {
                return 0i32;
            }
            utf8[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = (((a * 16i32) + b) as i8);
            ({ let __slot = &raw mut p; *__slot = (*__slot).wrapping_offset((3isize)); *__slot });
        } else {
            utf8[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = ((*({ let __at = &raw mut p; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i8);
        }
    }
    utf8[n as usize] = 0i8;
    if (!((MultiByteToWideChar(65001u32, 8u32, (&raw mut utf8 as *mut i8), (-1i32), label_arg, 512i32) != 0)) || !((device_input_ok((&raw mut label_arg as *mut u16)) != 0))) {
        label_arg[0usize] = 0u16;
        return 0i32;
    }
    return 1i32;
}

unsafe fn detected_device(mut out: [u16; 512]) -> i32 {
    let mut count: u32 = 512u32;
    if ((!((GetComputerNameExW(1i32, out, (&raw mut count)) != 0)) || !((count != 0))) || (count >= 512u32)) {
        return 0i32;
    }
    out[count as usize] = 0u16;
    {
        let mut i: u32 = 0u32;
        while (i < count) {
            if (((out[i as usize] as i32) == 46i32) || !((out[i as usize] != 0))) {
                return 0i32;
            }
            i += 1;
        }
    }
    return device_input_ok((&raw mut out as *mut u16));
}

unsafe fn address_mode(mut id: i32) -> i32 {
    return ((current((if (id == SVURL) { SVTEMPLATE } else { PROFILE })) == 9i32) as i32);
}

unsafe fn name_field(mut id: i32) -> i32 {
    return (if (id == SVURL) { SVDEVICE } else { DEVICE });
}

static mut g_editingAddress: i32 = 0;

static mut g_drafts: [DeviceDraft; 2] = unsafe { core::mem::zeroed::<[DeviceDraft; 2]>() };

unsafe fn fill_address(mut id: i32, mut url: *mut u16) {
    let mut d: *mut DeviceDraft = ((&raw mut g_drafts as *mut DeviceDraft)).wrapping_offset((((id == SVURL) as i32) as isize));
    zero((d as *mut u8), 4104i32);
    if ((!((address_mode(id) != 0)) && (((*(url).wrapping_offset(0isize)) as i32) != 0)) && (extract_device(url, (&raw mut (*d).name as *mut u16)) != 0)) {
        let mut canonical: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
        wcopy((&raw mut canonical as *mut u16), 770i32, url);
        if ((nextdns_url((&raw mut canonical as *mut u16)) != 0) && (weq(url, (&raw mut canonical as *mut u16)) != 0)) {
            sel((if (id == SVURL) { SVTEMPLATE } else { PROFILE }), 9i32);
        }
        (*d).name[0usize] = 0u16;
    }
    if ((address_mode(id) != 0) && (extract_device(url, (&raw mut (*d).name as *mut u16)) != 0)) {
        wcopy((&raw mut (*d).saved as *mut u16), 770i32, url);
        wcopy((&raw mut (*d).base as *mut u16), 770i32, url);
        if ((*(&raw mut (*d).name as *mut u16)) != 0) {
            nextdns_url((&raw mut (*d).base as *mut u16));
            (*d).base[((((48u64 / 2u64) as i32) - 1i32) + 6i32) as usize] = 0u16;
        }
    } else {
        wcopy((&raw mut (*d).base as *mut u16), 770i32, url);
    }
    g_editingAddress = 1i32;
    SetWindowTextW(g_ctrl[id as usize], (&raw mut (*d).base as *mut u16));
    SetWindowTextW(g_ctrl[name_field(id) as usize], (&raw mut (*d).name as *mut u16));
    g_editingAddress = 0i32;
}

unsafe fn address_changed(mut id: i32) {
    if ((g_editingAddress != 0) || !((address_mode(id) != 0))) {
        return ;
    }
    let mut url: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    GetWindowTextW(g_ctrl[id as usize], (&raw mut url as *mut u16), 770i32);
    let mut d: *mut DeviceDraft = ((&raw mut g_drafts as *mut DeviceDraft)).wrapping_offset((((id == SVURL) as i32) as isize));
    if ((((*d).saved[0usize] as i32) != 0) && !((weq((&raw mut url as *mut u16), (&raw mut (*d).base as *mut u16)) != 0))) {
        zero((d as *mut u8), 4104i32);
        SetWindowTextW(g_ctrl[name_field(id) as usize], w!(""));
    }
}

unsafe fn finish_paste(mut id: i32) {
    if ((g_editingAddress != 0) || !((address_mode(id) != 0))) {
        return ;
    }
    let mut url: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    let mut local_label: [u16; 512] = unsafe { core::mem::zeroed::<[u16; 512]>() };
    GetWindowTextW(g_ctrl[id as usize], (&raw mut url as *mut u16), 770i32);
    if !((extract_device((&raw mut url as *mut u16), (&raw mut local_label as *mut u16)) != 0)) {
        return ;
    }
    if ((*(&raw mut local_label as *mut u16)) != 0) {
        fill_address(id, (&raw mut url as *mut u16));
    } else {
        let mut d: *mut DeviceDraft = ((&raw mut g_drafts as *mut DeviceDraft)).wrapping_offset((((id == SVURL) as i32) as isize));
        if !(((*d).saved[0usize] != 0)) {
            wcopy((&raw mut (*d).base as *mut u16), 770i32, (&raw mut url as *mut u16));
            wcopy((&raw mut (*d).saved as *mut u16), 770i32, (&raw mut url as *mut u16));
        }
    }
}

unsafe fn read_address(mut id: i32, mut url: [u16; 770]) -> i32 {
    GetWindowTextW(g_ctrl[id as usize], url, 770i32);
    if !((address_mode(id) != 0)) {
        return 1i32;
    }
    let mut name: [u16; 512] = unsafe { core::mem::zeroed::<[u16; 512]>() };
    GetWindowTextW(g_ctrl[name_field(id) as usize], (&raw mut name as *mut u16), 512i32);
    let mut d: *mut DeviceDraft = ((&raw mut g_drafts as *mut DeviceDraft)).wrapping_offset((((id == SVURL) as i32) as isize));
    if (((((*d).saved[0usize] as i32) != 0) && (weq((&raw mut url as *mut u16), (&raw mut (*d).base as *mut u16)) != 0)) && (weq((&raw mut name as *mut u16), (&raw mut (*d).name as *mut u16)) != 0)) {
        wcopy(url, 770i32, (&raw mut (*d).saved as *mut u16));
        return 1i32;
    }
    if !(((*(&raw mut name as *mut u16)) != 0)) {
        let mut canonical: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
        wcopy((&raw mut canonical as *mut u16), 770i32, (&raw mut url as *mut u16));
        return (((!((nextdns_url((&raw mut canonical as *mut u16)) != 0)) || !((canonical[((((48u64 / 2u64) as i32) - 1i32) + 6i32) as usize] != 0))) || (extract_device((&raw mut canonical as *mut u16), (&raw mut name as *mut u16)) != 0)) as i32);
    }
    return with_device(url, (&raw mut name as *mut u16));
}

unsafe fn device_action(mut id: i32) {
    let mut addr: i32 = (if ((id == SVPCNAME) || (id == SVCLEARPC)) { SVURL } else { URL });
    if !((address_mode(addr) != 0)) {
        return ;
    }
    finish_paste(addr);
    let mut clear: i32 = (((id == CLEARPC) || (id == SVCLEARPC)) as i32);
    let mut name: [u16; 512] = unsafe { core::mem::zeroed::<[u16; 512]>() };
    if (clear != 0) {
        let mut local_original: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
        GetWindowTextW(g_ctrl[addr as usize], (&raw mut local_original as *mut u16), 770i32);
        if ((nextdns_url((&raw mut local_original as *mut u16)) != 0) && ((local_original[((((48u64 / 2u64) as i32) - 1i32) + 6i32) as usize] as i32) != 0)) {
            local_original[((((48u64 / 2u64) as i32) - 1i32) + 6i32) as usize] = 0u16;
            fill_address(addr, (&raw mut local_original as *mut u16));
        }
    }
    if (!((clear != 0)) && !((detected_device((&raw mut name as *mut u16)) != 0))) {
        say(w!("O Windows não informou o nome deste PC. Digite um apelido no campo do dispositivo."), 1i32);
        return ;
    }
    SetWindowTextW(g_ctrl[name_field(addr) as usize], (&raw mut name as *mut u16));
    SetFocus(g_ctrl[name_field(addr) as usize]);
    say((if (clear != 0) { w!("Campo vazio. Salve e aplique o perfil para deixar de enviar o nome ao NextDNS.") } else { w!("Confira o nome que será enviado ao NextDNS. Você pode usar um apelido antes de salvar.") }), 0i32);
}

unsafe fn device_error(mut id: i32) {
    let mut url: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    GetWindowTextW(g_ctrl[id as usize], (&raw mut url as *mut u16), 770i32);
    if !((nextdns_url((&raw mut url as *mut u16)) != 0)) {
        say(nextdns_help(), 1i32);
        SetFocus(g_ctrl[id as usize]);
        return ;
    }
    say(w!("Revise o nome. Use um apelido mais curto, sem barras nem espaços nas pontas."), 1i32);
    SetFocus(g_ctrl[name_field(id) as usize]);
}
