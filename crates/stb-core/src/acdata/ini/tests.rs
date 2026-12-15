//! Unit tests for the ini writer.

use super::*;

#[test]
fn writes_sections_with_crlf_and_blank_lines_between() {
    // No blank line before the first section, one before each later one.
    let mut ini = IniWriter::default();
    ini.section("A")
        .entry("X", 1)
        .section("B")
        .entry("Y", "two");
    assert_eq!(ini.finish(), "[A]\r\nX=1\r\n\r\n[B]\r\nY=two\r\n");
}

#[test]
fn models_ini_lists_each_file_at_the_origin() {
    // Matches Mugello's layout.
    assert_eq!(
        models_ini(&["a.kn5", "b.kn5"]),
        "[MODEL_0]\r\nFILE=a.kn5\r\nPOSITION=0,0,0\r\nROTATION=0,0,0\r\n\r\n[MODEL_1]\r\nFILE=b.kn5\r\nPOSITION=0,0,0\r\nROTATION=0,0,0\r\n"
    );
    assert_eq!(models_ini(&[]), "");
}
