unsafe fn selftest() -> i32 {
    static mut s_p: Plan = unsafe { core::mem::zeroed::<Plan>() };
    let mut q: [u8; 512] = unsafe { core::mem::zeroed::<[u8; 512]>() };
    let mut a: [u8; 512] = unsafe { core::mem::zeroed::<[u8; 512]>() };
    let mut r: Result = unsafe { core::mem::zeroed::<Result>() };
    let mut f: Question = unsafe { core::mem::zeroed::<Question>() };
    let mut n: i32 = makequery((&raw mut q as *mut u8), cstr!("www.Example.org"), 1i32, 234i32);
    {
        if !((((n == 33i32) && (question((&raw mut q as *mut u8), n, (&raw mut f)) != 0)) && (same((&raw mut f.name as *mut i8), cstr!("www.example.org")) != 0))) {
            return 6i32;
        }
    }
    {
        if !((!((question((&raw mut q as *mut u8), (n - 1i32), (&raw mut f)) != 0)) && !((question((&raw mut q as *mut u8), 10i32, (&raw mut f)) != 0)))) {
            return 7i32;
        }
    }
    {
        if !((rules((&raw mut s_p), cstr!("# test\r\n + ok.ads.test\r\n- ads.test\r\nquad9 *.test\r\n")) == 0i32)) {
            return 8i32;
        }
    }
    {
        if !(((route((&raw mut s_p), cstr!("a.ads.test")) == (-1i32)) && (route((&raw mut s_p), cstr!("ads.test")) == (-1i32)))) {
            return 9i32;
        }
    }
    {
        if !((((route((&raw mut s_p), cstr!("ok.ads.test")) == 0i32) && (route((&raw mut s_p), cstr!("notads.test")) == 3i32)) && (route((&raw mut s_p), cstr!("test")) == 0i32))) {
            return 10i32;
        }
    }
    {
        if !(((rules((&raw mut s_p), cstr!("\r\n- a..b")) == 2i32) && (rules((&raw mut s_p), cstr!("- abc\nno bad")) == 2i32))) {
            return 11i32;
        }
    }
    {
        if !((rules((&raw mut s_p), cstr!("- example.org")) == 0i32)) {
            return 12i32;
        }
    }
    {
        if !(((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == n) && (r.dest == (-1i32))) && (word((&raw mut a as *mut u8)) == 234i32)) && (((a[3usize] as i32) & 15i32) == 3i32))) {
            return 13i32;
        }
    }
    {
        if !(((r.block == LOCAL_BLOCK) && !((block_reason((&raw mut a as *mut u8), n, n, 0i32) != 0)))) {
            return 14i32;
        }
    }
    let mut sign: i32 = 0;
    {
        if !(((classify_answer((&raw mut a as *mut u8), n, (&raw mut f), CONTROLD_DNS, 0i32, (&raw mut sign)) == LIKELY_BLOCK) && (sign == EMPTY_NEGATIVE))) {
            return 16i32;
        }
    }
    {
        if !((classify_answer((&raw mut a as *mut u8), n, (&raw mut f), NEXT_DNS, 0i32, (&raw mut sign)) == ALLOW)) {
            return 17i32;
        }
    }
    let mut cname: [u8; 34] = [192u8, 12u8, 0u8, 5u8, 0u8, 1u8, 0u8, 0u8, 0u8, 60u8, 0u8, 22u8, 9u8, 98u8, 108u8, 111u8, 99u8, 107u8, 112u8, 97u8, 103u8, 101u8, 7u8, 110u8, 101u8, 120u8, 116u8, 100u8, 110u8, 115u8, 2u8, 105u8, 111u8, 0u8];
    let mut page: [u8; 512] = unsafe { core::mem::zeroed::<[u8; 512]>() };
    reply((&raw mut q as *mut u8), (&raw mut f), (&raw mut page as *mut u8), 0i32);
    page[7usize] = 1u8;
    bytes(((&raw mut page as *mut u8)).wrapping_offset((n as isize)), (&raw mut cname as *mut u8), 34i32);
    {
        if !(((classify_answer((&raw mut page as *mut u8), (((n as u64) + 34u64) as i32), (&raw mut f), NEXT_DNS, 0i32, (&raw mut sign)) == DNS_BLOCK) && (sign == NEXT_PAGE))) {
            return 20i32;
        }
    }
    let mut company: i32 = owner_of(cstr!("ads.google.com"));
    {
        if !(((company > 0i32) && !((owner_of(cstr!("notgoogle.com")) != 0)))) {
            return 21i32;
        }
    }
    let mut ranking: [Ranking; 6] = unsafe { core::mem::zeroed::<[Ranking; 6]>() };
    let mut order: [i32; 2] = unsafe { core::mem::zeroed::<[i32; 2]>() };
    rank_event((&raw mut ranking as *mut Ranking), (-1i32), LOCAL_BLOCK, company, 1i32);
    {
        if !(((ranking[LOCAL_FILTER as usize].total == 1i32) && (ranking[PRIMARY_FILTER as usize].total == 0i32))) {
            return 24i32;
        }
    }
    {
        if !(((top_items((&raw mut ranking[ALL_BLOCKS as usize].company as *mut i32), ((42624u64 / 592u64) as i32), (&raw mut order as *mut i32), 2i32) == 1i32) && (order[0usize] == company))) {
            return 25i32;
        }
    }
    {
        if !(((g_countries[g_owners[company as usize].country as usize].iso[0usize] as i32) == 85i32)) {
            return 26i32;
        }
    }
    {
        if !((answer((&raw mut q as *mut u8), (&raw mut f), (&raw mut a as *mut u8), n) != 0)) {
            return 27i32;
        }
    }
    ({ let __at = &raw mut a[1usize]; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    {
        if !(!((answer((&raw mut q as *mut u8), (&raw mut f), (&raw mut a as *mut u8), n) != 0))) {
            return 27i32;
        }
    }
    ({ let __at = &raw mut a[1usize]; let __old = *__at; *__at = __old.wrapping_sub(1); __old });
    ({ let __at = &raw mut a[13usize]; let __old = *__at; *__at = __old.wrapping_add(1); __old });
    {
        if !(!((answer((&raw mut q as *mut u8), (&raw mut f), (&raw mut a as *mut u8), n) != 0))) {
            return 28i32;
        }
    }
    q[12usize] = 192u8;
    {
        if !(!((question((&raw mut q as *mut u8), n, (&raw mut f)) != 0))) {
            return 29i32;
        }
    }
    {
        let mut i: i32 = 0i32;
        while (i < ((4256u64 / 304u64) as i32)) {
            if ((*(&raw mut g_presets[i as usize].key as *mut i8)) != 0) {
                {
                    if !((endpoint((&raw mut s_p.primary), (&raw mut g_presets[i as usize].url as *mut i8), (&raw mut g_presets[i as usize].ips as *mut i8)) != 0)) {
                        return 31i32;
                    }
                }
            }
            i += 1;
        }
    }
    {
        if !((endpoint((&raw mut s_p.primary), cstr!("https://dns.nextdns.io/abcdef"), cstr!("45.90.28.0 45.90.30.0")) != 0)) {
            return 32i32;
        }
    }
    {
        if !((provider_id((&raw mut s_p.primary)) == NEXT_DNS)) {
            return 33i32;
        }
    }
    {
        if !((((endpoint((&raw mut s_p.primary), (&raw mut g_presets[CD_ADS_PRESET as usize].url as *mut i8), (&raw mut g_presets[CD_ADS_PRESET as usize].ips as *mut i8)) != 0) && (provider_id((&raw mut s_p.primary)) == CONTROLD_DNS)) && (same((&raw mut s_p.primary.path as *mut i8), cstr!("/p2")) != 0))) {
            return 34i32;
        }
    }
    {
        if !(((endpoint((&raw mut s_p.primary), (&raw mut g_presets[CD_OPEN_PRESET as usize].url as *mut i8), (&raw mut g_presets[CD_OPEN_PRESET as usize].ips as *mut i8)) != 0) && (provider_id((&raw mut s_p.primary)) == CD_OPEN))) {
            return 36i32;
        }
    }
    {
        if !(!((endpoint((&raw mut s_p.primary), cstr!("https://dns.nextdns.io/SEU-ID"), cstr!("45.90.28.0")) != 0))) {
            return 38i32;
        }
    }
    {
        if !(!((endpoint((&raw mut s_p.primary), cstr!("https://dns.google/a\r\nx"), cstr!("8.8.8.8")) != 0))) {
            return 39i32;
        }
    }
    {
        if !(!((endpoint((&raw mut s_p.primary), cstr!("https://dns.google/dns-query"), cstr!("")) != 0))) {
            return 40i32;
        }
    }
    {
        if !((!((endpoint((&raw mut s_p.primary), cstr!("udp://127.0.0.1"), cstr!("")) != 0)) && !((endpoint((&raw mut s_p.primary), cstr!("udp://[::1]"), cstr!("")) != 0)))) {
            return 41i32;
        }
    }
    {
        if !(((endpoint((&raw mut s_p.primary), cstr!("udp://[2001:db8::1]:5555"), cstr!("")) != 0) && (s_p.primary.port == 5555i32))) {
            return 42i32;
        }
    }
    let mut body: *mut i8 = cstr!("HTTP/1.1 200 OK\r\nContent-Type: application/dns-message\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nabcd\r\n8\r\nefghijkl\r\n0\r\n\r\n");
    {
        if !(((http_body((body as *mut u8), len(body), (&raw mut a as *mut u8), 0i32) == 12i32) && ((a[11usize] as i32) == 108i32))) {
            return 44i32;
        }
    }
    {
        if !(!((http_body((body as *mut u8), (len(body) - 1i32), (&raw mut a as *mut u8), 0i32) != 0))) {
            return 45i32;
        }
    }
    {
        if !((http_body((cstr!("HTTP/1.1 302 Moved\r\n\r\n") as *mut u8), 22i32, (&raw mut a as *mut u8), 1i32) < 0i32)) {
            return 46i32;
        }
    }
    n = makequery((&raw mut q as *mut u8), cstr!("example.org"), 1i32, 42i32);
    {
        if !((question((&raw mut q as *mut u8), n, (&raw mut f)) != 0)) {
            return 47i32;
        }
    }
    {
        if !((rules((&raw mut s_p), cstr!("google example.org")) == 0i32)) {
            return 48i32;
        }
    }
    s_p.mode = 1i32;
    s_p.cache = 1i32;
    s_p.primary.proto = PLAIN;
    {
        if !(((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == n) && (r.code == (-2i32))) && !((r.dest != 0))) && (((a[3usize] as i32) & 15i32) == 2i32))) {
            return 50i32;
        }
    }
    s_p.mode = 2i32;
    s_p.primary.proto = DOH;
    s_p.primary.pin = 0u32;
    s_p.primary.luid = 0u64;
    {
        if !(((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == n) && (r.code == (-2i32))) && !((r.dest != 0))) && (((a[3usize] as i32) & 15i32) == 2i32))) {
            return 52i32;
        }
    }
    s_p.mode = GAME_PAIR;
    {
        if !(((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == n) && (r.code == (-2i32))) && !((r.dest != 0))) && (((a[3usize] as i32) & 15i32) == 2i32))) {
            return 54i32;
        }
    }
    s_p.mode = GAME_SINGLE;
    {
        if !(((!((two_links(s_p.mode) != 0)) && (has_filters(s_p.mode) != 0)) && (game_filter(s_p.mode) != 0))) {
            return 56i32;
        }
    }
    {
        if !(((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == n) && (r.code == (-2i32))) && !((r.dest != 0))) && (((a[3usize] as i32) & 15i32) == 2i32))) {
            return 57i32;
        }
    }
    s_p.mode = VPN_SPLIT;
    {
        if !(((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == n) && (r.code == (-2i32))) && !((r.dest != 0))) && (((a[3usize] as i32) & 15i32) == 2i32))) {
            return 59i32;
        }
    }
    let mut k: i32 = reply((&raw mut q as *mut u8), (&raw mut f), (&raw mut a as *mut u8), 0i32);
    let mut rr: [u8; 16] = [192u8, 12u8, 0u8, 1u8, 0u8, 1u8, 0u8, 0u8, 0u8, 60u8, 0u8, 4u8, 192u8, 0u8, 2u8, 42u8];
    a[7usize] = 1u8;
    bytes(((&raw mut a as *mut u8)).wrapping_offset((k as isize)), (&raw mut rr as *mut u8), 16i32);
    let mut header: *mut i8 = cstr!("HTTP/1.1 200 OK\r\nAge: 5\r\nCache-Control: public, max-age=35\r\n\r\n");
    let mut h: Freshness = http_age((header as *mut u8), len(header));
    {
        if !(((h.age == 5i32) && (h.life == 35i32))) {
            return 64i32;
        }
    }
    age_records((&raw mut a as *mut u8), (k + 16i32), k, h);
    {
        if !((readttl((((&raw mut a as *mut u8)).wrapping_offset((k as isize))).wrapping_offset((6isize))) == 30u32)) {
            return 65i32;
        }
    }
    zero(((&raw mut r) as *mut u8), 372i32);
    slice((&raw mut r.ip as *mut i8), ((64u64 / 1u64) as i32), cstr!("192.0.2.42"), len(cstr!("192.0.2.42")));
    slice((&raw mut r.name as *mut i8), ((256u64 / 1u64) as i32), cstr!("example.org"), len(cstr!("example.org")));
    r.proto = DOH;
    cache_response((&raw mut q as *mut u8), n, (&raw mut f), (&raw mut a as *mut u8), (k + 16i32), (&raw mut r), 100u64);
    put((&raw mut q as *mut u8), 12i32);
    {
        if !(((((cached_answer((&raw mut q as *mut u8), n, (&raw mut a as *mut u8), (&raw mut r), 1100u64) == (k + 16i32)) && (word((&raw mut a as *mut u8)) == 12i32)) && (r.cached != 0)) && (readttl((((&raw mut a as *mut u8)).wrapping_offset((k as isize))).wrapping_offset((6isize))) == 29u32))) {
            return 68i32;
        }
    }
    {
        if !(!((cached_answer((&raw mut q as *mut u8), n, (&raw mut a as *mut u8), (&raw mut r), 30100u64) != 0))) {
            return 69i32;
        }
    }
    q[3usize] = 16u8;
    {
        if !((!((cacheable((&raw mut q as *mut u8), n, (&raw mut f)) != 0)) && !((cached_answer((&raw mut q as *mut u8), n, (&raw mut a as *mut u8), (&raw mut r), 1200u64) != 0)))) {
            return 70i32;
        }
    }
    q[3usize] = 0u8;
    {
        if !((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == n) && (r.code == (-2i32))) && !((r.cached != 0)))) {
            return 71i32;
        }
    }
    header = cstr!("HTTP/1.1 200 OK\r\nCache-Control: private, no-store\r\n\r\n");
    {
        if !(!((http_age((header as *mut u8), len(header)).life != 0))) {
            return 73i32;
        }
    }
    flush_cache();
    {
        if !(!((cached_answer((&raw mut q as *mut u8), n, (&raw mut a as *mut u8), (&raw mut r), 1200u64) != 0))) {
            return 74i32;
        }
    }
    let mut canary: [i8; 64] = unsafe { core::mem::zeroed::<[i8; 64]>() };
    canary_name((&raw mut canary as *mut i8), 2882400018u32);
    n = makequery((&raw mut q as *mut u8), (&raw mut canary as *mut i8), 1i32, 233i32);
    g_canaryId = 2882400018u32;
    {
        if !(((((resolve((&raw mut s_p), (&raw mut q as *mut u8), n, (&raw mut a as *mut u8), 0i32, (&raw mut r)) == (n + 16i32)) && (g_canarySeen == g_canaryId)) && (r.internal != 0)) && ((a[(n + 15i32) as usize] as i32) == 42i32))) {
            return 78i32;
        }
    }
    ({ let __slot = &raw mut g_canaryId; *__slot = ({ let __slot = &raw mut g_canarySeen; *__slot = 0u32; *__slot }); *__slot });
    ({ let __slot = &raw mut s_p.mode; *__slot = ({ let __slot = &raw mut s_p.cache; *__slot = 0i32; *__slot }); *__slot });
    return 0i32;
}
