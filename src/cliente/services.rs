#[repr(C)]
#[derive(Copy, Clone)]
struct Service {
    preset: u32,
    name: [u16; 33],
    url: [u16; 770],
    ips: [u16; 150],
}
const _: () = assert!(core::mem::size_of::<Service>() == 1912);

#[repr(C)]
#[derive(Copy, Clone)]
struct ServiceList {
    version: u32,
    count: u32,
    rows: [Service; 24],
}
const _: () = assert!(core::mem::size_of::<ServiceList>() == 45896);

#[repr(C)]
#[derive(Copy, Clone)]
struct ChangeDNSState {
    thread: *mut u8,
    active: i32,
    ok: i32,
    ms: i32,
    deadline: u64,
    candidate: Plan,
    item: Service,
}
const _: () = assert!(core::mem::size_of::<ChangeDNSState>() == 273216);

static mut g_book: ServiceList = unsafe { core::mem::zeroed::<ServiceList>() };

static mut g_bookLocked: i32 = 0;

static mut g_editing: i32 = (-1i32);

static mut g_quickOffset: i32 = 0;

static mut g_activeService: i32 = (-1i32);

static mut g_changeDNS: ChangeDNSState = unsafe { core::mem::zeroed::<ChangeDNSState>() };

unsafe fn valid_label(mut s: *mut u16) -> i32 {
    let mut n: i32 = 0i32;
    while ((n < 33i32) && (((*(s).wrapping_offset(n as isize)) as i32) != 0)) {
        let mut c: u16 = (*(s).wrapping_offset(({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize));
        if ((((((c as i32) < 32i32) || ((c as i32) == 127i32)) || ((c as i32) == 38i32)) || ((c as i32) == 8238i32)) || (((c as i32) >= 8294i32) && ((c as i32) <= 8297i32))) {
            return 0i32;
        }
    }
    return (((((n > 0i32) && (n < 33i32)) && (((*(s).wrapping_offset(0isize)) as i32) != 32i32)) && (((*(s).wrapping_offset((n - 1i32) as isize)) as i32) != 32i32)) as i32);
}

unsafe fn same_label(mut a: *mut u16, mut b: *mut u16) -> i32 {
    while ((((*a) as i32) != 0) && (lower(((*a) as i32)) == lower(((*b) as i32)))) {
        a = a.wrapping_add(1);
        b = b.wrapping_add(1);
    }
    return ((!(((*a) != 0)) && !(((*b) != 0))) as i32);
}

unsafe fn service_endpoint(mut s: *mut Service, mut e: *mut Endpoint) -> i32 {
    let mut url: [i8; 770] = unsafe { core::mem::zeroed::<[i8; 770]>() };
    let mut ips: [i8; 150] = unsafe { core::mem::zeroed::<[i8; 150]>() };
    return (((((((((*s).preset < (((4256u64 / 304u64) as i32) as u32)) && !(((*s).url[769usize] != 0))) && !(((*s).ips[149usize] != 0))) && (to_ascii_text((&raw mut url as *mut i8), 770i32, (&raw mut (*s).url as *mut u16)) != 0)) && (to_ascii_text((&raw mut ips as *mut i8), 150i32, (&raw mut (*s).ips as *mut u16)) != 0)) && (endpoint(e, (&raw mut url as *mut i8), (&raw mut ips as *mut i8)) != 0)) && (((*e).proto != PLAIN) || ((*e).port != 5354i32))) as i32);
}

unsafe fn service_index(mut b: *mut ServiceList, mut url: *mut u16, mut ips: *mut u16) -> i32 {
    {
        let mut i: u32 = 0u32;
        while (i < (*b).count) {
            if ((weq((&raw mut (*b).rows[i as usize].url as *mut u16), url) != 0) && (weq((&raw mut (*b).rows[i as usize].ips as *mut u16), ips) != 0)) {
                return (i as i32);
            }
            i += 1;
        }
    }
    return (-1i32);
}

unsafe fn valid_book(mut b: *mut ServiceList) -> i32 {
    if (((*b).version != 1u32) || ((*b).count > 24u32)) {
        return 0i32;
    }
    {
        let mut j: u32 = 0u32;
        while (j < (*b).count) {
            {
                let mut s: *mut Service = ((&raw mut (*b).rows as *mut Service)).wrapping_offset((j as isize));
                let mut e: Endpoint = unsafe { core::mem::zeroed::<Endpoint>() };
                if (!((valid_label((&raw mut (*s).name as *mut u16)) != 0)) || !((service_endpoint(s, (&raw mut e)) != 0))) {
                    return 0i32;
                }
                {
                    let mut i: u32 = 0u32;
                    while (i < j) {
                        {
                            let mut other: *mut Service = ((&raw mut (*b).rows as *mut Service)).wrapping_offset((i as isize));
                            if ((same_label((&raw mut (*s).name as *mut u16), (&raw mut (*other).name as *mut u16)) != 0) || ((weq((&raw mut (*s).url as *mut u16), (&raw mut (*other).url as *mut u16)) != 0) && (weq((&raw mut (*s).ips as *mut u16), (&raw mut (*other).ips as *mut u16)) != 0))) {
                                return 0i32;
                            }
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    return 1i32;
}

unsafe fn place_service(mut b: *mut ServiceList, mut index: i32, mut s: *mut Service) -> i32 {
    if (((index < (-1i32)) || (index >= ((*b).count as i32))) || ((*b).count > 24u32)) {
        return 0i32;
    }
    if (index < 0i32) {
        if ((*b).count == 24u32) {
            return 0i32;
        }
        index = (({ let __at = &raw mut (*b).count; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as i32);
    }
    {
        let mut i: i32 = index;
        while (i > 0i32) {
            (*b).rows[i as usize] = (*b).rows[(i - 1i32) as usize];
            i -= 1;
        }
    }
    (*b).rows[0usize] = (*s);
    return valid_book(b);
}

unsafe fn remove_service(mut b: *mut ServiceList, mut index: i32) -> i32 {
    if (((index < 0i32) || (index >= ((*b).count as i32))) || ((*b).count > 24u32)) {
        return 0i32;
    }
    {
        let mut i: i32 = index;
        while ((i + 1i32) < ((*b).count as i32)) {
            (*b).rows[i as usize] = (*b).rows[(i + 1i32) as usize];
            i += 1;
        }
    }
    zero((((&raw mut (*b).rows as *mut Service)).wrapping_offset((({ let __at = &raw mut (*b).count; let __old = *__at; *__at = __old.wrapping_sub(1); *__at }) as isize)) as *mut u8), ((core::mem::size_of::<Service>() as u64) as i32));
    return 1i32;
}

unsafe fn store_book(mut b: *mut ServiceList) -> i32 {
    if ((g_bookLocked != 0) || !((valid_book(b) != 0))) {
        return 0i32;
    }
    let mut plain: Blob = Blob { n: 45896u32, ptr: (b as *mut u8) };
    let mut cipher: Blob = unsafe { core::mem::zeroed::<Blob>() };
    if !((CryptProtectData((&raw mut plain), w!("Brisa DNS"), core::ptr::null_mut::<Blob>(), core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), 1u32, (&raw mut cipher)) != 0)) {
        return 0i32;
    }
    let mut ok: i32 = putval((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("ServicosDNS1"), cipher.ptr, cipher.n, 0i32);
    LocalFree(cipher.ptr);
    if (ok != 0) {
        g_book = (*b);
    }
    return ok;
}

unsafe fn init_book(mut hasPrefs: i32) {
    let mut temp: [u8; 65536] = unsafe { core::mem::zeroed::<[u8; 65536]>() };
    let mut n: u32 = 65536u32;
    let mut result: i32 = RegGetValueW((((2147483649u32 as i32) as i64) as usize as *mut u8), w!("Software\\BrisaDNS"), w!("ServicosDNS1"), 8u32, core::ptr::null_mut::<u32>(), (&raw mut temp as *mut u8), (&raw mut n));
    if !((result != 0)) {
        let mut cipher: Blob = Blob { n: n, ptr: (&raw mut temp as *mut u8) };
        let mut plain: Blob = unsafe { core::mem::zeroed::<Blob>() };
        if (CryptUnprotectData((&raw mut cipher), core::ptr::null_mut::<*mut u16>(), core::ptr::null_mut::<Blob>(), core::ptr::null_mut::<u8>(), core::ptr::null_mut::<u8>(), 1u32, (&raw mut plain)) != 0) {
            let mut ok: i32 = ((((plain.n as u64) == 45896u64) && (valid_book((plain.ptr as *mut ServiceList)) != 0)) as i32);
            if (ok != 0) {
                bytes(((&raw mut g_book) as *mut u8), plain.ptr, 45896i32);
            }
            LocalFree(plain.ptr);
            if (ok != 0) {
                return ;
            }
        }
    }
    g_bookLocked = (((result != 2i32) && (result != 3i32)) as i32);
    zero(((&raw mut g_book) as *mut u8), 45896i32);
    g_book.version = 1u32;
    let mut names: [*mut u16; 5] = [w!("Cloudflare"), w!("AdGuard"), w!("Quad9"), w!("Google"), w!("Control D")];
    {
        let mut i: i32 = 0i32;
        while (i < ((40u64 / 8u64) as i32)) {
            {
                let mut s: *mut Service = (&raw mut g_book.rows[({ let __at = &raw mut g_book.count; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize]);
                (*s).preset = (i as u32);
                wcopy((&raw mut (*s).name as *mut u16), 33i32, names[i as usize]);
                wide((&raw mut (*s).url as *mut u16), 770i32, (&raw mut g_presets[i as usize].url as *mut i8));
                wide((&raw mut (*s).ips as *mut u16), 150i32, (&raw mut g_presets[i as usize].ips as *mut i8));
            }
            i += 1;
        }
    }
    if (((hasPrefs != 0) && !((g_bookLocked != 0))) && (service_index((&raw mut g_book), (&raw mut g_prefs.url as *mut u16), (&raw mut g_prefs.ips as *mut u16)) < 0i32)) {
        let mut first: ServiceList = g_book;
        let mut s: Service = Service { preset: g_prefs.idx, ..unsafe { core::mem::zeroed::<Service>() } };
        wcopy((&raw mut s.name as *mut u16), 33i32, w!("Meu DNS"));
        wcopy((&raw mut s.url as *mut u16), 770i32, (&raw mut g_prefs.url as *mut u16));
        wcopy((&raw mut s.ips as *mut u16), 150i32, (&raw mut g_prefs.ips as *mut u16));
        if ((place_service((&raw mut first), (-1i32), (&raw mut s)) != 0) && !((store_book((&raw mut first)) != 0))) {
            say(w!("Seu DNS está preservado em Servidores. Salve uma cópia em Meus DNS."), 1i32);
        }
    }
}

unsafe fn can_change() -> i32 {
    return ((((((!((g_leaving != 0)) && !((g_loginPending != 0))) && !((g_changeDNS.active != 0))) && !(!(g_diagThread).is_null())) && !(!(g_geoThread).is_null())) && ((g_state == IDLE) || (((g_state == ONLINE) && !((is_paused() != 0))) && !((g_firstPath != 0))))) as i32);
}

unsafe fn sync_active() {
    let mut url: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    let mut ips: [u16; 150] = unsafe { core::mem::zeroed::<[u16; 150]>() };
    if !((read_address(URL, (&raw mut url as *mut u16)) != 0)) {
        g_activeService = (-1i32);
        return ;
    }
    GetWindowTextW(g_ctrl[IPS as usize], (&raw mut ips as *mut u16), 150i32);
    g_activeService = service_index((&raw mut g_book), (&raw mut url as *mut u16), (&raw mut ips as *mut u16));
}

unsafe fn quick_labels() {
    if (g_quickOffset >= (g_book.count as i32)) {
        g_quickOffset = 0i32;
    }
    {
        let mut k: i32 = 0i32;
        while (k < 4i32) {
            {
                let mut i: i32 = (g_quickOffset + k);
                SetWindowTextW(g_ctrl[(QUICK1 + k) as usize], (if (i < (g_book.count as i32)) { (&raw mut g_book.rows[i as usize].name as *mut u16) } else { w!("") }));
            }
            k += 1;
        }
    }
}
