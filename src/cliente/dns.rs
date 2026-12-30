#[repr(C)]
#[derive(Copy, Clone)]
struct Question {
    name: [i8; 256],
    end: i32,
    type_: i32,
    limit: i32,
}
const _: () = assert!(core::mem::size_of::<Question>() == 268);
const _: () = assert!(core::mem::offset_of!(Question, name) == 0);
const _: () = assert!(core::mem::offset_of!(Question, end) == 256);
const _: () = assert!(core::mem::offset_of!(Question, type_) == 260);
const _: () = assert!(core::mem::offset_of!(Question, limit) == 264);

#[repr(C)]
#[derive(Copy, Clone)]
struct Endpoint {
    proto: i32,
    port: i32,
    systemRoute: i32,
    pin: u32,
    luid: u64,
    host: [i8; 256],
    path: [i8; 512],
    ip: [[i8; 64]; 2],
}
const _: () = assert!(core::mem::size_of::<Endpoint>() == 920);
const _: () = assert!(core::mem::offset_of!(Endpoint, proto) == 0);
const _: () = assert!(core::mem::offset_of!(Endpoint, port) == 4);
const _: () = assert!(core::mem::offset_of!(Endpoint, systemRoute) == 8);
const _: () = assert!(core::mem::offset_of!(Endpoint, pin) == 12);
const _: () = assert!(core::mem::offset_of!(Endpoint, luid) == 16);
const _: () = assert!(core::mem::offset_of!(Endpoint, host) == 24);
const _: () = assert!(core::mem::offset_of!(Endpoint, path) == 280);
const _: () = assert!(core::mem::offset_of!(Endpoint, ip) == 792);

#[repr(C)]
#[derive(Copy, Clone)]
struct Preset {
    name: [i8; 40],
    url: [i8; 152],
    ips: [i8; 96],
    key: [i8; 16],
}
const _: () = assert!(core::mem::size_of::<Preset>() == 304);

#[repr(C)]
#[derive(Copy, Clone)]
struct Rule {
    suffix: [i8; 254],
    dest: i32,
    sub: i32,
}
const _: () = assert!(core::mem::size_of::<Rule>() == 264);

#[repr(C)]
#[derive(Copy, Clone)]
struct Plan {
    primary: Endpoint,
    count: i32,
    mode: i32,
    cache: i32,
    rules: [Rule; 1024],
}
const _: () = assert!(core::mem::size_of::<Plan>() == 271272);

unsafe fn len(mut s: *mut i8) -> i32 {
    let mut i: i32 = 0i32;
    while ((*(s).wrapping_offset(i as isize)) != 0) {
        i += 1;
    }
    return i;
}

unsafe fn lower(mut a: i32) -> i32 {
    return (if ((a >= 65i32) && (a <= 90i32)) { (a + 32i32) } else { a });
}

unsafe fn same(mut a: *mut i8, mut b: *mut i8) -> i32 {
    while ((((*a) as i32) != 0) && (lower(((*a) as i32)) == lower(((*b) as i32)))) {
        a = a.wrapping_add(1);
        b = b.wrapping_add(1);
    }
    return ((lower(((*a) as i32)) == lower(((*b) as i32))) as i32);
}

unsafe fn begins(mut s: *mut i8, mut p: *mut i8) -> i32 {
    while ((*p) != 0) {
        if (lower(((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i32)) != lower(((*({ let __at = &raw mut p; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i32))) {
            return 0i32;
        }
    }
    return 1i32;
}

unsafe fn slice(mut d: *mut i8, mut cap: i32, mut s: *mut i8, mut n: i32) -> i32 {
    if ((n < 0i32) || (n >= cap)) {
        return 0i32;
    }
    {
        let mut i: i32 = 0i32;
        while (i < n) {
            (*(d).wrapping_offset(i as isize)) = (*(s).wrapping_offset(i as isize));
            i += 1;
        }
    }
    (*(d).wrapping_offset(n as isize)) = 0i8;
    return 1i32;
}

unsafe fn bytes(mut dest: *mut u8, mut src: *mut u8, mut n: i32) {
    let mut d: *mut u8 = dest;
    let mut s: *mut u8 = src;
    {
        let mut j: i32 = 0i32;
        while (j < n) {
            (*(d).wrapping_offset(j as isize)) = (*(s).wrapping_offset(j as isize));
            j += 1;
        }
    }
}

unsafe fn zero(mut dst: *mut u8, mut n: i32) {
    let mut d: *mut u8 = dst;
    while (({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_sub(1); __old }) != 0) {
        (*({ let __at = &raw mut d; let __old = *__at; *__at = __old.wrapping_add(1); __old })) = 0u8;
    }
}

unsafe fn number(mut b: *mut i8, mut n: i32) -> i32 {
    let mut i: i32 = 0i32;
    if (n >= 10i32) {
        i = number(b, (n / 10i32));
    }
    (*(b).wrapping_offset(({ let __at = &raw mut i; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = ((48i32 + (n % 10i32)) as i8);
    (*(b).wrapping_offset(i as isize)) = 0i8;
    return i;
}

unsafe fn word(mut b: *mut u8) -> i32 {
    return ((((*(b).wrapping_offset(0isize)) as i32) << 8i32) + ((*(b).wrapping_offset(1isize)) as i32));
}

unsafe fn put(mut b: *mut u8, mut n: i32) {
    (*(b).wrapping_offset(0isize)) = ((n >> 8i32) as u8);
    (*(b).wrapping_offset(1isize)) = (n as u8);
}

unsafe fn islabel(mut c: i8) -> i32 {
    c = (lower((c as i32)) as i8);
    return (((((((c as i32) >= 97i32) && ((c as i32) <= 122i32)) || (((c as i32) >= 48i32) && ((c as i32) <= 57i32))) || ((c as i32) == 45i32)) || ((c as i32) == 95i32)) as i32);
}

unsafe fn domain(mut s: *mut i8) -> i32 {
    let mut n: i32 = len(s);
    let mut k: i32 = 0i32;
    if (!((n != 0)) || (n > 253i32)) {
        return 0i32;
    }
    {
        let mut i: i32 = 0i32;
        while (i < n) {
            {
                if (((*(s).wrapping_offset(i as isize)) as i32) == 46i32) {
                    if !((k != 0)) {
                        return 0i32;
                    }
                    k = 0i32;
                } else {
                    if (!((islabel((*(s).wrapping_offset(i as isize))) != 0)) || (({ let __at = &raw mut k; let __old = *__at; *__at = __old.wrapping_add(1); *__at }) > 63i32)) {
                        return 0i32;
                    }
                }
            }
            i += 1;
        }
    }
    return ((k > 0i32) as i32);
}

unsafe fn question(mut q: *mut u8, mut n: i32, mut f: *mut Question) -> i32 {
    return brisa_core::brisa_question(q, n, (f as *mut brisa_core::Question));
}

unsafe fn makequery(mut q: *mut u8, mut host: *mut i8, mut type_: i32, mut id: i32) -> i32 {
    if !((domain(host) != 0)) {
        return 0i32;
    }
    zero(q, 12i32);
    put(q, id);
    (*(q).wrapping_offset(2isize)) = 1u8;
    (*(q).wrapping_offset(5isize)) = 1u8;
    let mut w: i32 = 12i32;
    {
        let mut s: *mut i8 = host;
        while ((*s) != 0) {
            {
                let mut k: i32 = ({ let __at = &raw mut w; let __old = *__at; *__at = __old.wrapping_add(1); __old });
                while ((((*s) as i32) != 0) && (((*s) as i32) != 46i32)) {
                    (*(q).wrapping_offset(({ let __at = &raw mut w; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = ((*({ let __at = &raw mut s; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as u8);
                }
                (*(q).wrapping_offset(k as isize)) = (((w - k) - 1i32) as u8);
                if ((*s) != 0) {
                    s = s.wrapping_add(1);
                }
            }
        }
    }
    (*(q).wrapping_offset(({ let __at = &raw mut w; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = 0u8;
    put((q).wrapping_offset((w as isize)), type_);
    put(((q).wrapping_offset((w as isize))).wrapping_offset((2isize)), 1i32);
    return (w + 4i32);
}

unsafe fn reply(mut q: *mut u8, mut f: *mut Question, mut a: *mut u8, mut code: i32) -> i32 {
    bytes(a, q, (*f).end);
    (*(a).wrapping_offset(2isize)) = (((128i32 | (((*(q).wrapping_offset(2isize)) as i32) & 1i32)) | (if (code == 16i32) { 2i32 } else { 0i32 })) as u8);
    (*(a).wrapping_offset(3isize)) = (((128i32 | (((*(q).wrapping_offset(3isize)) as i32) & 16i32)) | (code & 15i32)) as u8);
    zero((a).wrapping_offset((6isize)), 6i32);
    return (*f).end;
}

unsafe fn skipname(mut p: *mut u8, mut n: i32, mut i: i32) -> i32 {
    return brisa_core::brisa_skip_name(p, n, i);
}

unsafe fn answer(mut q: *mut u8, mut f: *mut Question, mut a: *mut u8, mut n: i32) -> i32 {
    return brisa_core::brisa_answer(q, (*f).end, (*f).type_, a, n);
}

unsafe fn firstip(mut a: *mut u8, mut n: i32, mut start_arg: i32, mut out: *mut i8) {
    (*(out).wrapping_offset(0isize)) = 0i8;
    {
        let mut i: i32 = 0i32;
        while (i < word((a).wrapping_offset((6isize)))) {
            {
                let mut off: i32 = skipname(a, n, start_arg);
                if ((off < 0i32) || ((off + 10i32) > n)) {
                    return ;
                }
                let mut type_: i32 = word((a).wrapping_offset((off as isize)));
                let mut l: i32 = word(((a).wrapping_offset((off as isize))).wrapping_offset((8isize)));
                start_arg = ((off + 10i32) + l);
                if (start_arg > n) {
                    return ;
                }
                if ((type_ == 1i32) && (l == 4i32)) {
                    let mut k: i32 = 0i32;
                    {
                        let mut x: i32 = 0i32;
                        while (x < 4i32) {
                            {
                                if (x != 0) {
                                    (*(out).wrapping_offset(({ let __at = &raw mut k; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = 46i8;
                                }
                                k += number((out).wrapping_offset((k as isize)), ((*(a).wrapping_offset(((off + 10i32) + x) as isize)) as i32));
                            }
                            x += 1;
                        }
                    }
                    return ;
                }
                if ((type_ == 28i32) && (l == 16i32)) {
                    let mut k: i32 = 0i32;
                    {
                        let mut x: i32 = 0i32;
                        while (x < 16i32) {
                            {
                                if ((x != 0) && ((x % 2i32) == 0i32)) {
                                    (*(out).wrapping_offset(({ let __at = &raw mut k; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = 58i8;
                                }
                                (*(out).wrapping_offset(({ let __at = &raw mut k; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = (*(cstr!("0123456789abcdef")).wrapping_offset((((*(a).wrapping_offset(((off + 10i32) + x) as isize)) as i32) >> 4i32) as isize));
                                (*(out).wrapping_offset(({ let __at = &raw mut k; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize)) = (*(cstr!("0123456789abcdef")).wrapping_offset((((*(a).wrapping_offset(((off + 10i32) + x) as isize)) as i32) & 15i32) as isize));
                            }
                            x += 1;
                        }
                    }
                    (*(out).wrapping_offset(k as isize)) = 0i8;
                    return ;
                }
            }
            i += 1;
        }
    }
}

const DOH: i32 = 1;
const DOT: i32 = 2;
const PLAIN: i32 = 3;

const COMPAT: i32 = 0;
const EXCLUSIVE: i32 = 1;
const VPN_FULL: i32 = 2;
const VPN_SPLIT: i32 = 3;
const GAME_PAIR: i32 = 4;
const GAME_SINGLE: i32 = 5;

unsafe fn game_filter(mut mode_arg: i32) -> i32 {
    return (((mode_arg == VPN_SPLIT) || (mode_arg == GAME_SINGLE)) as i32);
}

unsafe fn two_links(mut mode_arg: i32) -> i32 {
    return (((mode_arg == VPN_SPLIT) || (mode_arg == GAME_PAIR)) as i32);
}

unsafe fn has_filters(mut mode_arg: i32) -> i32 {
    return ((((mode_arg == EXCLUSIVE) || (mode_arg == VPN_FULL)) || (game_filter(mode_arg) != 0)) as i32);
}

const CD_OPEN_PRESET: i32 = 4;
const CUSTOM_PRESET: i32 = 12;
const CD_ADS_PRESET: i32 = 13;

static mut g_presets: [Preset; 14] = [Preset { name: utf8::<40>("Cloudflare  /  DoH"), url: utf8::<152>("https://cloudflare-dns.com/dns-query"), ips: utf8::<96>("1.1.1.1 1.0.0.1"), key: utf8::<16>("cloudflare") }, Preset { name: utf8::<40>("AdGuard  /  DoH"), url: utf8::<152>("https://dns.adguard-dns.com/dns-query"), ips: utf8::<96>("94.140.14.14 94.140.15.15"), key: utf8::<16>("adguard") }, Preset { name: utf8::<40>("Quad9  /  DoH"), url: utf8::<152>("https://dns.quad9.net/dns-query"), ips: utf8::<96>("9.9.9.9 149.112.112.112"), key: utf8::<16>("quad9") }, Preset { name: utf8::<40>("Google  /  DoH"), url: utf8::<152>("https://dns.google/dns-query"), ips: utf8::<96>("8.8.8.8 8.8.4.4"), key: utf8::<16>("google") }, Preset { name: utf8::<40>("Control D p0  /  Sem filtros"), url: utf8::<152>("https://freedns.controld.com/p0"), ips: utf8::<96>("76.76.2.11 76.76.10.11"), key: utf8::<16>("controld") }, Preset { name: utf8::<40>("Cloudflare  /  DoT"), url: utf8::<152>("tls://one.one.one.one"), ips: utf8::<96>("1.1.1.1 1.0.0.1"), key: utf8::<16>("cf-tls") }, Preset { name: utf8::<40>("AdGuard  /  DoT"), url: utf8::<152>("tls://dns.adguard-dns.com"), ips: utf8::<96>("94.140.14.14 94.140.15.15"), key: utf8::<16>("adguard-tls") }, Preset { name: utf8::<40>("Quad9  /  DoT"), url: utf8::<152>("tls://dns.quad9.net"), ips: utf8::<96>("9.9.9.9 149.112.112.112"), key: utf8::<16>("quad9-tls") }, Preset { name: utf8::<40>("Google  /  DoT"), url: utf8::<152>("tls://dns.google"), ips: utf8::<96>("8.8.8.8 8.8.4.4"), key: utf8::<16>("google-tls") }, Preset { name: utf8::<40>("NextDNS  /  DoH com ID do perfil"), url: utf8::<152>("https://dns.nextdns.io/SEU-ID"), ips: utf8::<96>("45.90.28.0 45.90.30.0"), key: utf8::<16>("") }, Preset { name: utf8::<40>("Control D  /  ID do perfil"), url: utf8::<152>("https://dns.controld.com/SEU-ID"), ips: utf8::<96>("76.76.2.22 76.76.10.22"), key: utf8::<16>("") }, Preset { name: utf8::<40>("DNS comum  /  sem TLS"), url: utf8::<152>("udp://1.1.1.1"), ips: utf8::<96>(""), key: utf8::<16>("") }, Preset { name: utf8::<40>("Personalizado"), url: utf8::<152>(""), ips: utf8::<96>(""), key: utf8::<16>("") }, Preset { name: utf8::<40>("Control D p2  /  Ads e rastreadores"), url: utf8::<152>("https://freedns.controld.com/p2"), ips: utf8::<96>("76.76.2.11 76.76.10.11"), key: utf8::<16>("controld-p2") }];

unsafe fn endpoint(mut r: *mut Endpoint, mut url: *mut i8, mut ips: *mut i8) -> i32 {
    zero((r as *mut u8), 920i32);
    if (begins(url, cstr!("https://")) != 0) {
        (*r).proto = DOH;
        (*r).port = 443i32;
        ({ let __slot = &raw mut url; *__slot = (*__slot).wrapping_offset((8isize)); *__slot });
    } else {
        if (begins(url, cstr!("tls://")) != 0) {
            (*r).proto = DOT;
            (*r).port = 853i32;
            ({ let __slot = &raw mut url; *__slot = (*__slot).wrapping_offset((6isize)); *__slot });
        } else {
            if (begins(url, cstr!("udp://")) != 0) {
                (*r).proto = PLAIN;
                (*r).port = 53i32;
                ({ let __slot = &raw mut url; *__slot = (*__slot).wrapping_offset((6isize)); *__slot });
            } else {
                return 0i32;
            }
        }
    }
    let mut h: *mut i8 = url;
    let mut v6: i32 = ((((*url) as i32) == 91i32) as i32);
    if (v6 != 0) {
        h = ({ let __at = &raw mut url; let __old = *__at; *__at = __old.wrapping_add(1); *__at });
        while ((((*url) as i32) != 0) && (((*url) as i32) != 93i32)) {
            url = url.wrapping_add(1);
        }
        if !(((*url) != 0)) {
            return 0i32;
        }
    } else {
        while (((((*url) as i32) != 0) && (((*url) as i32) != 47i32)) && (((*url) as i32) != 58i32)) {
            url = url.wrapping_add(1);
        }
    }
    if !((slice((&raw mut (*r).host as *mut i8), 256i32, h, (((url).offset_from(h) as i64) as i32)) != 0)) {
        return 0i32;
    }
    if (v6 != 0) {
        url = url.wrapping_add(1);
    }
    if (((*url) as i32) == 58i32) {
        (*r).port = 0i32;
        url = url.wrapping_add(1);
        while ((((*url) as i32) >= 48i32) && (((*url) as i32) <= 57i32)) {
            (*r).port = ((((*r).port * 10i32) + ((*({ let __at = &raw mut url; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i32)) - 48i32);
            if ((*r).port > 65535i32) {
                return 0i32;
            }
        }
        if !(((*r).port != 0)) {
            return 0i32;
        }
    }
    if ((*r).proto == DOH) {
        if (((((*url) as i32) != 47i32) || (same(url, cstr!("/SEU-ID")) != 0)) || !((slice((&raw mut (*r).path as *mut i8), ((512u64 / 1u64) as i32), url, len(url)) != 0))) {
            return 0i32;
        }
        while ((*url) != 0) {
            if ((((((*url) as i32) <= 32i32) || (((*url) as i32) > 126i32)) || (((*url) as i32) == 35i32)) || (((*url) as i32) == 92i32)) {
                return 0i32;
            }
            url = url.wrapping_add(1);
        }
    } else {
        if ((*url) != 0) {
            return 0i32;
        }
    }
    let mut raw: [u8; 16] = unsafe { core::mem::zeroed::<[u8; 16]>() };
    if ((*r).proto == PLAIN) {
        if ((((*ips) as i32) != 0) || !((slice((&raw mut (*r).ip[0usize] as *mut i8), ((64u64 / 1u64) as i32), (&raw mut (*r).host as *mut i8), len((&raw mut (*r).host as *mut i8))) != 0))) {
            return 0i32;
        }
    } else {
        if (((v6 != 0) || !((domain((&raw mut (*r).host as *mut i8)) != 0))) || (parseip((&raw mut (*r).host as *mut i8), (&raw mut raw as *mut u8)) != 0)) {
            return 0i32;
        }
        {
            let mut k: i32 = 0i32;
            while (k < 2i32) {
                {
                    while (((*ips) as i32) == 32i32) {
                        ips = ips.wrapping_add(1);
                    }
                    let mut p: *mut i8 = ips;
                    while ((((*ips) as i32) != 0) && (((*ips) as i32) != 32i32)) {
                        ips = ips.wrapping_add(1);
                    }
                    if !((slice((&raw mut (*r).ip[k as usize] as *mut i8), 64i32, p, (((ips).offset_from(p) as i64) as i32)) != 0)) {
                        return 0i32;
                    }
                }
                k += 1;
            }
        }
        while (((*ips) as i32) == 32i32) {
            ips = ips.wrapping_add(1);
        }
        if ((*ips) != 0) {
            return 0i32;
        }
    }
    if !(((*r).ip[0usize][0usize] != 0)) {
        return 0i32;
    }
    {
        let mut k: i32 = 0i32;
        while ((k < 2i32) && (((*r).ip[k as usize][0usize] as i32) != 0)) {
            {
                let mut family: i32 = parseip((&raw mut (*r).ip[k as usize] as *mut i8), (&raw mut raw as *mut u8));
                if !((family != 0)) {
                    return 0i32;
                }
                if (((*r).port == 53i32) && ((*r).proto == PLAIN)) {
                    let mut z: i32 = 1i32;
                    {
                        let mut i: i32 = 0i32;
                        while (i < 15i32) {
                            if (raw[i as usize] != 0) {
                                z = 0i32;
                            }
                            i += 1;
                        }
                    }
                    if (((family == 4i32) && (((raw[0usize] as i32) == 127i32) || ((raw[0usize] as i32) == 0i32))) || ((family == 6i32) && (((z != 0) && ((raw[15usize] as i32) <= 1i32)) || ((((raw[10usize] as i32) == 255i32) && ((raw[11usize] as i32) == 255i32)) && ((raw[12usize] as i32) == 127i32))))) {
                        return 0i32;
                    }
                }
            }
            k += 1;
        }
    }
    return 1i32;
}

unsafe fn rules(mut p: *mut Plan, mut s: *mut i8) -> i32 {
    (*p).count = 0i32;
    {
        let mut line: i32 = 1i32;
        while ((*s) != 0) {
            {
                let mut a: [i8; 32] = unsafe { core::mem::zeroed::<[i8; 32]>() };
                let mut b: [i8; 254] = unsafe { core::mem::zeroed::<[i8; 254]>() };
                let mut action: i32 = (-99i32);
                while (((((*s) as i32) == 32i32) || (((*s) as i32) == 9i32)) || (((*s) as i32) == 13i32)) {
                    s = s.wrapping_add(1);
                }
                if (((((*s) as i32) != 0) && (((*s) as i32) != 35i32)) && (((*s) as i32) != 10i32)) {
                    let mut q: *mut i8 = s;
                    while (((((((*s) as i32) != 0) && (((*s) as i32) != 32i32)) && (((*s) as i32) != 9i32)) && (((*s) as i32) != 13i32)) && (((*s) as i32) != 10i32)) {
                        s = s.wrapping_add(1);
                    }
                    if !((slice((&raw mut a as *mut i8), 32i32, q, (((s).offset_from(q) as i64) as i32)) != 0)) {
                        return line;
                    }
                    if (same((&raw mut a as *mut i8), cstr!("-")) != 0) {
                        action = (-1i32);
                    }
                    if (same((&raw mut a as *mut i8), cstr!("+")) != 0) {
                        action = 0i32;
                    }
                    {
                        let mut j: i32 = 0i32;
                        while (j < ((4256u64 / 304u64) as i32)) {
                            if ((((*(&raw mut g_presets[j as usize].key as *mut i8)) as i32) != 0) && (same((&raw mut a as *mut i8), (&raw mut g_presets[j as usize].key as *mut i8)) != 0)) {
                                action = (j + 1i32);
                            }
                            j += 1;
                        }
                    }
                    while ((((*s) as i32) == 32i32) || (((*s) as i32) == 9i32)) {
                        s = s.wrapping_add(1);
                    }
                    let mut sub: i32 = begins(s, cstr!("*."));
                    if (sub != 0) {
                        ({ let __slot = &raw mut s; *__slot = (*__slot).wrapping_offset((2isize)); *__slot });
                    }
                    q = s;
                    while (((((((*s) as i32) != 0) && (((*s) as i32) != 32i32)) && (((*s) as i32) != 9i32)) && (((*s) as i32) != 13i32)) && (((*s) as i32) != 10i32)) {
                        s = s.wrapping_add(1);
                    }
                    if (((!((slice((&raw mut b as *mut i8), 254i32, q, (((s).offset_from(q) as i64) as i32)) != 0)) || !((domain((&raw mut b as *mut i8)) != 0))) || (action == (-99i32))) || ((*p).count >= 1024i32)) {
                        return line;
                    }
                    let mut r: *mut Rule = ((&raw mut (*p).rules as *mut Rule)).wrapping_offset((({ let __at = &raw mut (*p).count; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as isize));
                    (*r).dest = action;
                    (*r).sub = sub;
                    slice((&raw mut (*r).suffix as *mut i8), ((254u64 / 1u64) as i32), (&raw mut b as *mut i8), len((&raw mut b as *mut i8)));
                    while (((((*s) as i32) == 32i32) || (((*s) as i32) == 9i32)) || (((*s) as i32) == 13i32)) {
                        s = s.wrapping_add(1);
                    }
                    if (((((*s) as i32) != 0) && (((*s) as i32) != 35i32)) && (((*s) as i32) != 10i32)) {
                        return line;
                    }
                }
                while ((((*s) as i32) != 0) && (((*s) as i32) != 10i32)) {
                    s = s.wrapping_add(1);
                }
                if ((*s) != 0) {
                    s = s.wrapping_add(1);
                }
            }
            line += 1;
        }
    }
    return 0i32;
}

unsafe fn route(mut p: *mut Plan, mut s: *mut i8) -> i32 {
    let mut n: i32 = len(s);
    {
        let mut i: i32 = 0i32;
        while (i < (*p).count) {
            {
                let mut r: *mut Rule = ((&raw mut (*p).rules as *mut Rule)).wrapping_offset((i as isize));
                let mut k: i32 = (n - len((&raw mut (*r).suffix as *mut i8)));
                if ((((k == 0i32) && !(((*r).sub != 0))) || ((k > 0i32) && (((*(s).wrapping_offset((k - 1i32) as isize)) as i32) == 46i32))) && (same((s).wrapping_offset((k as isize)), (&raw mut (*r).suffix as *mut i8)) != 0)) {
                    return (*r).dest;
                }
            }
            i += 1;
        }
    }
    return 0i32;
}
