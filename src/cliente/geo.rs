#[repr(C)]
#[derive(Copy, Clone)]
struct GeoLookup {
    ip: [i8; 64],
    out: [i8; 3],
    epoch: u64,
    self_: i32,
}
const _: () = assert!(core::mem::size_of::<GeoLookup>() == 88);

unsafe fn public_ip(mut ip: *mut i8) -> i32 {
    let mut b: [u8; 16] = unsafe { core::mem::zeroed::<[u8; 16]>() };
    let mut af: i32 = parseip(ip, (&raw mut b as *mut u8));
    if (af == 4i32) {
        if (((!((b[0usize] != 0)) || ((b[0usize] as i32) == 10i32)) || ((b[0usize] as i32) == 127i32)) || ((b[0usize] as i32) >= 224i32)) {
            return 0i32;
        }
        if ((((b[0usize] as i32) == 100i32) && ((b[1usize] as i32) >= 64i32)) && ((b[1usize] as i32) <= 127i32)) {
            return 0i32;
        }
        if (((b[0usize] as i32) == 169i32) && ((b[1usize] as i32) == 254i32)) {
            return 0i32;
        }
        if ((((b[0usize] as i32) == 172i32) && ((b[1usize] as i32) >= 16i32)) && ((b[1usize] as i32) <= 31i32)) {
            return 0i32;
        }
        if (((b[0usize] as i32) == 192i32) && ((((b[1usize] as i32) == 168i32) || (((b[1usize] as i32) == 0i32) && (((b[2usize] as i32) == 0i32) || ((b[2usize] as i32) == 2i32)))) || (((b[1usize] as i32) == 88i32) && ((b[2usize] as i32) == 99i32)))) {
            return 0i32;
        }
        if (((b[0usize] as i32) == 198i32) && ((((b[1usize] as i32) == 18i32) || ((b[1usize] as i32) == 19i32)) || (((b[1usize] as i32) == 51i32) && ((b[2usize] as i32) == 100i32)))) {
            return 0i32;
        }
        if ((((b[0usize] as i32) == 203i32) && ((b[1usize] as i32) == 0i32)) && ((b[2usize] as i32) == 113i32)) {
            return 0i32;
        }
        return 1i32;
    }
    if ((af != 6i32) || (((b[0usize] as i32) & 224i32) != 32i32)) {
        return 0i32;
    }
    if (((b[0usize] as i32) == 32i32) && (((b[1usize] as i32) == 2i32) || (((b[1usize] as i32) == 1i32) && ((((b[2usize] as i32) == 13i32) && ((b[3usize] as i32) == 184i32)) || ((b[2usize] as i32) < 2i32))))) {
        return 0i32;
    }
    if (((b[0usize] as i32) == 63i32) && (((b[1usize] as i32) & 240i32) == 240i32)) {
        return 0i32;
    }
    return 1i32;
}

unsafe fn space_skip(mut p: *mut i8) -> *mut i8 {
    while ((((((*p) as i32) == 32i32) || (((*p) as i32) == 13i32)) || (((*p) as i32) == 10i32)) || (((*p) as i32) == 9i32)) {
        p = p.wrapping_add(1);
    }
    return p;
}

unsafe fn geo_json(mut text_arg: *mut i8, mut out: *mut i8) -> i32 {
    let mut p: *mut i8 = space_skip(text_arg);
    if (((*p) as i32) != 123i32) {
        return 0i32;
    }
    {
        while ((*p) != 0) {
            if (begins(p, cstr!("\"country\"")) != 0) {
                p = space_skip((p).wrapping_offset((9isize)));
                if (((*p) as i32) != 58i32) {
                    return 0i32;
                }
                p = space_skip((p).wrapping_offset((1isize)));
                if ((((((((*(p).wrapping_offset(0isize)) as i32) != 34i32) || (((*(p).wrapping_offset(1isize)) as i32) < 65i32)) || (((*(p).wrapping_offset(1isize)) as i32) > 90i32)) || (((*(p).wrapping_offset(2isize)) as i32) < 65i32)) || (((*(p).wrapping_offset(2isize)) as i32) > 90i32)) || (((*(p).wrapping_offset(3isize)) as i32) != 34i32)) {
                    return 0i32;
                }
                (*(out).wrapping_offset(0isize)) = (*(p).wrapping_offset(1isize));
                (*(out).wrapping_offset(1isize)) = (*(p).wrapping_offset(2isize));
                (*(out).wrapping_offset(2isize)) = 0i8;
                return 1i32;
            }
            p = p.wrapping_add(1);
        }
    }
    return 0i32;
}

static mut g_lookup: GeoLookup = unsafe { core::mem::zeroed::<GeoLookup>() };

static mut g_geoThread: *mut u8 = core::ptr::null_mut();

unsafe extern "C" fn lookup_worker(mut arg: *mut u8) -> u32 {
    let mut g: *mut GeoLookup = (arg as *mut GeoLookup);
    if (!(((*g).self_ != 0)) && !((public_ip((&raw mut (*g).ip as *mut i8)) != 0))) {
        return 1u32;
    }
    let mut path: [u16; 70] = [47u16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    if !(((*g).self_ != 0)) {
        wide(((&raw mut path as *mut u16)).wrapping_offset((1isize)), 69i32, (&raw mut (*g).ip as *mut i8));
    }
    let mut http: *mut u8 = WinHttpOpen(w!("BrisaDNS/0.10"), 1u32, core::ptr::null_mut::<u16>(), core::ptr::null_mut::<u16>(), 0u32);
    let mut conn: *mut u8 = core::ptr::null_mut::<u8>();
    let mut req: *mut u8 = core::ptr::null_mut::<u8>();
    let mut ok: u32 = 0u32;
    let mut status: u32 = 0u32;
    let mut sz: u32 = 4u32;
    let mut policy: u32 = 0u32;
    if (!(http).is_null() && (WinHttpSetTimeouts(http, 3500i32, 3500i32, 3500i32, 3500i32) != 0)) {
        conn = WinHttpConnect(http, w!("api.country.is"), 443u16, 0u32);
    }
    if !(conn).is_null() {
        req = WinHttpOpenRequest(conn, w!("GET"), (&raw mut path as *mut u16), core::ptr::null_mut::<u16>(), core::ptr::null_mut::<u16>(), core::ptr::null_mut::<*mut u16>(), 8388608u32);
    }
    if (((((!(req).is_null() && (WinHttpSetOption(req, 88u32, ((&raw mut policy) as *mut u8), 4u32) != 0)) && (WinHttpSendRequest(req, core::ptr::null_mut::<u16>(), 0u32, core::ptr::null_mut::<u8>(), 0u32, 0u32, 0u64) != 0)) && (WinHttpReceiveResponse(req, core::ptr::null_mut::<u8>()) != 0)) && (WinHttpQueryHeaders(req, 536870931u32, core::ptr::null_mut::<u16>(), ((&raw mut status) as *mut u8), (&raw mut sz), core::ptr::null_mut::<u32>()) != 0)) && (status == 200u32)) {
        let mut body: [i8; 2048] = unsafe { core::mem::zeroed::<[i8; 2048]>() };
        let mut n: u32 = 0u32;
        let mut take: u32 = 0u32;
        while (((n as u64) < (2048u64 - 1u64)) && (WinHttpReadData(req, (((&raw mut body as *mut i8)).wrapping_offset((n as isize)) as *mut u8), (((2048u64 - 1u64) - (n as u64)) as u32), (&raw mut take)) != 0)) {
            if !((take != 0)) {
                body[n as usize] = 0i8;
                ok = (geo_json((&raw mut body as *mut i8), (&raw mut (*g).out as *mut i8)) as u32);
                break;
            }
            n += take;
        }
    }
    if !(req).is_null() {
        WinHttpCloseHandle(req);
    }
    if !(conn).is_null() {
        WinHttpCloseHandle(conn);
    }
    if !(http).is_null() {
        WinHttpCloseHandle(http);
    }
    return ((!((ok != 0)) as i32) as u32);
}
