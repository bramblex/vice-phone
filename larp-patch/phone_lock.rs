//! The model can sample a baked keypad before the first dynamic phone RT.
//! Fingerprint a complete BC1 level (without D3D row padding) before touching
//! the upload. No guest memory, title files or persistent cache are modified.
use super::*;
use crate::texture::Part;
use larp_formats::texture::Layout;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_BC1_UNORM_SRGB;

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |v, b| {
        (v ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

pub(crate) fn keypad(layout: &Layout, tiled: &[u8], parts: &[Part]) -> bool {
    if (
        layout.desc.width,
        layout.desc.height,
        layout.desc.depth,
        layout.desc.block,
        layout.desc.element_bytes,
    ) != (512, 1024, 1, 4, 8)
        || !FAST_ACTIVE.load(Ordering::Relaxed)
    {
        return false;
    }
    let Some(p) = parts.iter().rev().find(|p| {
        (1..=3).contains(&p.mip) && p.footprint.Footprint.Format == DXGI_FORMAT_BC1_UNORM_SRGB
    }) else {
        return false;
    };
    let expected = match p.mip {
        1 => 0x54cca9dd0f4999c9,
        2 => 0xd4ca5e6ea5af5064,
        3 => 0x9161ab4a79f0b324,
        _ => return false,
    };
    let pitch = 1024usize >> p.mip;
    let size = pitch * (256 >> p.mip);
    let mut bytes = vec![0; size];
    layout
        .detile(tiled, p.mip, p.slice, &mut bytes, pitch, size)
        .is_ok()
        && fingerprint(&bytes) == expected
        && larp_core::vice_phone_selected() == Some(true)
}

// Use the brightest and darkest texels as BC1 endpoints. The first model
// texture is just 64x128: a single colour per block loses the entire logo.
fn encode(block: &mut [u8], pixels: [[u8; 3]; 16]) {
    let light = |[r, g, b]: [u8; 3]| u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b);
    let rgb565 = |[r, g, b]: [u8; 3]| {
        let [r, g, b] = [r, g, b].map(u16::from);
        ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
    };
    let mut lo = pixels[0];
    let mut hi = lo;
    for &p in &pixels {
        if light(p) < light(lo) {
            lo = p
        }
        if light(p) > light(hi) {
            hi = p
        }
    }
    let (mut a, mut b) = (rgb565(hi), rgb565(lo));
    if a < b {
        std::mem::swap(&mut a, &mut b);
        std::mem::swap(&mut lo, &mut hi)
    }
    block[..2].copy_from_slice(&a.to_le_bytes());
    block[2..4].copy_from_slice(&b.to_le_bytes());
    let mut indices = 0u32;
    if a != b {
        let span = light(hi).abs_diff(light(lo));
        for (i, p) in pixels.into_iter().enumerate() {
            let level = (light(hi).abs_diff(light(p)) * 3 + span / 2) / span;
            indices |= [0, 2, 3, 1][level as usize] << (i * 2);
        }
    }
    block[4..].copy_from_slice(&indices.to_le_bytes());
}
pub(crate) fn splash(mip: u32, linear: &mut [u8], pitch: usize) {
    static LEVELS: [OnceLock<Vec<u8>>; 11] = [const { OnceLock::new() }; 11];
    let Some(level) = LEVELS.get(mip as usize) else {
        return;
    };
    let row_bytes = (1024usize >> mip).max(8);
    let data = level.get_or_init(|| make_level(mip, row_bytes));
    for (row, src) in linear
        .chunks_exact_mut(pitch)
        .zip(data.chunks_exact(row_bytes))
    {
        row[..row_bytes].copy_from_slice(src);
    }
}

fn make_level(mip: u32, pitch: usize) -> Vec<u8> {
    let mut linear = vec![0; pitch * (256usize >> mip).max(1)];
    static IMAGE: OnceLock<Vec<u8>> = OnceLock::new();
    let image = IMAGE.get_or_init(|| {
        let mut image = vec![0; 512 * 1024 * 4];
        write_startup(&mut image);
        image
    });
    let step = 4usize << mip.min(10);
    for (y, row) in linear
        .chunks_exact_mut(pitch)
        .take(1024usize.div_ceil(step))
        .enumerate()
    {
        for (x, block) in row
            .chunks_exact_mut(8)
            .take(512usize.div_ceil(step))
            .enumerate()
        {
            let scale = step / 4;
            let pixels = std::array::from_fn(|k| {
                let sx = (x * step + (k % 4) * scale).min(511);
                let sy = (y * step + (k / 4) * scale).min(1023);
                let mut sums = [0u32; 3];
                let mut n = 0;
                for iy in sy..(sy + scale).min(1024) {
                    for ix in sx..(sx + scale).min(512) {
                        let i = (iy * 512 + ix) * 4;
                        for c in 0..3 {
                            sums[c] += image[i + c] as u32
                        }
                        n += 1;
                    }
                }
                sums.map(|v| ((v + n / 2) / n) as u8)
            });
            encode(block, pixels);
        }
    }
    linear
}

#[test]
fn phone_lock_writes_only_visible_bc1_blocks() {
    for mip in 0..=7 {
        let row = (1024usize >> mip).max(8);
        let rows = (256usize >> mip).max(1);
        let pitch = row.next_multiple_of(256);
        let mut dst = vec![0xcd; pitch * (rows + 1)];
        splash(mip, &mut dst, pitch);
        for line in dst[..pitch * rows].chunks_exact(pitch) {
            for block in line[..row].chunks_exact(8) {
                assert_ne!(&block[..2], &[0, 0]);
                let a = u16::from_le_bytes([block[0], block[1]]);
                let b = u16::from_le_bytes([block[2], block[3]]);
                assert!(a > b || (a == b && block[4..] == [0; 4]));
            }
            assert!(line[row..].iter().all(|&b| b == 0xcd));
        }
        assert!(dst[pitch * rows..].iter().all(|&b| b == 0xcd));
    }
}
