use super::*;
use stb_core::texture::{DdsFormat, Image, encode_dds, encode_dds_as};

/// A DDS header for `width` x `height` with `mips` and a four-character code, plus `data` bytes.
fn fourcc(code: [u8; 4], width: u32, height: u32, mips: u32, data: usize) -> Vec<u8> {
    let mut b = vec![0u8; DATA_START];
    b[..4].copy_from_slice(MAGIC);
    let mut put = |at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    put(at::SIZE, HEADER_SIZE);
    put(at::FLAGS, FLAG_MIPMAPCOUNT);
    put(at::HEIGHT, height);
    put(at::WIDTH, width);
    put(at::MIPS, mips);
    put(at::PF_SIZE, PIXEL_FORMAT_SIZE);
    put(at::PF_FLAGS, PF_FOURCC);
    b[at::FOURCC..at::FOURCC + 4].copy_from_slice(&code);
    b.resize(b.len() + data, 0);
    b
}

/// Sets the `u32` at `offset`.
fn set(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

#[test]
fn reads_our_own_uncompressed_textures() {
    // The core's encoder writes 32-bit BGRA with a full mip chain.
    let image = Image::new(16, 8, vec![0; 16 * 8 * 4]).unwrap();
    let info = check_dds(&encode_dds(&image)).unwrap();
    assert_eq!((info.width, info.height, info.mips), (16, 8, 5));
    assert_eq!(info.layout, Layout::Pixels(4));
}

#[test]
fn reads_our_own_block_compressed_textures() {
    // The core's BC1 and BC3 output (T-165) passes with the block sizes DirectX uses.
    let image = Image::new(16, 8, vec![90; 16 * 8 * 4]).unwrap();
    for (format, bytes) in [(DdsFormat::Bc1, 8), (DdsFormat::Bc3, 16)] {
        let info = check_dds(&encode_dds_as(&image, format).unwrap()).unwrap();
        assert_eq!((info.width, info.height, info.mips), (16, 8, 5));
        assert_eq!(info.layout, Layout::Blocks(bytes));
    }
}

#[test]
fn sizes_block_compressed_chains() {
    // 8x8 DXT1 with 4 mips: 4 blocks, then 1, 1, 1, at 8 bytes each.
    let ok = fourcc(*b"DXT1", 8, 8, 4, 7 * 8);
    assert_eq!(check_dds(&ok).unwrap().layout, Layout::Blocks(8));
    let short = fourcc(*b"DXT5", 8, 8, 4, 7 * 16 - 1);
    assert_eq!(check_dds(&short), Err(DdsError::Truncated(112, 111)));
}

#[test]
fn cube_maps_need_six_faces() {
    // The cube flag multiplies the data needed.
    let mut cube = fourcc(*b"DXT1", 4, 4, 1, 8);
    set(&mut cube, at::CAPS2, CAPS2_CUBEMAP);
    assert_eq!(check_dds(&cube), Err(DdsError::Truncated(48, 8)));
}

#[test]
fn reads_dx10_headers() {
    // BC7 through the extended header, then an array of two and a cube flag.
    let mut bc7 = fourcc(*b"DX10", 4, 4, 1, DX10_HEADER + 16);
    set(&mut bc7, at::DXGI, 98);
    assert_eq!(check_dds(&bc7).unwrap().layout, Layout::Blocks(16));
    set(&mut bc7, at::DX10_ARRAY, 2);
    assert_eq!(check_dds(&bc7), Err(DdsError::Truncated(32, 16)));
    set(&mut bc7, at::DX10_ARRAY, 1);
    set(&mut bc7, at::DX10_MISC, DX10_MISC_CUBE);
    assert_eq!(check_dds(&bc7), Err(DdsError::Truncated(96, 16)));
    set(&mut bc7, at::DXGI, 1234);
    assert_eq!(check_dds(&bc7), Err(DdsError::UnknownDxgi(1234)));
    let cut = fourcc(*b"DX10", 4, 4, 1, 4);
    assert_eq!(check_dds(&cut), Err(DdsError::TooShort));
}

#[test]
fn a_crafted_array_size_cannot_overflow() {
    // 16384x16384 RGBA32F with 15 mips in an array of 2^32 - 1: from the PR 18 review.
    let mut b = fourcc(*b"DX10", 16_384, 16_384, 15, DX10_HEADER);
    set(&mut b, at::DXGI, 2);
    set(&mut b, at::DX10_ARRAY, u32::MAX);
    assert_eq!(check_dds(&b), Err(DdsError::TooLarge));
}

#[test]
fn knows_the_formats_ac_uses() {
    // Every listed family maps to a layout; others are refused.
    for code in [b"DXT1", b"ATI1", b"BC4U", b"BC4S"] {
        assert_eq!(fourcc_layout(*code), Ok(Layout::Blocks(8)));
    }
    for code in [b"DXT3", b"DXT5", b"ATI2", b"BC5U"] {
        assert_eq!(fourcc_layout(*code), Ok(Layout::Blocks(16)));
    }
    assert!(matches!(fourcc_layout(*b"XYZW"), Err(DdsError::UnknownFourCc(c)) if c == "XYZW"));
    assert_eq!(dxgi_layout(71), Ok(Layout::Blocks(8)));
    assert_eq!(dxgi_layout(77), Ok(Layout::Blocks(16)));
    assert_eq!(dxgi_layout(2), Ok(Layout::Pixels(16)));
    assert_eq!(dxgi_layout(10), Ok(Layout::Pixels(8)));
    assert_eq!(dxgi_layout(87), Ok(Layout::Pixels(4)));
    assert_eq!(dxgi_layout(85), Ok(Layout::Pixels(2)));
    assert_eq!(dxgi_layout(61), Ok(Layout::Pixels(1)));
}

#[test]
fn refuses_malformed_headers() {
    // Each broken field gets its own error.
    assert_eq!(check_dds(b"DDS "), Err(DdsError::TooShort));
    let good = fourcc(*b"DXT1", 4, 4, 1, 8);
    let mut b = good.clone();
    b[0] = b'X';
    assert_eq!(check_dds(&b), Err(DdsError::BadMagic));
    let mut b = good.clone();
    set(&mut b, at::SIZE, 100);
    assert_eq!(check_dds(&b), Err(DdsError::BadHeader));
    let mut b = good.clone();
    set(&mut b, at::CAPS2, CAPS2_VOLUME);
    assert_eq!(check_dds(&b), Err(DdsError::Volume));
    assert_eq!(
        check_dds(&fourcc(*b"DXT1", 0, 4, 1, 8)),
        Err(DdsError::BadSize(0, 4))
    );
    assert_eq!(
        check_dds(&fourcc(*b"DXT1", 4, 4, 4, 64)),
        Err(DdsError::BadMipCount(4))
    );
    assert_eq!(
        check_dds(&fourcc(*b"DXT1", 6, 4, 1, 64)),
        Err(DdsError::NotBlockAligned(6, 4))
    );
    let mut b = good;
    set(&mut b, at::PF_FLAGS, 0);
    assert!(matches!(check_dds(&b), Err(DdsError::UnknownFourCc(_))));
    let mut b = fourcc(*b"\0\0\0\0", 4, 4, 1, 64);
    set(&mut b, at::PF_FLAGS, 0x40);
    set(&mut b, at::BIT_COUNT, 12);
    assert_eq!(check_dds(&b), Err(DdsError::BadBitCount(12)));
}

#[test]
fn a_missing_mip_flag_means_one_mip() {
    // Without the flag the count field is ignored.
    let mut b = fourcc(*b"DXT1", 4, 4, 9, 8);
    set(&mut b, at::FLAGS, 0);
    assert_eq!(check_dds(&b).unwrap().mips, 1);
}

#[test]
fn mip_limits_follow_the_longest_side() {
    // 1x1 has one level; 16x2 has five.
    assert_eq!(max_mips(1, 1), 1);
    assert_eq!(max_mips(16, 2), 5);
    assert_eq!(mip_bytes(Layout::Blocks(8), 1, 1), 8);
    assert_eq!(mip_bytes(Layout::Pixels(4), 3, 2), 24);
}

#[test]
fn errors_describe_themselves() {
    // One line per case, with the numbers that matter.
    let all = [
        DdsError::TooShort,
        DdsError::BadMagic,
        DdsError::BadHeader,
        DdsError::BadSize(0, 1),
        DdsError::NotBlockAligned(6, 4),
        DdsError::BadMipCount(9),
        DdsError::UnknownFourCc("XYZW".into()),
        DdsError::UnknownDxgi(7),
        DdsError::BadBitCount(12),
        DdsError::Volume,
        DdsError::Truncated(10, 5),
        DdsError::TooLarge,
    ];
    for e in all {
        assert!(!e.to_string().is_empty() && !e.to_string().contains('\n'));
    }
    assert!(DdsError::Truncated(10, 5).to_string().contains("10 bytes"));
}
