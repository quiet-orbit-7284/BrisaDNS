//! Cenários portáteis. Nenhum teste altera as configurações de rede.
use super::*;

#[test]
fn modos_de_jogos_e_enderecos() {
    unsafe {
        for (mode, filter, two) in [
            (COMPAT, 0, 0), (EXCLUSIVE, 1, 0), (VPN_FULL, 1, 0),
            (VPN_SPLIT, 1, 1), (GAME_PAIR, 0, 1), (GAME_SINGLE, 1, 0),
        ] {
            assert_eq!(has_filters(mode), filter);
            assert_eq!(two_links(mode), two);
        }
        for mut ip in [[10,0,0,1], [127,0,0,1], [100,64,0,1], [192,168,1,1],
                       [192,0,2,30], [203,0,113,17], [224,0,0,10]] {
            assert_eq!(game_public4(ip.as_mut_ptr()), 0);
        }
        assert_eq!(game_public4([93,184,216,34].as_mut_ptr()), 1);
    }
}

#[test]
fn empresas_e_paises() {
    unsafe {
        let google = owner_of(cstr!("WWW.google.COM"));
        let globo = owner_of(cstr!("g1.globo.com"));
        assert_eq!(owner_of(cstr!("ad.doubleclick.net")), google);
        assert_eq!(owner_of(cstr!("pagead2.googlesyndication.com")), google);
        assert_eq!(owner_of(cstr!("notgoogle.com")), 0);
        assert_eq!(owner_of(cstr!("google.com.example")), 0);
        assert_eq!({g_owners[google as usize].country}, US);
        assert_eq!({g_owners[globo as usize].country}, BR);
    }
}

#[test]
fn bloqueios_por_provedor() {
    unsafe {
        let mut q = [0;512];
        let mut a = [0;1024];
        let mut f: Question = std::mem::zeroed();
        let n = makequery(q.as_mut_ptr(), cstr!("ad.doubleclick.net"), 1, 42);
        assert_eq!(question(q.as_mut_ptr(), n, &mut f), 1);
        let mut sign = 0;
        for code in 1..=6 {
            reply(q.as_mut_ptr(), &mut f, a.as_mut_ptr(), code);
            let expected = if matches!(code,3|5) { LIKELY_BLOCK } else { ALLOW };
            assert_eq!(classify_answer(a.as_mut_ptr(), n, &mut f, CONTROLD_DNS, 0, &mut sign), expected);
            for provider in [NEXT_DNS, CD_OPEN, OTHER_DNS] {
                assert_eq!(classify_answer(a.as_mut_ptr(), n, &mut f, provider, 0, &mut sign), ALLOW);
            }
        }
        for code in 0..=20 {
            reply(q.as_mut_ptr(), &mut f, a.as_mut_ptr(), 3);
            a[11] = 1;
            let opt = [0,0,41,4,208,0,0,0,0,0,10,0,12,0,0,0,15,0,2,0,code];
            let m = n + opt.len() as i32;
            a[n as usize..m as usize].copy_from_slice(&opt);
            let ede = ede_filter(a.as_mut_ptr(), m, n);
            assert_eq!(ede, if (15..=17).contains(&code) {code as i32} else {0});
            for j in n..m { assert_eq!(ede_filter(a.as_mut_ptr(), j, n), 0); }
            let expected = if ede!=0 { DNS_BLOCK } else { ALLOW };
            assert_eq!(classify_answer(a.as_mut_ptr(), m, &mut f, CONTROLD_DNS, ede, &mut sign), expected);
        }
    }
}

#[test]
fn cache_preserva_id_recalcula_ttl_e_expira() {
    unsafe {
        let mut q = [0;512];
        let mut a = [0;1024];
        let mut f: Question = std::mem::zeroed();
        let mut r: Result = std::mem::zeroed();
        r.ip[0] = b'1' as i8;
        let n = makequery(q.as_mut_ptr(), cstr!("exemplo.invalid"), 1, 42);
        assert_eq!(question(q.as_mut_ptr(), n, &mut f), 1);
        reply(q.as_mut_ptr(), &mut f, a.as_mut_ptr(), 0);
        a[7] = 1;
        let rr = [0xc0,12,0,1,0,1,0,0,0,60,0,4,192,0,2,1];
        let m = n + rr.len() as i32;
        a[n as usize..m as usize].copy_from_slice(&rr);
        cache_response(q.as_mut_ptr(), n, &mut f, a.as_mut_ptr(), m, &mut r, 1000);
        q[..2].copy_from_slice(&[3,7]);
        a.fill(0);
        assert_eq!(cached_answer(q.as_mut_ptr(), n, a.as_mut_ptr(), &mut r, 3500), m);
        assert_eq!(&a[..2], &[3,7]);
        assert_eq!(a[n as usize+9], 58);
        assert_eq!(r.cached, 1);
        assert_eq!(cached_answer(q.as_mut_ptr(), n, a.as_mut_ptr(), &mut r, 61000), 0);
        flush_cache();
        assert_eq!(cached_answer(q.as_mut_ptr(), n, a.as_mut_ptr(), &mut r, 4000), 0);
    }
}
