unsafe fn hex_digit(mut c: u16) -> i32 {
    if (((c as i32) >= 48i32) && ((c as i32) <= 57i32)) {
        return ((c as i32) - 48i32);
    }
    c = (lower((c as i32)) as u16);
    return (if (((c as i32) >= 97i32) && ((c as i32) <= 102i32)) { (((c as i32) - 97i32) + 10i32) } else { (-1i32) });
}

unsafe fn nextdns_url(mut url: *mut u16) -> i32 {
    static mut s_prefix: [u16; 24] = utf16::<24>("https://dns.nextdns.io/");
    let mut result: [u16; 770] = unsafe { core::mem::zeroed::<[u16; 770]>() };
    let mut p: *mut u16 = url;
    while ((((*p) as i32) == 32i32) || (((*p) as i32) == 9i32)) {
        p = p.wrapping_add(1);
    }
    let mut isUrl: i32 = 1i32;
    {
        let mut i: i32 = 0i32;
        while (i < (((48u64 / 2u64) as i32) - 1i32)) {
            {
                if (lower(((*(p).wrapping_offset(i as isize)) as i32)) != (s_prefix[i as usize] as i32)) {
                    isUrl = 0i32;
                    break;
                }
            }
            i += 1;
        }
    }
    if (isUrl != 0) {
        ({ let __slot = &raw mut p; *__slot = (*__slot).wrapping_offset(((((48u64 / 2u64) as i32) - 1i32) as isize)); *__slot });
    }
    wcopy((&raw mut result as *mut u16), ((1540u64 / 2u64) as i32), (&raw mut s_prefix as *mut u16));
    let mut n: i32 = (((48u64 / 2u64) as i32) - 1i32);
    {
        let mut i: i32 = 0i32;
        while (i < 6i32) {
            {
                let mut ch: i32 = lower(((*({ let __at = &raw mut p; let __old = *__at; *__at = __old.wrapping_add(1); __old })) as i32));
                if (!(((ch >= 48i32) && (ch <= 57i32))) && !(((ch >= 97i32) && (ch <= 122i32)))) {
                    return 0i32;
                }
                result[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = (ch as u16);
            }
            i += 1;
        }
    }
    if ((isUrl != 0) && (((*p) as i32) == 47i32)) {
        result[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = (*({ let __at = &raw mut p; let __old = *__at; *__at = __old.wrapping_add(1); __old }));
        let mut symbols: i32 = 0i32;
        let mut dots: i32 = 0i32;
        while (((((*p) as i32) != 0) && (((*p) as i32) != 32i32)) && (((*p) as i32) != 9i32)) {
            let mut c: i32 = ((*p) as i32);
            let mut step: i32 = 1i32;
            if (c == 37i32) {
                let mut hi: i32 = hex_digit((*(p).wrapping_offset(1isize)));
                if (hi < 0i32) {
                    return 0i32;
                }
                let mut lo: i32 = hex_digit((*(p).wrapping_offset(2isize)));
                if (lo < 0i32) {
                    return 0i32;
                }
                c = ((hi * 16i32) + lo);
                step = 3i32;
                if ((((c < 32i32) || (c == 127i32)) || (c == 47i32)) || (c == 92i32)) {
                    return 0i32;
                }
            } else {
                if ((c >= 128i32) || !((((islabel((c as i8)) != 0) || (c == 46i32)) || (c == 126i32)))) {
                    return 0i32;
                }
            }
            if ((n + step) >= ((1540u64 / 2u64) as i32)) {
                return 0i32;
            }
            symbols += 1;
            dots += ((c == 46i32) as i32);
            while (({ let __at = &raw mut step; let __old = *__at; *__at = __old.wrapping_sub(1); __old }) != 0) {
                result[({ let __at = &raw mut n; let __old = *__at; *__at = __old.wrapping_add(1); __old }) as usize] = (*({ let __at = &raw mut p; let __old = *__at; *__at = __old.wrapping_add(1); __old }));
            }
        }
        if (((symbols != 0) && (dots == symbols)) && (dots <= 2i32)) {
            return 0i32;
        }
    }
    while ((((*p) as i32) == 32i32) || (((*p) as i32) == 9i32)) {
        p = p.wrapping_add(1);
    }
    if ((((*p) as i32) != 0) || ((n - (((48u64 / 2u64) as i32) - 2i32)) >= 512i32)) {
        return 0i32;
    }
    result[n as usize] = 0u16;
    wcopy(url, 770i32, (&raw mut result as *mut u16));
    return 1i32;
}

unsafe fn nextdns_help() -> *mut u16 {
    return w!("Use o ID de 6 letras ou números de my.nextdns.io ou a URL https://dns.nextdns.io/ID.");
}
