static mut g_prefer4: i32 = 0;

unsafe fn game_ipv4() -> i32 {
    return core::sync::atomic::AtomicI32::from_ptr((&raw mut g_prefer4)).load(Ordering::Acquire);
}

unsafe fn set_game_ipv4(mut on: i32) {
    core::sync::atomic::AtomicI32::from_ptr((&raw mut g_prefer4)).store(on, Ordering::Release);
}

unsafe fn game_public4(mut ip: *mut u8) -> i32 {
    if (((!(((*(ip).wrapping_offset(0isize)) != 0)) || (((*(ip).wrapping_offset(0isize)) as i32) >= 224i32)) || (((*(ip).wrapping_offset(0isize)) as i32) == 10i32)) || (((*(ip).wrapping_offset(0isize)) as i32) == 127i32)) {
        return 0i32;
    }
    if ((((*(ip).wrapping_offset(0isize)) as i32) == 100i32) && ((((*(ip).wrapping_offset(1isize)) as i32) & 192i32) == 64i32)) {
        return 0i32;
    }
    if ((((*(ip).wrapping_offset(0isize)) as i32) == 169i32) && (((*(ip).wrapping_offset(1isize)) as i32) == 254i32)) {
        return 0i32;
    }
    if ((((*(ip).wrapping_offset(0isize)) as i32) == 172i32) && ((((*(ip).wrapping_offset(1isize)) as i32) & 240i32) == 16i32)) {
        return 0i32;
    }
    if ((((*(ip).wrapping_offset(0isize)) as i32) == 192i32) && (((((*(ip).wrapping_offset(1isize)) as i32) == 168i32) || (!(((*(ip).wrapping_offset(1isize)) != 0)) && (!(((*(ip).wrapping_offset(2isize)) != 0)) || (((*(ip).wrapping_offset(2isize)) as i32) == 2i32)))) || ((((*(ip).wrapping_offset(1isize)) as i32) == 88i32) && (((*(ip).wrapping_offset(2isize)) as i32) == 99i32)))) {
        return 0i32;
    }
    if ((((*(ip).wrapping_offset(0isize)) as i32) == 198i32) && (((((*(ip).wrapping_offset(1isize)) as i32) == 18i32) || (((*(ip).wrapping_offset(1isize)) as i32) == 19i32)) || ((((*(ip).wrapping_offset(1isize)) as i32) == 51i32) && (((*(ip).wrapping_offset(2isize)) as i32) == 100i32)))) {
        return 0i32;
    }
    return (!((((((*(ip).wrapping_offset(0isize)) as i32) == 203i32) && (((*(ip).wrapping_offset(1isize)) as i32) == 0i32)) && (((*(ip).wrapping_offset(2isize)) as i32) == 113i32))) as i32);
}

unsafe fn game_chain(mut q: *mut u8, mut f: *mut Question, mut a: *mut u8, mut m: i32, mut r: *mut Result) -> i32 {
    if (((((((((((((((*r).dest != 0) || ((*r).block != 0)) || ((*r).ede != 0)) || ((*r).code != 0)) || ((*r).sign != 0)) || !(((*r).ip[0usize] != 0))) || !((answer(q, f, a, m) != 0))) || ((((*(a).wrapping_offset(2isize)) as i32) & 2i32) != 0)) || ((((*(a).wrapping_offset(3isize)) as i32) & 127i32) != 0)) || (word((a).wrapping_offset((8isize))) != 0)) || !((word((a).wrapping_offset((6isize))) != 0))) || (word((a).wrapping_offset((6isize))) > 64i32)) || (word((a).wrapping_offset((10isize))) > 1i32)) || (game_page(r) != 0)) {
        return 0i32;
    }
    let mut pos: i32 = (*f).end;
    let mut found: i32 = 0i32;
    let mut owner: [i8; 256] = unsafe { core::mem::zeroed::<[i8; 256]>() };
    let mut local_current: [i8; 256] = unsafe { core::mem::zeroed::<[i8; 256]>() };
    let mut next: [i8; 256] = unsafe { core::mem::zeroed::<[i8; 256]>() };
    slice((&raw mut local_current as *mut i8), ((256u64 / 1u64) as i32), (&raw mut (*f).name as *mut i8), len((&raw mut (*f).name as *mut i8)));
    {
        let mut i: i32 = 0i32;
        while (i < word((a).wrapping_offset((6isize)))) {
            {
                let mut rr: i32 = skipname(a, m, pos);
                if (((((rr < 0i32) || ((rr + 10i32) > m)) || (word(((a).wrapping_offset((rr as isize))).wrapping_offset((2isize))) != 1i32)) || !((dns_label_text(a, pos, rr, (&raw mut owner as *mut i8)) != 0))) || !((same((&raw mut owner as *mut i8), (&raw mut local_current as *mut i8)) != 0))) {
                    return 0i32;
                }
                let mut type_: i32 = word((a).wrapping_offset((rr as isize)));
                let mut size: i32 = word(((a).wrapping_offset((rr as isize))).wrapping_offset((8isize)));
                pos = ((rr + 10i32) + size);
                if (pos > m) {
                    return 0i32;
                }
                let mut data: *mut u8 = ((a).wrapping_offset((rr as isize))).wrapping_offset((10isize));
                if (type_ == 5i32) {
                    if (((((found != 0) || !((dns_label_text(a, (rr + 10i32), pos, (&raw mut next as *mut i8)) != 0))) || (same((&raw mut local_current as *mut i8), (&raw mut next as *mut i8)) != 0)) || (same((&raw mut (*f).name as *mut i8), (&raw mut next as *mut i8)) != 0)) || (same((&raw mut next as *mut i8), cstr!("blockpage.nextdns.io")) != 0)) {
                        return 0i32;
                    }
                    slice((&raw mut local_current as *mut i8), ((256u64 / 1u64) as i32), (&raw mut next as *mut i8), len((&raw mut next as *mut i8)));
                } else {
                    if ((((type_ == 28i32) && ((*f).type_ == 28i32)) && (size == 16i32)) && ((((*(data).wrapping_offset(0isize)) as i32) & 224i32) == 32i32)) {
                        found = 1i32;
                    } else {
                        if ((((type_ == 1i32) && ((*f).type_ == 1i32)) && (size == 4i32)) && (game_public4(data) != 0)) {
                            found = 1i32;
                        } else {
                            return 0i32;
                        }
                    }
                }
            }
            i += 1;
        }
    }
    if !((found != 0)) {
        return 0i32;
    }
    if !((word((a).wrapping_offset((10isize))) != 0)) {
        return ((pos == m) as i32);
    }
    return ((((((m == (pos + 11i32)) && !(((*(a).wrapping_offset(pos as isize)) != 0))) && (word(((a).wrapping_offset((pos as isize))).wrapping_offset((1isize))) == 41i32)) && !((readttl(((a).wrapping_offset((pos as isize))).wrapping_offset((5isize))) != 0))) && !((word(((a).wrapping_offset((pos as isize))).wrapping_offset((9isize))) != 0))) as i32);
}

unsafe fn game_answer(mut p: *mut Plan, mut q: *mut u8, mut n: i32, mut a: *mut u8, mut m: i32, mut r: *mut Result) -> i32 {
    let mut f: Question = unsafe { core::mem::zeroed::<Question>() };
    if (((((!((question(q, n, (&raw mut f)) != 0)) || (f.type_ != 28i32)) || (((*(q).wrapping_offset(2isize)) as i32) != 1i32)) || (((*(q).wrapping_offset(3isize)) as i32) != 0)) || !((cacheable(q, n, (&raw mut f)) != 0))) || !((game_chain(q, (&raw mut f), a, m, r) != 0))) {
        return m;
    }
    let mut query: [u8; 320] = unsafe { core::mem::zeroed::<[u8; 320]>() };
    let mut v4: [u8; 65535] = unsafe { core::mem::zeroed::<[u8; 65535]>() };
    let mut other: Result = unsafe { core::mem::zeroed::<Result>() };
    bytes((&raw mut query as *mut u8), q, n);
    put((((&raw mut query as *mut u8)).wrapping_offset((f.end as isize))).wrapping_offset(-(4isize)), 1i32);
    f.type_ = 1i32;
    let mut k: i32 = resolve(p, (&raw mut query as *mut u8), n, (&raw mut v4 as *mut u8), 1i32, (&raw mut other));
    (*r).ms += other.ms;
    if (((other.code == (-2i32)) || (core::sync::atomic::AtomicI32::from_ptr((&raw mut g_trafficPaused)).load(Ordering::Acquire) != 0)) || !((resolver_route((&raw mut (*p).primary), (*p).mode) != 0))) {
        (*r).code = (-2i32);
        (*r).ip[0usize] = 0i8;
        return reply(q, (&raw mut f), a, 2i32);
    }
    if (!((game_ipv4() != 0)) || !((game_chain((&raw mut query as *mut u8), (&raw mut f), (&raw mut v4 as *mut u8), k, (&raw mut other)) != 0))) {
        return m;
    }
    (*r).v4hint = 1i32;
    (*r).ip[0usize] = 0i8;
    return reply(q, (&raw mut f), a, 0i32);
}

unsafe fn client_resolve(mut p: *mut Plan, mut q: *mut u8, mut n: i32, mut a: *mut u8, mut tcp: i32, mut r: *mut Result) -> i32 {
    let mut m: i32 = resolve(p, q, n, a, tcp, r);
    if (((((((m > 0i32) && ((*r).type_ == 28i32)) && (game_filter((*p).mode) != 0)) && (game_ipv4() != 0)) && ((*p).primary.pin != 0)) && ((*p).primary.luid != 0)) && (((*p).primary.proto == DOH) || ((*p).primary.proto == DOT))) {
        return game_answer(p, q, n, a, m, r);
    }
    return m;
}
