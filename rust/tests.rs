use super::{codec, dns, MaybeUninit};

fn query() -> Vec<u8> {
    b"\x12\x34\x01\0\0\x01\0\0\0\0\0\0\x03WWW\x07Example\x03org\0\0\x01\0\x01".to_vec()
}

fn response() -> Vec<u8> {
    let mut a = query();
    a[2] = 0x81;
    a[7] = 1;
    a.extend_from_slice(&[192, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 192, 0, 2, 1]);
    a
}

fn parse(q: &[u8]) -> Option<dns::Fields> {
    dns::question(q, &mut [MaybeUninit::uninit(); 256])
}

#[test]
fn pergunta_e_cortes() {
    let mut q = query();
    let mut name = [MaybeUninit::new(0); 256];
    let f = dns::question(&q, &mut name).unwrap();
    assert_eq!((f.kind, f.end, f.limit), (1, 33, 512));
    for (i, &c) in b"www.example.org\0".iter().enumerate() {
        // O vetor inteiro foi inicializado antes da chamada.
        assert_eq!(unsafe { name[i].assume_init() }, c);
    }
    for n in 0..q.len() {
        assert!(parse(&q[..n]).is_none());
    }
    q[12] = 192;
    assert!(parse(&q).is_none());
    q[12] = 64;
    assert!(parse(&q).is_none());
}

#[test]
fn limites_de_nome() {
    let mut q = query()[..12].to_vec();
    for len in [63u8, 63, 63, 61] {
        q.push(len);
        q.extend(vec![b'x'; len as usize]);
    }
    q.extend_from_slice(&[0, 0, 28, 0, 1]);
    assert_eq!(parse(&q).unwrap().end, 271);
    q[204] = 62;
    q.insert(266, b'y');
    assert!(parse(&q).is_none());
}

#[test]
fn edns() {
    let mut q = query();
    q[11] = 1;
    q.extend_from_slice(&[0, 0, 41, 0, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(parse(&q).unwrap().limit, 512);
    q[36] = 255;
    assert_eq!(parse(&q).unwrap().limit, 4096);
    q[36] = 4;
    assert_eq!(parse(&q).unwrap().limit, 1025);
    q.pop();
    assert!(parse(&q).is_none());
}

#[test]
fn resposta_e_ponteiros() {
    let q = query();
    let mut a = response();
    a[13] = b'w';
    assert!(dns::answer(&q, 1, &a).is_some());
    for n in 0..a.len() {
        assert!(dns::answer(&q, 1, &a[..n]).is_none());
    }
    a[1] ^= 1;
    assert!(dns::answer(&q, 1, &a).is_none());
    a[1] ^= 1;
    for dest in [0, 11, 33, 34, 255] {
        a[34] = dest;
        assert!(dns::answer(&q, 1, &a).is_none());
    }
    a[2] |= 2;
    assert!(dns::answer(&q, 1, &a[..q.len()]).is_some());
}

#[test]
fn cache_valida_ttl_e_tamanho() {
    let mut a = response();
    let mut offsets = [0; 24];
    assert_eq!(dns::cache_ttl(&a, 33, &mut offsets), Some(60));
    assert_eq!(offsets[0], 39);
    a[42] = 200;
    assert_eq!(dns::cache_ttl(&a, 33, &mut offsets), Some(120));
    a[42] = 0;
    assert_eq!(dns::cache_ttl(&a, 33, &mut offsets), None);
    a[42] = 1;
    a[44] = 3;
    a.pop();
    assert_eq!(dns::cache_ttl(&a, 33, &mut offsets), None);
}

#[test]
fn cache_varios_registros() {
    let mut a = response();
    a[7] = 2;
    a.extend_from_within(33..);
    a[58] = 5;
    let mut offsets = [0; 24];
    assert_eq!(dns::cache_ttl(&a, 33, &mut offsets), Some(5));
    assert_eq!(&offsets[..2], &[39, 55]);
    a[11] = 1;
    a.extend_from_slice(&[0, 0, 41, 4, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(dns::cache_ttl(&a, 33, &mut offsets), Some(5));
    a[72] = 128;
    assert_eq!(dns::cache_ttl(&a, 33, &mut offsets), None);
}

#[test]
fn recurso_com_repeticao_sobreposta() {
    let mut out = [0; 8];
    let encoded = [1, b'a', b'b', 131, 2, 0];
    assert!(codec::unpack(&encoded, &mut out).is_some());
    assert_eq!(&out, b"abababab");
    for n in 0..encoded.len() {
        assert!(codec::unpack(&encoded[..n], &mut out).is_none());
    }
    assert!(codec::unpack(&encoded, &mut [0; 7]).is_none());
    assert!(codec::unpack(&encoded, &mut [0; 9]).is_none());
    assert!(codec::unpack(&[128, 0, 0], &mut [0; 3]).is_none());
    assert!(codec::unpack(&[128, 1, 0], &mut [0; 3]).is_none());
    assert!(codec::unpack(&[127, 0], &mut [0; 128]).is_none());
}

#[test]
fn entradas_irregulares_nao_causam_panico() {
    let mut seed = 12345u32;
    let mut data = [0; 300];
    for n in 0..=data.len() {
        for v in &mut data {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *v = (seed >> 24) as u8;
        }
        let p = &data[..n];
        let _ = parse(p);
        let _ = dns::skip_name(p, 12);
        let _ = dns::answer(&query(), 1, p);
        let _ = dns::cache_ttl(p, 33, &mut [0; 24]);
        let _ = codec::unpack(p, &mut [0; 512]);
    }
}
