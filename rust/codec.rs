//! Sequências literais de 1 a 128 bytes ou referências de 3 a 130 bytes.
//! O tamanho de saída é fixado pelo aplicativo, nunca pelo arquivo de entrada.
#[inline(always)]
pub fn unpack(src: &[u8], dst: &mut [u8]) -> Option<()> {
    let mut pos = 0;
    let mut input = src.iter();
    while let Some(&tag) = input.next() {
        if tag < 128 {
            for _ in 0..=tag {
                *dst.get_mut(pos)? = *input.next()?;
                pos += 1;
            }
        } else {
            let distance = usize::from(u16::from_le_bytes([*input.next()?, *input.next()?]));
            if distance == 0 || distance > pos {
                return None;
            }
            // A origem e o destino podem se sobrepor em sequências repetidas.
            for _ in 0..(usize::from(tag & 127) + 3) {
                let value = *dst.get(pos - distance)?;
                *dst.get_mut(pos)? = value;
                pos += 1;
            }
        }
    }
    (pos == dst.len()).then_some(())
}
