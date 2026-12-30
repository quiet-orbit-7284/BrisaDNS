//! Cliente x64 do Brisa. As APIs de janela, rede e proteção recebem os tipos
//! de layout C definidos nos módulos Win32. O ciclo de mensagens é dono da UI.
//! Os trabalhadores usam as travas do Windows e os sinalizadores atômicos.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_mut)]
#![allow(unused_assignments, unused_unsafe, unused_labels, dead_code, unused_must_use)]
#![recursion_limit="512"]

use std::sync::atomic::Ordering;

include!("texto.rs");
include!("modulos.rs");

#[cfg(test)]
mod regressao;

fn main() {
    // A inicialização em win_start também atende o auxiliar elevado e o autoteste.
    unsafe { win_start() }
}
