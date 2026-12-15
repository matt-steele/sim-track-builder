//! Checks the `.kn5` reader and writer against the Mugello reference track.
//!
//! Set `STB_MUGELLO_DIR` to the unpacked `mugello/` folder (from `mugello.zip`
//! in the project files) and run `cargo test --release -- --ignored`.

use stb_core::kn5::{read_kn5, write_kn5};

/// Every `.kn5` in Mugello must parse fully and write back to identical bytes.
#[test]
#[ignore = "needs the Mugello reference track; set STB_MUGELLO_DIR"]
fn mugello_rewrites_byte_for_byte() {
    // Read, parse and rewrite each file, comparing bytes.
    let dir = std::env::var("STB_MUGELLO_DIR").expect("STB_MUGELLO_DIR");
    for name in ["mugello.kn5", "1.kn5", "2.kn5", "100.kn5"] {
        let bytes = std::fs::read(format!("{dir}/{name}")).unwrap();
        let kn5 = read_kn5(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            write_kn5(&kn5).unwrap() == bytes,
            "{name} differs after rewrite"
        );
    }
}
