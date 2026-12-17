//! Tests for the checksums.

use super::*;

#[test]
fn hashes_match_the_published_sha256_test_vectors() {
    // FIPS 180-4 examples: the empty message and "abc".
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn the_list_has_one_line_per_file_in_sha256sum_format() {
    let files = vec![
        TrackFile {
            path: "a.txt".to_owned(),
            bytes: b"abc".to_vec(),
        },
        TrackFile {
            path: "b.bin".to_owned(),
            bytes: Vec::new(),
        },
    ];
    let text = sums_text(&files);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0],
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a.txt"
    );
    assert!(lines[1].ends_with("  b.bin"));
    assert!(text.ends_with('\n'));
}
