#[repr(C)]
#[derive(Copy, Clone)]
struct Card {
    guid: [u16; 40],
    label: [u16; 130],
    id: Guid,
    mask: u32,
    rank: u32,
    idx: u32,
    idx6: u32,
    luid: u64,
    tunnel: i32,
    lan: i32,
}
const _: () = assert!(core::mem::size_of::<Card>() == 392);

#[repr(C)]
#[derive(Copy, Clone)]
struct Snapshot {
    version: u32,
    mask: u32,
    id: Guid,
    guid: [u16; 40],
    orig: [[u16; 1024]; 2],
}
const _: () = assert!(core::mem::size_of::<Snapshot>() == 4200);
const _: () = assert!(core::mem::offset_of!(Snapshot, version) == 0);
const _: () = assert!(core::mem::offset_of!(Snapshot, mask) == 4);
const _: () = assert!(core::mem::offset_of!(Snapshot, id) == 8);
const _: () = assert!(core::mem::offset_of!(Snapshot, guid) == 24);
const _: () = assert!(core::mem::offset_of!(Snapshot, orig) == 104);

#[repr(C)]
#[derive(Copy, Clone)]
struct Backup {
    net: [Snapshot; 2],
}
const _: () = assert!(core::mem::size_of::<Backup>() == 8400);

static mut g_cards: [Card; 64] = unsafe { core::mem::zeroed::<[Card; 64]>() };

static mut g_cardcount: i32 = 0;

unsafe fn contains_ci(mut a: *mut u16, mut b: *mut i8) -> i32 {
    if !(!(a).is_null()) {
        return 0i32;
    }
    {
        while ((*a) != 0) {
            {
                let mut i: i32 = 0i32;
                while ((((*(b).wrapping_offset(i as isize)) as i32) != 0) && (lower(((*(a).wrapping_offset(i as isize)) as i32)) == ((*(b).wrapping_offset(i as isize)) as i32))) {
                    i += 1;
                }
                if !(((*(b).wrapping_offset(i as isize)) != 0)) {
                    return 1i32;
                }
            }
            a = a.wrapping_add(1);
        }
    }
    return 0i32;
}

unsafe fn looks_tunnel(mut s: *mut u16) -> i32 {
    return (((((((contains_ci(s, cstr!("vpn")) != 0) || (contains_ci(s, cstr!("wireguard")) != 0)) || (contains_ci(s, cstr!("wintun")) != 0)) || (contains_ci(s, cstr!("tap-windows")) != 0)) || (contains_ci(s, cstr!("tun adapter")) != 0)) || (contains_ci(s, cstr!("tun device")) != 0)) as i32);
}

unsafe fn readcards() -> i32 {
    let mut n: u32 = 65536u32;
    g_cardcount = 0i32;
    {
        let mut i: i32 = 0i32;
        while ((i < 3i32) && (n <= 4194304u32)) {
            {
                let mut base: *mut Adapter = (HeapAlloc(GetProcessHeap(), 8u32, (n as u64)) as *mut Adapter);
                if !(!(base).is_null()) {
                    return 0i32;
                }
                let mut ret: u32 = GetAdaptersAddresses(0u32, (((128i32 | 2i32) | 4i32) as u32), core::ptr::null_mut::<u8>(), base, (&raw mut n));
                if !((ret != 0)) {
                    {
                        let mut a: *mut Adapter = base;
                        while (!(a).is_null() && (g_cardcount < ((25088u64 / 392u64) as i32))) {
                            {
                                if (((((((((*a).size as u64) < (core::mem::size_of::<Adapter>() as u64)) || ((*a).status != 1u32)) || ((*a).type_ == 24u32)) || !((((*a).flags & 384u32) != 0))) || !(!((*a).name).is_null())) || (len((*a).name) != 38i32)) || !(!((*a).label).is_null())) {
                                    a = (*a).next;
                                    continue;
                                }
                                let mut c: Card = unsafe { core::mem::zeroed::<Card>() };
                                if (ConvertInterfaceLuidToGuid((&raw mut (*a).luid), (&raw mut c.id)) != 0) {
                                    a = (*a).next;
                                    continue;
                                }
                                c.idx = (*a).idx;
                                c.idx6 = (*a).idx6;
                                c.luid = (*a).luid;
                                c.tunnel = ((((((*a).type_ == 23u32) || ((*a).type_ == 131u32)) || (looks_tunnel((*a).label) != 0)) || (looks_tunnel((*a).desc) != 0)) as i32);
                                c.lan = (((!((c.tunnel != 0)) && (((*a).type_ == 6u32) || ((*a).type_ == 71u32))) && (((*a).flags & 128u32) != 0)) as i32);
                                c.mask = (((*a).flags >> 7i32) & 3u32);
                                c.rank = (((if !(!((*a).gateway).is_null()) { 2i32 } else { 0i32 }) + (if (((*a).type_ == 6u32) || ((*a).type_ == 71u32)) { 0i32 } else { 1i32 })) as u32);
                                wide((&raw mut c.guid as *mut u16), ((80u64 / 2u64) as i32), (*a).name);
                                wcopy((&raw mut c.label as *mut u16), ((260u64 / 2u64) as i32), (*a).label);
                                let mut j: i32 = ({ let __at = &raw mut g_cardcount; let __old = *__at; *__at = __old.wrapping_add(1); __old });
                                while ((j != 0) && (g_cards[(j - 1i32) as usize].rank > c.rank)) {
                                    g_cards[j as usize] = g_cards[(j - 1i32) as usize];
                                    j -= 1;
                                }
                                g_cards[j as usize] = c;
                            }
                            a = (*a).next;
                        }
                    }
                }
                HeapFree(GetProcessHeap(), 0u32, (base as *mut u8));
                if (ret != 111u32) {
                    break;
                }
            }
            i += 1;
        }
    }
    return g_cardcount;
}

unsafe fn original(mut b: *mut Backup) -> i32 {
    let mut size: u32 = 8400u32;
    let mut rc: i32 = RegGetValueW((((2147483650u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("OriginalDNS1"), 8u32, core::ptr::null_mut::<u32>(), (b as *mut u8), (&raw mut size));
    if ((rc == 2i32) || (rc == 3i32)) {
        return 0i32;
    }
    if ((rc != 0) || (((size as u64) != (core::mem::size_of::<Snapshot>() as u64)) && ((size as u64) != 8400u64))) {
        return (-1i32);
    }
    let mut n: u32 = (((size as u64) / (core::mem::size_of::<Snapshot>() as u64)) as u32);
    {
        let mut i: u32 = 0u32;
        while (i < n) {
            {
                let mut c: *mut Snapshot = ((&raw mut (*b).net as *mut Snapshot)).wrapping_offset((i as isize));
                if ((((((((*c).version != n) || ((*c).mask > 3u32)) || !(((*c).mask != 0))) || !(((*(&raw mut (*c).guid as *mut u16)) != 0))) || (((*c).guid[38usize] as i32) != 0)) || (((*c).orig[0usize][1023usize] as i32) != 0)) || (((*c).orig[1usize][1023usize] as i32) != 0)) {
                    return (-1i32);
                }
            }
            i += 1;
        }
    }
    if ((n == 2u32) && (same_path((&raw mut (*b).net[0usize].guid as *mut u16), (&raw mut (*b).net[1usize].guid as *mut u16)) != 0)) {
        return (-1i32);
    }
    return (n as i32);
}

unsafe fn identical(mut a: *mut u8, mut b: *mut u8, mut n: u32) -> i32 {
    {
        let mut i: u32 = 0u32;
        while (i < n) {
            if (((*(a).wrapping_offset(i as isize)) as i32) != ((*(b).wrapping_offset(i as isize)) as i32)) {
                return 0i32;
            }
            i += 1;
        }
    }
    return 1i32;
}

unsafe fn journal(mut b: *mut Backup, mut count_arg: i32) -> i32 {
    let mut size: u32 = (((count_arg as u64) * (core::mem::size_of::<Snapshot>() as u64)) as u32);
    if ((count_arg < 1i32) || (count_arg > 2i32)) {
        return 0i32;
    }
    {
        let mut i: i32 = 0i32;
        while (i < count_arg) {
            (*b).net[i as usize].version = (count_arg as u32);
            i += 1;
        }
    }
    if !((putval((((2147483650u32 as i32) as i64) as usize as *mut u8), w!("OriginalDNS1"), (b as *mut u8), size, 1i32) != 0)) {
        return 0i32;
    }
    let mut check: Backup = unsafe { core::mem::zeroed::<Backup>() };
    if (original((&raw mut check)) != count_arg) {
        return 0i32;
    }
    return identical((b as *mut u8), ((&raw mut check) as *mut u8), size);
}

unsafe fn loopip(mut family: i32) -> *mut u16 {
    return (if (family != 0) { w!("::1") } else { w!("127.0.0.1") });
}

unsafe fn readstatic(mut b: *mut Snapshot, mut family: i32, mut dest: *mut u16) -> i32 {
    let mut path: [u16; 220] = unsafe { core::mem::zeroed::<[u16; 220]>() };
    wsprintfW((&raw mut path as *mut u16), w!("SYSTEM\\CurrentControlSet\\Services\\%s\\Parameters\\Interfaces\\%s"), (if (family != 0) { w!("Tcpip6") } else { w!("Tcpip") }), (&raw mut (*b).guid as *mut u16));
    let mut size: u32 = 2048u32;
    let mut rc: i32 = RegGetValueW((((2147483650u32 as i32) as i64) as usize as *mut u8), (&raw mut path as *mut u16), w!("NameServer"), 2u32, core::ptr::null_mut::<u32>(), (dest as *mut u8), (&raw mut size));
    if (rc == 2i32) {
        (*dest) = 0u16;
        return 1i32;
    }
    if (((rc != 0) || (size > 2048u32)) || ((size & 1u32) != 0)) {
        return 0i32;
    }
    if !((size != 0)) {
        (*dest) = 0u16;
    }
    let mut j: i32 = 0i32;
    {
        let mut i: i32 = 0i32;
        while ((*(dest).wrapping_offset(i as isize)) != 0) {
            {
                if (((((*(dest).wrapping_offset(i as isize)) as i32) == 44i32) || (((*(dest).wrapping_offset(i as isize)) as i32) == 32i32)) || (((*(dest).wrapping_offset(i as isize)) as i32) == 9i32)) {
                    i += 1;

                    continue;
                }
                if (j != 0) {
                    (*(dest).wrapping_offset(({ let __at = &raw mut j; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = 44u16;
                }
                while ((((((*(dest).wrapping_offset(i as isize)) as i32) != 0) && (((*(dest).wrapping_offset(i as isize)) as i32) != 44i32)) && (((*(dest).wrapping_offset(i as isize)) as i32) != 32i32)) && (((*(dest).wrapping_offset(i as isize)) as i32) != 9i32)) {
                    let mut ch: u16 = (*(dest).wrapping_offset(({ let __at = &raw mut i; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize));
                    if !(((((((((ch as i32) >= 48i32) && ((ch as i32) <= 57i32)) || (((ch as i32) >= 97i32) && ((ch as i32) <= 102i32))) || (((ch as i32) >= 65i32) && ((ch as i32) <= 70i32))) || ((ch as i32) == 46i32)) || ((ch as i32) == 58i32)) || ((ch as i32) == 37i32))) {
                        return 0i32;
                    }
                    (*(dest).wrapping_offset(({ let __at = &raw mut j; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = ((if (((ch as i32) >= 65i32) && ((ch as i32) <= 70i32)) { ((ch as i32) + 32i32) } else { (ch as i32) }) as u16);
                }
            }
        }
    }
    (*(dest).wrapping_offset(j as isize)) = 0u16;
    if ((family != 0) && (weq(dest, w!("0:0:0:0:0:0:0:1")) != 0)) {
        wcopy(dest, 1024i32, w!("::1"));
    }
    return 1i32;
}

unsafe fn safe_original(mut s: *mut u16, mut family: i32) -> i32 {
    while ((*s) != 0) {
        let mut ip: [i8; 64] = unsafe { core::mem::zeroed::<[i8; 64]>() };
        let mut raw: [u8; 16] = unsafe { core::mem::zeroed::<[u8; 16]>() };
        let mut n: i32 = 0i32;
        while (((((*s) as i32) != 0) && (((*s) as i32) != 44i32)) && (((*s) as i32) != 37i32)) {
            if ((((*s) as i32) > 127i32) || (n >= 63i32)) {
                return 0i32;
            }
            ip[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = ((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i8);
        }
        ip[n as usize] = 0i8;
        if (parseip((&raw mut ip as *mut i8), (&raw mut raw as *mut u8)) != (if (family != 0) { 6i32 } else { 4i32 })) {
            return 0i32;
        }
        if (family != 0) {
            let mut local: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1u8];
            if (identical((&raw mut raw as *mut u8), (&raw mut local as *mut u8), 16u32) != 0) {
                return 0i32;
            }
        } else {
            if ((raw[0usize] as i32) == 127i32) {
                return 0i32;
            }
        }
        if (((*s) as i32) == 37i32) {
            if !((family != 0)) {
                return 0i32;
            }
            s = s.wrapping_add(1);
            if ((((*s) as i32) < 48i32) || (((*s) as i32) > 57i32)) {
                return 0i32;
            }
            while ((((*s) as i32) >= 48i32) && (((*s) as i32) <= 57i32)) {
                s = s.wrapping_add(1);
            }
        }
        if ((((*s) as i32) != 0) && ((((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i32) != 44i32) || !(((*s) != 0)))) {
            return 0i32;
        }
    }
    return 1i32;
}

unsafe fn resumable(mut b: *mut Snapshot, mut c: *mut Card) -> i32 {
    if (((!(!(c).is_null()) || !((same_path((&raw mut (*b).guid as *mut u16), (&raw mut (*c).guid as *mut u16)) != 0))) || ((*b).mask != (*c).mask)) || !((identical(((&raw mut (*b).id) as *mut u8), ((&raw mut (*c).id) as *mut u8), ((core::mem::size_of::<Guid>() as u64) as u32)) != 0))) {
        return 0i32;
    }
    {
        let mut f: i32 = 0i32;
        while (f < 2i32) {
            if (((*b).mask & (1u32 << f)) != 0) {
                let mut live: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
                if ((!((safe_original((&raw mut (*b).orig[f as usize] as *mut u16), f) != 0)) || !((readstatic(b, f, (&raw mut live as *mut u16)) != 0))) || (!((weq((&raw mut live as *mut u16), loopip(f)) != 0)) && !((weq((&raw mut live as *mut u16), (&raw mut (*b).orig[f as usize] as *mut u16)) != 0)))) {
                    return 0i32;
                }
            }
            f += 1;
        }
    }
    return 1i32;
}

unsafe fn apply_family(mut b: *mut Snapshot, mut f: i32, mut value: *mut u16) -> i32 {
    let mut ds: Settings = Settings { ver: 1u32, flags: ((2u32 + (f as u32)) as u64), names: value, ..unsafe { core::mem::zeroed::<Settings>() } };
    if (SetInterfaceDnsSettings((*b).id, (&raw mut ds)) != 0) {
        return 0i32;
    }
    let mut check: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
    {
        let mut j: i32 = 0i32;
        while (j < 20i32) {
            {
                if ((readstatic(b, f, (&raw mut check as *mut u16)) != 0) && (weq((&raw mut check as *mut u16), value) != 0)) {
                    return 1i32;
                }
                Sleep(50u32);
            }
            j += 1;
        }
    }
    return 0i32;
}

unsafe fn restore_one(mut b: *mut Snapshot) -> i32 {
    let mut ok: i32 = 1i32;
    {
        let mut f: i32 = 0i32;
        while (f < 2i32) {
            if (((*b).mask & (1u32 << f)) != 0) {
                let mut live: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
                if !((readstatic(b, f, (&raw mut live as *mut u16)) != 0)) {
                    ok = 0i32;
                    f += 1;
                    continue;
                }
                if ((weq((&raw mut live as *mut u16), loopip(f)) != 0) && !((apply_family(b, f, (&raw mut (*b).orig[f as usize] as *mut u16)) != 0))) {
                    ok = 0i32;
                }
            }
            f += 1;
        }
    }
    return ok;
}

unsafe fn restore(mut b: *mut Backup, mut count_arg: i32) -> i32 {
    let mut failed: i32 = 0i32;
    let mut remaining: Backup = unsafe { core::mem::zeroed::<Backup>() };
    {
        let mut i: i32 = (count_arg - 1i32);
        while (i >= 0i32) {
            {
                if !((restore_one(((&raw mut (*b).net as *mut Snapshot)).wrapping_offset((i as isize))) != 0)) {
                    remaining.net[({ let __at = &raw mut failed; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = (*b).net[i as usize];
                }
            }
            i -= 1;
        }
    }
    DnsFlushResolverCache();
    if !((failed != 0)) {
        return putval((((2147483650u32 as i32) as i64) as usize as *mut u8), w!("OriginalDNS1"), core::ptr::null_mut::<u8>(), 0u32, 1i32);
    }
    if (failed < count_arg) {
        journal((&raw mut remaining), failed);
    }
    return 0i32;
}

unsafe fn find_card(mut guid: *mut u16) -> *mut Card {
    if !(guid).is_null() {
        {
            let mut i: i32 = 0i32;
            while (i < g_cardcount) {
                if (same_path(guid, (&raw mut g_cards[i as usize].guid as *mut u16)) != 0) {
                    return ((&raw mut g_cards as *mut Card)).wrapping_offset((i as isize));
                }
                i += 1;
            }
        }
    }
    return core::ptr::null_mut::<Card>();
}

unsafe fn evname(mut b: *mut u16, mut pid: u32, mut ready: i32) {
    wsprintfW(b, w!("Local\\BrisaDNS.%u.%s"), pid, (if (ready != 0) { w!("Ready") } else { w!("Stop") }));
}

unsafe fn helper(mut guid: *mut u16, mut pid: u32, mut mask: u32, mut mode_arg: u32, mut second: *mut u16, mut othermask: u32, mut resume: i32) -> u32 {
    let mut lock: *mut u8 = CreateMutexW(core::ptr::null_mut::<u8>(), 1i32, w!("Global\\BrisaDNS.Net.v1"));
    if (!(!(lock).is_null()) || (GetLastError() == 183u32)) {
        return 11u32;
    }
    let mut saved: Backup = unsafe { core::mem::zeroed::<Backup>() };
    let mut state: i32 = original((&raw mut saved));
    if !((pid != 0)) {
        return ((if (state == 0i32) { 0i32 } else { (if ((state > 0i32) && (restore((&raw mut saved), state) != 0)) { 0i32 } else { 12i32 }) }) as u32);
    }
    let mut count: i32 = (if (two_links((mode_arg as i32)) != 0) { 2i32 } else { 1i32 });
    if (resume != 0) {
        if (state != count) {
            return 20u32;
        }
        let mut wsa: [u8; 512] = unsafe { core::mem::zeroed::<[u8; 512]>() };
        if (WSAStartup(514u16, (&raw mut wsa as *mut u8)) != 0) {
            return 20u32;
        }
    } else {
        if (state != 0i32) {
            return 12u32;
        }
    }
    readcards();
    let mut selected: [*mut Card; 2] = [find_card(guid), find_card(second)];
    let mut c: *mut Card = selected[0usize];
    let mut lan: *mut Card = selected[1usize];
    if (((!(!(c).is_null()) || ((*c).mask != mask)) || (mode_arg > (GAME_SINGLE as u32))) || ((if (mode_arg == (GAME_SINGLE as u32)) { (((!(((*c).lan != 0)) || !(((*c).idx != 0))) || !(((*c).luid != 0))) as i32) } else { (((mode_arg >= (VPN_FULL as u32)) && ((!(((*c).tunnel != 0)) || !((((*c).mask & 1u32) != 0))) || !(((*c).luid != 0)))) as i32) }) != 0)) {
        return 13u32;
    }
    if ((count == 2i32) && (((((!(!(lan).is_null()) || !(((*lan).lan != 0))) || ((*lan).mask != othermask)) || (c == lan)) || !(((*lan).luid != 0))) || ((*c).luid == (*lan).luid))) {
        return 13u32;
    }
    if ((count == 1i32) && (!(second).is_null() || (othermask != 0))) {
        return 13u32;
    }
    let mut name: [u16; 96] = unsafe { core::mem::zeroed::<[u16; 96]>() };
    evname((&raw mut name as *mut u16), pid, 0i32);
    let mut events: [*mut u8; 2] = [OpenProcess(1048576u32, 0i32, pid), OpenEventW(1048576u32, 0i32, (&raw mut name as *mut u16))];
    evname((&raw mut name as *mut u16), pid, 1i32);
    let mut ready: *mut u8 = OpenEventW(2u32, 0i32, (&raw mut name as *mut u16));
    if (((!(!(events[0usize]).is_null()) || !(!(events[1usize]).is_null())) || !(!(ready).is_null())) || (WaitForMultipleObjects(2u32, (&raw mut events as *mut *mut u8), 0i32, 0u32) != 258u32)) {
        return 14u32;
    }
    {
        let mut i: i32 = 0i32;
        while (i < count) {
            {
                let mut b: *mut Snapshot = ((&raw mut saved.net as *mut Snapshot)).wrapping_offset((i as isize));
                if (resume != 0) {
                    if !((resumable(b, selected[i as usize]) != 0)) {
                        return 20u32;
                    }
                    i += 1;
                    continue;
                }
                (*b).id = (*selected[i as usize]).id;
                (*b).mask = (*selected[i as usize]).mask;
                wcopy((&raw mut (*b).guid as *mut u16), 40i32, (&raw mut (*selected[i as usize]).guid as *mut u16));
                {
                    let mut f: i32 = 0i32;
                    while (f < 2i32) {
                        if (((*b).mask & (1u32 << f)) != 0) {
                            if (!((readstatic(b, f, (&raw mut (*b).orig[f as usize] as *mut u16)) != 0)) || (weq((&raw mut (*b).orig[f as usize] as *mut u16), loopip(f)) != 0)) {
                                return 15u32;
                            }
                        }
                        f += 1;
                    }
                }
            }
            i += 1;
        }
    }
    let mut shield: Shield = unsafe { core::mem::zeroed::<Shield>() };
    if ((has_filters((mode_arg as i32)) != 0) && !((shield_start((&raw mut shield), mode_arg, (*c).luid) != 0))) {
        return 18u32;
    }
    if (resume != 0) {
        let mut check: Backup = unsafe { core::mem::zeroed::<Backup>() };
        if ((original((&raw mut check)) != count) || !((identical(((&raw mut saved) as *mut u8), ((&raw mut check) as *mut u8), (((count as u64) * (core::mem::size_of::<Snapshot>() as u64)) as u32)) != 0))) {
            shield_close((&raw mut shield));
            return 20u32;
        }
    } else {
        if !((journal((&raw mut saved), count) != 0)) {
            shield_close((&raw mut shield));
            return 16u32;
        }
    }
    let mut ok: i32 = 1i32;
    {
        let mut i: i32 = 0i32;
        while ((i < count) && (ok != 0)) {
            {
                let mut b: *mut Snapshot = ((&raw mut saved.net as *mut Snapshot)).wrapping_offset((i as isize));
                {
                    let mut f: i32 = 0i32;
                    while ((f < 2i32) && (ok != 0)) {
                        if (((*b).mask & (1u32 << f)) != 0) {
                            let mut live: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
                            ok = readstatic(b, f, (&raw mut live as *mut u16));
                            if (((ok != 0) && (resume != 0)) && (weq((&raw mut live as *mut u16), loopip(f)) != 0)) {
                                f += 1;
                                continue;
                            }
                            ok = ((((ok != 0) && (weq((&raw mut live as *mut u16), (&raw mut (*b).orig[f as usize] as *mut u16)) != 0)) && (apply_family(b, f, loopip(f)) != 0)) as i32);
                        }
                        f += 1;
                    }
                }
            }
            i += 1;
        }
    }
    let mut lost: i32 = 0i32;
    if (ok != 0) {
        DnsFlushResolverCache();
        ok = SetEvent(ready);
        while (ok != 0) {
            let mut result: u32 = WaitForMultipleObjects(2u32, (&raw mut events as *mut *mut u8), 0i32, (if (has_filters((mode_arg as i32)) != 0) { 2000u32 } else { 4294967295u32 }));
            if (result != 258u32) {
                if (result > 1u32) {
                    ok = 0i32;
                }
                break;
            }
            if !((shield_intact((&raw mut shield)) != 0)) {
                lost = 1i32;
                break;
            }
        }
    }
    let mut restored: i32 = restore((&raw mut saved), count);
    shield_close((&raw mut shield));
    if !((restored != 0)) {
        return 12u32;
    }
    if (lost != 0) {
        return 19u32;
    }
    return ((if (ok != 0) { 0i32 } else { 17i32 }) as u32);
}

static mut g_launchError: u32 = 0;

unsafe fn elevated(mut window: *mut u8, mut c: *mut Card, mut stop: *mut *mut u8, mut ready: *mut *mut u8, mut mode_arg: u32, mut lan: *mut Card, mut resume: i32) -> *mut u8 {
    g_launchError = 0u32;
    let mut path: [u16; 1024] = unsafe { core::mem::zeroed::<[u16; 1024]>() };
    let mut args: [u16; 180] = utf16::<180>("--restore");
    let mut name: [u16; 96] = unsafe { core::mem::zeroed::<[u16; 96]>() };
    let mut n: u32 = GetModuleFileNameW(core::ptr::null_mut::<u8>(), (&raw mut path as *mut u16), (((2048u64 / 2u64) as i32) as u32));
    if (!((n != 0)) || (n >= (((2048u64 / 2u64) as i32) as u32))) {
        return core::ptr::null_mut::<u8>();
    }
    if !(c).is_null() {
        let mut pid: u32 = GetCurrentProcessId();
        evname((&raw mut name as *mut u16), pid, 0i32);
        (*stop) = CreateEventW(core::ptr::null_mut::<u8>(), 1i32, 0i32, (&raw mut name as *mut u16));
        if (!(!((*stop)).is_null()) || (GetLastError() == 183u32)) {
            return core::ptr::null_mut::<u8>();
        }
        evname((&raw mut name as *mut u16), pid, 1i32);
        (*ready) = CreateEventW(core::ptr::null_mut::<u8>(), 1i32, 0i32, (&raw mut name as *mut u16));
        if (!(!((*ready)).is_null()) || (GetLastError() == 183u32)) {
            return core::ptr::null_mut::<u8>();
        }
        if ((two_links((mode_arg as i32)) != 0) && !(lan).is_null()) {
            wsprintfW((&raw mut args as *mut u16), (if (resume != 0) { w!("--resume %u %s %u %u %s %u") } else { w!("--apply %u %s %u %u %s %u") }), pid, (&raw mut (*c).guid as *mut u16), (*c).mask, mode_arg, (&raw mut (*lan).guid as *mut u16), (*lan).mask);
        } else {
            wsprintfW((&raw mut args as *mut u16), (if (resume != 0) { w!("--resume %u %s %u %u") } else { w!("--apply %u %s %u %u") }), pid, (&raw mut (*c).guid as *mut u16), (*c).mask, mode_arg);
        }
        if ((has_filters((mode_arg as i32)) != 0) && (g_edgeEnabled != 0)) {
            let mut k: i32 = 0i32;
            while (args[k as usize] != 0) {
                k += 1;
            }
            if ((k + 8i32) > ((360u64 / 2u64) as i32)) {
                return core::ptr::null_mut::<u8>();
            }
            wcopy(((&raw mut args as *mut u16)).wrapping_offset((k as isize)), (((360u64 / 2u64) as i32) - k), w!(" --edge"));
        }
    }
    let mut e: Exec = Exec { cb: 112u32, flags: (((64i32 | 256i32) | 1024i32) as u32), win: window, verb: w!("runas"), file: (&raw mut path as *mut u16), args: (&raw mut args as *mut u16), show: 0i32, ..unsafe { core::mem::zeroed::<Exec>() } };
    let mut started: i32 = ((CoInitializeEx(core::ptr::null_mut::<u8>(), ((2i32 | 4i32) as u32)) >= 0i32) as i32);
    let mut ok: i32 = ShellExecuteExW((&raw mut e));
    if !((ok != 0)) {
        g_launchError = GetLastError();
    }
    if (started != 0) {
        CoUninitialize();
    }
    return (if (ok != 0) { e.proc } else { core::ptr::null_mut::<u8>() });
}

unsafe fn decimal(mut s: *mut u16) -> u32 {
    let mut n: u64 = 0u64;
    while ((*s) != 0) {
        if ((((*s) as i32) < 48i32) || (((*s) as i32) > 57i32)) {
            return 0u32;
        }
        n = (((n * 10u64) + ((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as u64)) - 48u64);
        if (n > 4294967295u64) {
            return 0u32;
        }
    }
    return (n as u32);
}
