//! Fronteira com o Win32. Cada buffer de entrada deve ser legível pelo tamanho
//! passado. As áreas de saída são exclusivas, disjuntas e pertencem ao chamador.
//! Nenhum endereço é guardado após o retorno.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

mod codec;
mod dns;
pub use dns::cache_ttl;
pub use codec::unpack;
#[cfg(test)]
mod tests;

use core::{mem::MaybeUninit, ptr::addr_of_mut, slice};

#[repr(C)]
pub struct Question {
    name: [MaybeUninit<u8>; 256],
    end: i32,
    kind: i32,
    limit: i32,
}
const _: () = assert!(core::mem::size_of::<Question>() == 268);

/// # Safety
/// q aponta para n bytes. out aponta para uma Question gravável e alinhada.
/// Um retorno zero indica que os campos de saída devem ser ignorados.
#[no_mangle]
pub unsafe extern "win64" fn brisa_question(q: *const u8, n: i32, out: *mut Question) -> i32 {
    if q.is_null() || out.is_null() || !(17..=4096).contains(&n) {
        return 0;
    }
    let input = unsafe { slice::from_raw_parts(q, n as usize) };
    let name = unsafe { &mut *addr_of_mut!((*out).name) };
    if let Some(fields) = dns::question(input, name) {
        unsafe {
            addr_of_mut!((*out).end).write(fields.end);
            addr_of_mut!((*out).kind).write(fields.kind);
            addr_of_mut!((*out).limit).write(fields.limit);
        }
        return 1;
    }
    0
}

/// # Safety
/// input aponta para n bytes do pacote DNS.
#[no_mangle]
pub unsafe extern "win64" fn brisa_skip_name(input: *const u8, n: i32, start: i32) -> i32 {
    if input.is_null() || !(1..=65535).contains(&n) || !(0..n).contains(&start) {
        return -1;
    }
    let packet = unsafe { slice::from_raw_parts(input, n as usize) };
    dns::skip_name(packet, start as usize).map_or(-1, |pos| pos as i32)
}

/// # Safety
/// q contém pelo menos end bytes de uma pergunta validada. a contém n bytes.
#[no_mangle]
pub unsafe extern "win64" fn brisa_answer(
    q: *const u8, end: i32, kind: i32, a: *const u8, n: i32,
) -> i32 {
    if q.is_null() || a.is_null() || !(17..=271).contains(&end) || !(end..=65535).contains(&n) {
        return 0;
    }
    let query = unsafe { slice::from_raw_parts(q, end as usize) };
    let packet = unsafe { slice::from_raw_parts(a, n as usize) };
    dns::answer(query, kind, packet).is_some() as i32
}

/// # Safety
/// a contém n bytes. offsets aponta para 24 inteiros u16 inicializados.
#[no_mangle]
pub unsafe extern "win64" fn brisa_cache_ttl(
    a: *const u8, n: i32, end: i32, offsets: *mut u16,
) -> i32 {
    if a.is_null() || offsets.is_null() || !(17..=1500).contains(&n) || !(17..=n).contains(&end) {
        return 0;
    }
    let packet = unsafe { slice::from_raw_parts(a, n as usize) };
    let out = unsafe { slice::from_raw_parts_mut(offsets, 24) };
    dns::cache_ttl(packet, end as usize, out).unwrap_or(0)
}

/// # Safety
/// src contém n bytes e dst aponta para size bytes inicializados e graváveis.
#[no_mangle]
pub unsafe extern "win64" fn brisa_unpack(
    src: *const u8, n: u32, dst: *mut u8, size: u32,
) -> i32 {
    if src.is_null() || dst.is_null() || size == 0 || size > 2_104_704 || n >= size {
        return 0;
    }
    let input = unsafe { slice::from_raw_parts(src, n as usize) };
    let output = unsafe { slice::from_raw_parts_mut(dst, size as usize) };
    codec::unpack(input, output).is_some() as i32
}
