/// Рисует BMP (24/32-bit, без сжатия) в framebuffer GOP.
pub fn draw_bmp(
    bmp: &[u8],
    fb: *mut u8,
    fb_len: usize,
    stride: usize,
    sw: usize,
    sh: usize,
) {
    if bmp.len() < 54 || &bmp[0..2] != b"BM" {
        return;
    }
    let data_off = u32::from_le_bytes([bmp[10], bmp[11], bmp[12], bmp[13]]) as usize;
    let w_i = i32::from_le_bytes([bmp[18], bmp[19], bmp[20], bmp[21]]);
    let h_i = i32::from_le_bytes([bmp[22], bmp[23], bmp[24], bmp[25]]);
    let bpp = u16::from_le_bytes([bmp[28], bmp[29]]) as usize;

    if w_i <= 0 || h_i == 0 || (bpp != 24 && bpp != 32) {
        return;
    }
    let w = w_i as usize;
    let abs_h = h_i.unsigned_abs() as usize;
    let bottom_up = h_i > 0;

    let x0 = if sw > w { (sw - w) / 2 } else { 0 };
    let y0 = if sh > abs_h { (sh - abs_h) / 2 } else { 0 };

    let step = if bpp == 32 { 4 } else { 3 };
    let mut src = data_off;

    for row in 0..abs_h {
        let y = if bottom_up { abs_h - 1 - row } else { row };
        for col in 0..w {
            if src + step > bmp.len() {
                return;
            }
            let b = bmp[src];
            let g = bmp[src + 1];
            let r = bmp[src + 2];
            src += step;

            let px = x0 + col;
            let py = y0 + y;
            if px < sw && py < sh {
                let byte_idx = (py * stride + px) * 4;
                if byte_idx + 4 > fb_len {
                    return;
                }
                unsafe {
                    *fb.add(byte_idx) = b;
                    *fb.add(byte_idx + 1) = g;
                    *fb.add(byte_idx + 2) = r;
                    *fb.add(byte_idx + 3) = 0;
                }
            }
        }
    }
}
