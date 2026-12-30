#[repr(C)]
#[derive(Copy, Clone)]
struct Set {
    n: u32,
    s: [u64; 64],
}
const _: () = assert!(core::mem::size_of::<Set>() == 520);

#[repr(C)]
#[derive(Copy, Clone)]
struct Address {
    af: u16,
    port: [u8; 2],
    data: [u8; 24],
}
const _: () = assert!(core::mem::size_of::<Address>() == 28);

#[repr(C)]
#[derive(Copy, Clone)]
struct Freshness {
    age: i32,
    life: i32,
}
const _: () = assert!(core::mem::size_of::<Freshness>() == 8);

#[repr(C)]
#[derive(Copy, Clone)]
struct Result {
    name: [i8; 256],
    ip: [i8; 64],
    type_: i32,
    code: i32,
    dest: i32,
    ms: i32,
    proto: i32,
    backup: i32,
    block: i32,
    ede: i32,
    cached: i32,
    internal: i32,
    provider: i32,
    sign: i32,
    v4hint: i32,
}
const _: () = assert!(core::mem::size_of::<Result>() == 372);
const _: () = assert!(core::mem::offset_of!(Result, name) == 0);
const _: () = assert!(core::mem::offset_of!(Result, ip) == 256);
const _: () = assert!(core::mem::offset_of!(Result, type_) == 320);
const _: () = assert!(core::mem::offset_of!(Result, code) == 324);
const _: () = assert!(core::mem::offset_of!(Result, dest) == 328);
const _: () = assert!(core::mem::offset_of!(Result, ms) == 332);
const _: () = assert!(core::mem::offset_of!(Result, proto) == 336);
const _: () = assert!(core::mem::offset_of!(Result, backup) == 340);
const _: () = assert!(core::mem::offset_of!(Result, block) == 344);
const _: () = assert!(core::mem::offset_of!(Result, ede) == 348);
const _: () = assert!(core::mem::offset_of!(Result, cached) == 352);
const _: () = assert!(core::mem::offset_of!(Result, internal) == 356);
const _: () = assert!(core::mem::offset_of!(Result, provider) == 360);
const _: () = assert!(core::mem::offset_of!(Result, sign) == 364);
const _: () = assert!(core::mem::offset_of!(Result, v4hint) == 368);

unsafe fn now() -> u64 {
    return GetTickCount64();
}

unsafe fn deadline(mut s: u64, mut ms: i32) -> i32 {
    return ((!((setsockopt(s, 65535i32, 4101i32, ((&raw mut ms) as *mut u8), 4i32) != 0)) && !((setsockopt(s, 65535i32, 4102i32, ((&raw mut ms) as *mut u8), 4i32) != 0))) as i32);
}

unsafe fn dial(mut s: u64, mut addr: *mut u8, mut n: i32) -> i32 {
    let mut nb: u32 = 1u32;
    if (ioctlsocket(s, (2147772030u32 as i32), (&raw mut nb)) != 0) {
        return 0i32;
    }
    if (connect(s, addr, n) != 0) {
        if (WSAGetLastError() != 10035i32) {
            return 0i32;
        }
        let mut tv: [i32; 2] = [2i32, 0i32];
        let mut wr: Set = Set { n: 1u32, s: [s, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] };
        let mut ex: Set = wr;
        if (((select(0i32, core::ptr::null_mut::<Set>(), (&raw mut wr), (&raw mut ex), (&raw mut tv as *mut i32)) != 1i32) || !((wr.n != 0))) || (ex.n != 0)) {
            return 0i32;
        }
    }
    nb = 0u32;
    return (!((ioctlsocket(s, (2147772030u32 as i32), (&raw mut nb)) != 0)) as i32);
}

unsafe fn parseip(mut ip: *mut i8, mut raw: [u8; 16]) -> i32 {
    zero((&raw mut raw as *mut u8), 16i32);
    if (inet_pton(2i32, ip, (&raw mut raw as *mut u8)) == 1i32) {
        return 4i32;
    }
    if (inet_pton(23i32, ip, (&raw mut raw as *mut u8)) == 1i32) {
        return 6i32;
    }
    return 0i32;
}

unsafe fn address(mut a: *mut Address, mut ip: *mut i8, mut port: i32) -> i32 {
    let mut b: [u8; 16] = unsafe { core::mem::zeroed::<[u8; 16]>() };
    let mut kind: i32 = parseip(ip, (&raw mut b as *mut u8));
    if !((kind != 0)) {
        return 0i32;
    }
    zero((a as *mut u8), 28i32);
    (*a).af = ((if (kind == 4i32) { 2i32 } else { 23i32 }) as u16);
    put((&raw mut (*a).port as *mut u8), port);
    bytes(((&raw mut (*a).data as *mut u8)).wrapping_offset(((if (kind == 4i32) { 0i32 } else { 4i32 }) as isize)), (&raw mut b as *mut u8), (if (kind == 4i32) { 4i32 } else { 16i32 }));
    return (if (kind == 4i32) { 16i32 } else { 28i32 });
}

unsafe fn sendall(mut fd: u64, mut s: *mut u8, mut n: i32) -> i32 {
    while (n > 0i32) {
        let mut k: i32 = send(fd, s, n, 0i32);
        if (k <= 0i32) {
            return 0i32;
        }
        n -= k;
        ({ let __slot = &raw mut s; *__slot = (*__slot).wrapping_offset((k as isize)); *__slot });
    }
    return 1i32;
}

unsafe fn receive(mut fd: u64, mut d: *mut u8, mut n: i32) -> i32 {
    let mut t: u64 = now();
    while (n > 0i32) {
        if ((now() - t) > 4000u64) {
            return 0i32;
        }
        let mut k: i32 = recv(fd, d, n, 0i32);
        if (k <= 0i32) {
            return 0i32;
        }
        n -= k;
        ({ let __slot = &raw mut d; *__slot = (*__slot).wrapping_offset((k as isize)); *__slot });
    }
    return 1i32;
}

unsafe fn local_socket(mut v6: i32, mut tcp: i32, mut port: i32) -> u64 {
    let mut a: Address = unsafe { core::mem::zeroed::<Address>() };
    let mut n: i32 = address((&raw mut a), (if (v6 != 0) { cstr!("::1") } else { cstr!("127.0.0.1") }), port);
    let mut s: u64 = socket((a.af as i32), (if (tcp != 0) { 1i32 } else { 2i32 }), 0i32);
    if (s == ((-1i32) as u64)) {
        return ((-1i32) as u64);
    }
    let mut on: i32 = 1i32;
    if (setsockopt(s, 65535i32, (-5i32), ((&raw mut on) as *mut u8), 4i32) != 0) {
        closesocket(s);
        return ((-1i32) as u64);
    }
    if ((bind(s, ((&raw mut a) as *mut u8), n) != 0) || ((tcp != 0) && (listen(s, 64i32) != 0))) {
        closesocket(s);
        return ((-1i32) as u64);
    }
    return s;
}

unsafe fn findcr(mut b: *mut u8, mut i: i32, mut n: i32) -> i32 {
    while ((i + 1i32) < n) {
        if !(((*(b).wrapping_offset(i as isize)) != 0)) {
            return (-2i32);
        }
        if ((((*(b).wrapping_offset(i as isize)) as i32) == 13i32) && (((*(b).wrapping_offset((i + 1i32) as isize)) as i32) == 10i32)) {
            return i;
        }
        i += 1;
    }
    return (-1i32);
}

unsafe fn http_body(mut b: *mut u8, mut n: i32, mut out: *mut u8, mut eof: i32) -> i32 {
    let mut i: i32 = 0i32;
    let mut end: i32 = 0;
    let mut l: i32 = (-1i32);
    let mut chunks: i32 = 0i32;
    let mut ct: i32 = 0i32;
    let mut line: [i8; 2048] = unsafe { core::mem::zeroed::<[i8; 2048]>() };
    loop {
        if (i > 16384i32) {
            return (-1i32);
        }
        end = findcr(b, i, n);
        if (end == (-1i32)) {
            return (if (eof != 0) { (-1i32) } else { 0i32 });
        }
        if ((end < 0i32) || !((slice((&raw mut line as *mut i8), 2048i32, ((b as *mut i8)).wrapping_offset((i as isize)), (end - i)) != 0))) {
            return (-1i32);
        }
        if (end == i) {
            i += 2i32;
            break;
        }
        if (i == 0i32) {
            if (!((begins((&raw mut line as *mut i8), cstr!("HTTP/1.1 200 ")) != 0)) && !((begins((&raw mut line as *mut i8), cstr!("HTTP/1.0 200 ")) != 0))) {
                return (-1i32);
            }
        } else {
            let mut s: *mut i8 = (&raw mut line as *mut i8);
            while ((((*s) as i32) != 0) && (((*s) as i32) != 58i32)) {
                s = s.wrapping_add(1);
            }
            if !(((*s) != 0)) {
                return (-1i32);
            }
            (*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) = 0i8;
            while ((((*s) as i32) == 32i32) || (((*s) as i32) == 9i32)) {
                s = s.wrapping_add(1);
            }
            if (same((&raw mut line as *mut i8), cstr!("content-length")) != 0) {
                if ((l >= 0i32) || !(((*s) != 0))) {
                    return (-1i32);
                }
                l = 0i32;
                while ((*s) != 0) {
                    if ((((*s) as i32) < 48i32) || (((*s) as i32) > 57i32)) {
                        return (-1i32);
                    }
                    l = (((l * 10i32) + ((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i32)) - 48i32);
                    if (l > 65535i32) {
                        return (-1i32);
                    }
                }
            } else {
                if (same((&raw mut line as *mut i8), cstr!("transfer-encoding")) != 0) {
                    if !((same(s, cstr!("chunked")) != 0)) {
                        return (-1i32);
                    }
                    chunks = 1i32;
                } else {
                    if (same((&raw mut line as *mut i8), cstr!("content-type")) != 0) {
                        if !((begins(s, cstr!("application/dns-message")) != 0)) {
                            return (-1i32);
                        }
                        if (((((*(s).wrapping_offset(23isize)) as i32) != 0) && (((*(s).wrapping_offset(23isize)) as i32) != 59i32)) && (((*(s).wrapping_offset(23isize)) as i32) != 32i32)) {
                            return (-1i32);
                        }
                        ct = 1i32;
                    }
                }
            }
        }
        i = (end + 2i32);
    }
    if (!((ct != 0)) || ((chunks != 0) && (l >= 0i32))) {
        return (-1i32);
    }
    if !((chunks != 0)) {
        if (l < 0i32) {
            if !((eof != 0)) {
                return 0i32;
            }
            l = (n - i);
        }
        if ((l < 12i32) || (l > 65535i32)) {
            return (-1i32);
        }
        if ((n - i) < l) {
            return (if (eof != 0) { (-1i32) } else { 0i32 });
        }
        bytes(out, (b).wrapping_offset((i as isize)), l);
        return l;
    }
    let mut w: i32 = 0i32;
    {
        let mut j: i32 = 0i32;
        while (j < 512i32) {
            {
                end = findcr(b, i, n);
                if (end == (-1i32)) {
                    return (if (eof != 0) { (-1i32) } else { 0i32 });
                }
                if (((end <= i) || ((end - i) > 128i32)) || (((*(b).wrapping_offset(i as isize)) as i32) == 59i32)) {
                    return (-1i32);
                }
                let mut m: i32 = 0i32;
                while ((i < end) && (((*(b).wrapping_offset(i as isize)) as i32) != 59i32)) {
                    let mut c: i32 = lower(((*(b).wrapping_offset(({ let __at = &raw mut i; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) as i32));
                    if ((c >= 48i32) && (c <= 57i32)) {
                        m = (((16i32 * m) + c) - 48i32);
                    } else {
                        if ((c >= 97i32) && (c <= 102i32)) {
                            m = ((((16i32 * m) + c) - 97i32) + 10i32);
                        } else {
                            return (-1i32);
                        }
                    }
                    if (m > (65535i32 - w)) {
                        return (-1i32);
                    }
                }
                i = (end + 2i32);
                if ((n - i) < (m + 2i32)) {
                    return (if (eof != 0) { (-1i32) } else { 0i32 });
                }
                if ((((*(b).wrapping_offset((i + m) as isize)) as i32) != 13i32) || (((*(b).wrapping_offset(((i + m) + 1i32) as isize)) as i32) != 10i32)) {
                    return (-1i32);
                }
                if !((m != 0)) {
                    return (if (w < 12i32) { (-1i32) } else { w });
                }
                bytes((out).wrapping_offset((w as isize)), (b).wrapping_offset((i as isize)), m);
                i += (m + 2i32);
                w += m;
            }
            j += 1;
        }
    }
    return (-1i32);
}

unsafe fn header_seconds(mut d: *mut i8) -> i32 {
    while ((((*d) as i32) == 32i32) || (((*d) as i32) == 9i32)) {
        d = d.wrapping_add(1);
    }
    let mut t: i32 = 0i32;
    if ((((*d) as i32) < 48i32) || (((*d) as i32) > 57i32)) {
        return (-1i32);
    }
    while ((((*d) as i32) >= 48i32) && (((*d) as i32) <= 57i32)) {
        if (t > 100000000i32) {
            return (-1i32);
        }
        t = (((t * 10i32) + ((*({ let __at = &raw mut d; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i32)) - 48i32);
    }
    while ((((*d) as i32) == 32i32) || (((*d) as i32) == 9i32)) {
        d = d.wrapping_add(1);
    }
    return (if ((((*d) as i32) != 0) && (((*d) as i32) != 44i32)) { (-1i32) } else { t });
}

unsafe fn http_age(mut b: *mut u8, mut n: i32) -> Freshness {
    let mut h: Freshness = Freshness { age: 0i32, life: 2147483647i32 };
    let mut seen: i32 = 0i32;
    {
        let mut i: i32 = 0i32;
        while (i < n) {
            {
                let mut end: i32 = findcr(b, i, n);
                if (end < i) {
                    break;
                }
                if (i == end) {
                    return h;
                }
                let mut line: [i8; 2048] = unsafe { core::mem::zeroed::<[i8; 2048]>() };
                if !((slice((&raw mut line as *mut i8), 2048i32, ((b as *mut i8)).wrapping_offset((i as isize)), (end - i)) != 0)) {
                    break;
                }
                if (begins((&raw mut line as *mut i8), cstr!("age:")) != 0) {
                    let mut t: i32 = header_seconds(((&raw mut line as *mut i8)).wrapping_offset((4isize)));
                    if ((t < 0i32) || (({ let __at = &raw mut seen; let __old = *__at; *__at = __old.wrapping_add(1); __old }) != 0)) {
                        break;
                    }
                    h.age = t;
                }
                if (begins((&raw mut line as *mut i8), cstr!("cache-control:")) != 0) {
                    {
                        let mut s: *mut i8 = ((&raw mut line as *mut i8)).wrapping_offset((14isize));
                        while ((*s) != 0) {
                            {
                                if ((begins(s, cstr!("no-store")) != 0) || (begins(s, cstr!("no-cache")) != 0)) {
                                    h.life = 0i32;
                                }
                                if (begins(s, cstr!("max-age")) != 0) {
                                    let mut t: i32 = (if (((*(s).wrapping_offset(7isize)) as i32) == 61i32) { header_seconds((s).wrapping_offset((8isize))) } else { 0i32 });
                                    h.life = (if (t < 0i32) { 0i32 } else { (if (h.life < t) { h.life } else { t }) });
                                }
                            }
                            s = s.wrapping_add(1);
                        }
                    }
                }
                i = (end + 2i32);
            }
        }
    }
    return Freshness { age: 0i32, life: 0i32 };
}

unsafe fn age_records(mut a: *mut u8, mut m: i32, mut start_arg: i32, mut h: Freshness) {
    if (((((*(a).wrapping_offset(2isize)) as i32) & 2i32) != 0) || (!((h.age != 0)) && (h.life == 2147483647i32))) {
        return ;
    }
    let mut count: i32 = ((word((a).wrapping_offset((6isize))) + word((a).wrapping_offset((8isize)))) + word((a).wrapping_offset((10isize))));
    {
        let mut i: i32 = 0i32;
        while (i < count) {
            {
                let mut o: i32 = skipname(a, m, start_arg);
                if ((o < 0i32) || ((o + 10i32) > m)) {
                    return ;
                }
                if ((word((a).wrapping_offset((o as isize))) != 41i32) && (word((a).wrapping_offset((o as isize))) != 250i32)) {
                    let mut v: *mut u8 = ((a).wrapping_offset((o as isize))).wrapping_offset((4isize));
                    let mut ttl: u32 = (((word(v) as u32) << 16i32) | (word((v).wrapping_offset((2isize))) as u32));
                    ttl = (if (ttl < (h.life as u32)) { ttl } else { (h.life as u32) });
                    ttl = (if (ttl > (h.age as u32)) { (ttl - (h.age as u32)) } else { 0u32 });
                    put(v, ((ttl >> 16i32) as i32));
                    put((v).wrapping_offset((2isize)), (ttl as i32));
                }
                start_arg = ((o + 10i32) + word(((a).wrapping_offset((o as isize))).wrapping_offset((8isize))));
            }
            i += 1;
        }
    }
}

unsafe fn tls_dns(mut t: *mut Tunnel, mut e: *mut Endpoint, mut q: *mut u8, mut n: i32, mut a: *mut u8, mut age: *mut Freshness) -> i32 {
    let mut packet: [u8; 8192] = unsafe { core::mem::zeroed::<[u8; 8192]>() };
    let mut k: i32 = 0i32;
    if ((*e).proto == DOT) {
        put((&raw mut packet as *mut u8), n);
        k = 2i32;
    } else {
        {
            let mut part: *mut i8 = (&raw mut utf8::<6>("POST ") as *mut i8);
            let mut size: i32 = len(part);
            if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                return 0i32;
            }
            bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
            k += size;
        }
        {
            let mut part: *mut i8 = (&raw mut (*e).path as *mut i8);
            let mut size: i32 = len(part);
            if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                return 0i32;
            }
            bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
            k += size;
        }
        {
            let mut part: *mut i8 = (&raw mut utf8::<18>(" HTTP/1.1\r\nHost: ") as *mut i8);
            let mut size: i32 = len(part);
            if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                return 0i32;
            }
            bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
            k += size;
        }
        {
            let mut part: *mut i8 = (&raw mut (*e).host as *mut i8);
            let mut size: i32 = len(part);
            if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                return 0i32;
            }
            bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
            k += size;
        }
        let mut b: [i8; 20] = unsafe { core::mem::zeroed::<[i8; 20]>() };
        if ((*e).port != 443i32) {
            {
                let mut part: *mut i8 = (&raw mut utf8::<2>(":") as *mut i8);
                let mut size: i32 = len(part);
                if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                    return 0i32;
                }
                bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
                k += size;
            }
            number((&raw mut b as *mut i8), (*e).port);
            {
                let mut part: *mut i8 = (&raw mut b as *mut i8);
                let mut size: i32 = len(part);
                if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                    return 0i32;
                }
                bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
                k += size;
            }
        }
        {
            let mut part: *mut i8 = (&raw mut utf8::<91>("\r\nAccept: application/dns-message\r\nContent-Type: application/dns-message\r\nContent-Length: ") as *mut i8);
            let mut size: i32 = len(part);
            if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                return 0i32;
            }
            bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
            k += size;
        }
        number((&raw mut b as *mut i8), n);
        {
            let mut part: *mut i8 = (&raw mut b as *mut i8);
            let mut size: i32 = len(part);
            if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                return 0i32;
            }
            bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
            k += size;
        }
        {
            let mut part: *mut i8 = (&raw mut utf8::<24>("\r\nConnection: close\r\n\r\n") as *mut i8);
            let mut size: i32 = len(part);
            if ((k + size) >= ((8192u64 / 1u64) as i32)) {
                return 0i32;
            }
            bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), (part as *mut u8), size);
            k += size;
        }
    }
    if ((k + n) > ((8192u64 / 1u64) as i32)) {
        return 0i32;
    }
    bytes(((&raw mut packet as *mut u8)).wrapping_offset((k as isize)), q, n);
    if !((tls_write(t, (&raw mut packet as *mut u8), (k + n)) != 0)) {
        return 0i32;
    }
    let mut buf: [u8; 98304] = unsafe { core::mem::zeroed::<[u8; 98304]>() };
    let mut used: i32 = 0i32;
    let mut local_start: u64 = now();
    while ((used < ((98304u64 / 1u64) as i32)) && ((now() - local_start) < 4500u64)) {
        let mut m: i32 = tls_read(t, ((&raw mut buf as *mut u8)).wrapping_offset((used as isize)), (((98304u64 / 1u64) as i32) - used));
        if (m < 0i32) {
            return 0i32;
        }
        used += m;
        if ((*e).proto == DOT) {
            if ((used >= 2i32) && (used >= (word((&raw mut buf as *mut u8)) + 2i32))) {
                let mut l: i32 = word((&raw mut buf as *mut u8));
                bytes(a, ((&raw mut buf as *mut u8)).wrapping_offset((2isize)), l);
                return l;
            }
        } else {
            let mut r: i32 = http_body((&raw mut buf as *mut u8), used, a, (!((m != 0)) as i32));
            if (r != 0) {
                if ((r > 0i32) && !(age).is_null()) {
                    (*age) = http_age((&raw mut buf as *mut u8), used);
                }
                return (if (r < 0i32) { 0i32 } else { r });
            }
        }
        if !((m != 0)) {
            return 0i32;
        }
    }
    return 0i32;
}

unsafe fn route_matches(mut e: *mut Endpoint, mut idx: i32) -> i32 {
    if !(((*e).luid != 0)) {
        return (((*e).pin == 0u32) as i32);
    }
    let mut dest: Address = unsafe { core::mem::zeroed::<Address>() };
    let mut index: u32 = 0u32;
    let mut luid: u64 = 0u64;
    if (!(((*e).pin != 0)) || (address((&raw mut dest), (&raw mut (*e).ip[idx as usize] as *mut i8), (*e).port) != 16i32)) {
        return 0i32;
    }
    return ((((!((GetBestInterfaceEx(((&raw mut dest) as *mut u8), (&raw mut index)) != 0)) && (index == (*e).pin)) && !((ConvertInterfaceIndexToLuid(index, (&raw mut luid)) != 0))) && (luid == (*e).luid)) as i32);
}

unsafe fn resolver_route(mut e: *mut Endpoint, mut mode_arg: i32) -> i32 {
    if ((!(((*e).pin != 0)) || !(((*e).luid != 0))) || !(((*e).ip[0usize][0usize] != 0))) {
        return 0i32;
    }
    let mut first: i32 = route_matches(e, 0i32);
    if ((two_links(mode_arg) != 0) || (mode_arg == GAME_SINGLE)) {
        return (((first != 0) || ((((*(&raw mut (*e).ip[1usize] as *mut i8)) as i32) != 0) && (route_matches(e, 1i32) != 0))) as i32);
    }
    return (((first != 0) && (!(((*(&raw mut (*e).ip[1usize] as *mut i8)) != 0)) || (route_matches(e, 1i32) != 0))) as i32);
}

unsafe fn outgoing_socket(mut fd: u64, mut e: *mut Endpoint, mut idx: i32) -> i32 {
    if !((route_matches(e, idx) != 0)) {
        return 0i32;
    }
    if (((*e).luid != 0) && !(((*e).systemRoute != 0))) {
        let mut networkIndex: u32 = ((*e).pin).swap_bytes();
        return (!((setsockopt(fd, 0i32, 31i32, ((&raw mut networkIndex) as *mut u8), 4i32) != 0)) as i32);
    }
    return 1i32;
}

unsafe fn exchange_age(mut e: *mut Endpoint, mut idx: i32, mut q: *mut u8, mut n: i32, mut a: *mut u8, mut tcp: i32, mut age: *mut Freshness) -> i32 {
    let mut addr: Address = unsafe { core::mem::zeroed::<Address>() };
    let mut sz: i32 = address((&raw mut addr), (&raw mut (*e).ip[idx as usize] as *mut i8), (*e).port);
    if !((sz != 0)) {
        return 0i32;
    }
    let mut plain: i32 = (((*e).proto == PLAIN) as i32);
    let mut fd: u64 = socket((addr.af as i32), (if ((plain != 0) && !((tcp != 0))) { 2i32 } else { 1i32 }), 0i32);
    if (fd == ((-1i32) as u64)) {
        return 0i32;
    }
    let mut m: i32 = 0i32;
    if ((((outgoing_socket(fd, e, idx) != 0) && (deadline(fd, 2500i32) != 0)) && (dial(fd, ((&raw mut addr) as *mut u8), sz) != 0)) && (route_matches(e, idx) != 0)) {
        if !((plain != 0)) {
            let mut t: Tunnel = Tunnel { s: fd, ..unsafe { core::mem::zeroed::<Tunnel>() } };
            if (secure((&raw mut t), (&raw mut (*e).host as *mut i8)) != 0) {
                m = tls_dns((&raw mut t), e, q, n, a, age);
            }
            release((&raw mut t));
        } else {
            if !((tcp != 0)) {
                if (send(fd, q, n, 0i32) == n) {
                    m = recv(fd, a, 65535i32, 0i32);
                }
            } else {
                let mut b: [u8; 2] = unsafe { core::mem::zeroed::<[u8; 2]>() };
                put((&raw mut b as *mut u8), n);
                if ((((sendall(fd, (&raw mut b as *mut u8), 2i32) != 0) && (sendall(fd, q, n) != 0)) && (receive(fd, (&raw mut b as *mut u8), 2i32) != 0)) && (receive(fd, a, word((&raw mut b as *mut u8))) != 0)) {
                    m = word((&raw mut b as *mut u8));
                }
            }
        }
    }
    closesocket(fd);
    return (if (route_matches(e, idx) != 0) { m } else { 0i32 });
}

unsafe fn exchange(mut e: *mut Endpoint, mut idx: i32, mut q: *mut u8, mut n: i32, mut a: *mut u8, mut tcp: i32) -> i32 {
    return exchange_age(e, idx, q, n, a, tcp, core::ptr::null_mut::<Freshness>());
}

static mut g_canaryId: u32 = 0;

static mut g_canarySeen: u32 = 0;

static mut g_trafficPaused: i32 = 0;

unsafe fn canary_name(mut out: [i8; 64], mut id: u32) {
    bytes(((&raw mut out as *mut i8) as *mut u8), (cstr!("brisa-") as *mut u8), 6i32);
    {
        let mut j: i32 = 0i32;
        while (j < 8i32) {
            out[(6i32 + j) as usize] = (*(cstr!("0123456789abcdef")).wrapping_offset(((id >> (j * 4i32)) & 15u32) as isize));
            j += 1;
        }
    }
    bytes(((&raw mut (out + 14i32) as *mut i8) as *mut u8), (cstr!(".example.com") as *mut u8), 13i32);
}

unsafe fn check_canary(mut q: *mut u8, mut f: *mut Question, mut a: *mut u8, mut r: *mut Result) -> i32 {
    let mut id: u32 = core::sync::atomic::AtomicU32::from_ptr((&raw mut g_canaryId)).load(Ordering::Acquire);
    if (!((id != 0)) || ((*f).type_ != 1i32)) {
        return 0i32;
    }
    let mut host: [i8; 64] = unsafe { core::mem::zeroed::<[i8; 64]>() };
    canary_name((&raw mut host as *mut i8), id);
    if !((same((&raw mut host as *mut i8), (&raw mut (*f).name as *mut i8)) != 0)) {
        return 0i32;
    }
    let mut k: i32 = reply(q, f, a, 0i32);
    let mut rr: [u8; 16] = [192u8, 12u8, 0u8, 1u8, 0u8, 1u8, 0u8, 0u8, 0u8, 0u8, 0u8, 4u8, 192u8, 0u8, 2u8, 42u8];
    (*(a).wrapping_offset(7isize)) = 1u8;
    bytes((a).wrapping_offset((k as isize)), (&raw mut rr as *mut u8), 16i32);
    (*r).internal = 1i32;
    core::sync::atomic::AtomicU32::from_ptr((&raw mut g_canarySeen)).store(id, Ordering::Release);
    return (k + 16i32);
}

unsafe fn resolve(mut p: *mut Plan, mut q: *mut u8, mut n: i32, mut a: *mut u8, mut tcp: i32, mut res: *mut Result) -> i32 {
    let mut f: Question = unsafe { core::mem::zeroed::<Question>() };
    zero((res as *mut u8), 372i32);
    if !((question(q, n, (&raw mut f)) != 0)) {
        return 0i32;
    }
    let mut local_start: u64 = now();
    slice((&raw mut (*res).name as *mut i8), ((256u64 / 1u64) as i32), (&raw mut f.name as *mut i8), len((&raw mut f.name as *mut i8)));
    (*res).type_ = f.type_;
    (*res).dest = (if (same((&raw mut f.name as *mut i8), cstr!("probe.brisa.invalid")) != 0) { (-1i32) } else { route(p, (&raw mut f.name as *mut i8)) });
    let mut local: i32 = check_canary(q, (&raw mut f), a, res);
    if (local != 0) {
        return local;
    }
    if ((*res).dest < 0i32) {
        (*res).code = 3i32;
        (*res).block = LOCAL_BLOCK;
        return reply(q, (&raw mut f), a, 3i32);
    }
    if ((*p).mode != 0) {
        (*res).dest = 0i32;
    }
    let mut e: *mut Endpoint = (&raw mut (*p).primary);
    let mut override_: Endpoint = unsafe { core::mem::zeroed::<Endpoint>() };
    if ((*res).dest > 0i32) {
        let mut alt: *mut Preset = (((&raw mut g_presets as *mut Preset)).wrapping_offset(((*res).dest as isize))).wrapping_offset(-(1isize));
        if !((endpoint((&raw mut override_), (&raw mut (*alt).url as *mut i8), (&raw mut (*alt).ips as *mut i8)) != 0)) {
            return 0i32;
        }
        e = (&raw mut override_);
    }
    (*res).proto = (*e).proto;
    if (((((*p).mode != 0) && ((*e).proto == PLAIN)) || (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_trafficPaused)).load(Ordering::Acquire) != 0)) || (((*p).mode >= VPN_FULL) && !((resolver_route(e, (*p).mode) != 0)))) {
        (*res).code = (-2i32);
        return reply(q, (&raw mut f), a, 2i32);
    }
    let mut eligible: i32 = ((((*p).cache != 0) && (cacheable(q, n, (&raw mut f)) != 0)) as i32);
    if (eligible != 0) {
        let mut got: i32 = cached_answer(q, n, a, res, local_start);
        if (got != 0) {
            return (if (!((tcp != 0)) && (got > f.limit)) { reply(q, (&raw mut f), a, 16i32) } else { got });
        }
    }
    let mut request: [u8; 4096] = unsafe { core::mem::zeroed::<[u8; 4096]>() };
    bytes((&raw mut request as *mut u8), q, n);
    if ((*e).proto == DOH) {
        put((&raw mut request as *mut u8), 0i32);
    } else {
        if (((*e).proto == PLAIN) && (BCryptGenRandom(core::ptr::null_mut::<u8>(), (&raw mut request as *mut u8), 2u32, 2u32) != 0i32)) {
            (*res).code = (-1i32);
            return reply(q, (&raw mut f), a, 2i32);
        }
    }
    {
        let mut j: i32 = 0i32;
        while ((j < 2i32) && (((*(&raw mut (*e).ip[j as usize] as *mut i8)) as i32) != 0)) {
            {
                if (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_trafficPaused)).load(Ordering::Acquire) != 0) {
                    break;
                }
                if (((*p).mode >= VPN_FULL) && !((route_matches(e, j) != 0))) {
                    j += 1;
                    continue;
                }
                (*res).backup = j;
                let mut age: Freshness = Freshness { age: 0i32, life: 2147483647i32 };
                let mut m: i32 = exchange_age(e, j, (&raw mut request as *mut u8), n, a, 0i32, (&raw mut age));
                if !((answer((&raw mut request as *mut u8), (&raw mut f), a, m) != 0)) {
                    j += 1;
                    continue;
                }
                if (((((*(a).wrapping_offset(2isize)) as i32) & 2i32) != 0) && ((*e).proto == PLAIN)) {
                    m = exchange(e, j, (&raw mut request as *mut u8), n, a, 1i32);
                    if !((answer((&raw mut request as *mut u8), (&raw mut f), a, m) != 0)) {
                        j += 1;
                        continue;
                    }
                }
                if (((((((*(a).wrapping_offset(3isize)) as i32) & 15i32) == 2i32) && !((j != 0))) && (((*(&raw mut (*e).ip[1usize] as *mut i8)) as i32) != 0)) && (((*p).mode < VPN_FULL) || (route_matches(e, 1i32) != 0))) {
                    j += 1;
                    continue;
                }
                if (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_trafficPaused)).load(Ordering::Acquire) != 0) {
                    break;
                }
                if ((*e).proto == DOH) {
                    age_records(a, m, f.end, age);
                }
                put(a, word(q));
                (*res).ms = ((now() - local_start) as i32);
                (*res).code = (((*(a).wrapping_offset(3isize)) as i32) & 15i32);
                firstip(a, m, f.end, (&raw mut (*res).ip as *mut i8));
                (*res).ede = ede_filter(a, m, f.end);
                (*res).provider = provider_id(e);
                (*res).block = classify_answer(a, m, (&raw mut f), (*res).provider, (*res).ede, (&raw mut (*res).sign));
                if (eligible != 0) {
                    cache_response(q, n, (&raw mut f), a, m, res, now());
                }
                if (!((tcp != 0)) && (m > f.limit)) {
                    return reply(q, (&raw mut f), a, 16i32);
                }
                return m;
            }
            j += 1;
        }
    }
    (*res).code = (-1i32);
    (*res).ms = ((now() - local_start) as i32);
    return reply(q, (&raw mut f), a, 2i32);
}
