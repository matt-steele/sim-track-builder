//! Unit tests for the parent module.
use super::*;

#[test]
fn every_kind_has_a_look_that_says_it_is_that_kind() {
    for kind in WallKind::ALL {
        assert_eq!(WallLook::from(kind).kind(), Some(kind));
    }
    // The diffusion parts are no kind.
    assert_eq!(WallLook::Standoff.kind(), None);
    assert_eq!(WallLook::Crash.kind(), None);
    assert_eq!(WallLook::CrashAd.kind(), None);
}

#[test]
fn looks_have_distinct_names_and_a_texture_scale() {
    let mut names: Vec<_> = WallLook::ALL.iter().map(|l| l.name()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), WallLook::ALL.len());
    for look in WallLook::ALL {
        assert!(look.tile_m() > 0.0);
    }
    assert_eq!(WallLook::Crash.tile_m(), CRASH_TILE_M);
    assert_eq!(WallLook::Armco.tile_m(), WallKind::Armco.tile_m());
}

#[test]
fn kinds_keep_their_banding_and_cut_outs() {
    for kind in WallKind::ALL {
        assert_eq!(WallLook::from(kind).banded(), kind.banded());
    }
    assert!(WallLook::Standoff.cut_out() && !WallLook::Crash.cut_out());
    assert!(WallLook::Armco.cut_out() && WallLook::Armco.steel());
    assert!(!WallLook::Standoff.steel());
    assert!(WallLook::Crash.banded() && WallLook::CrashAd.banded());
    assert!(!WallLook::Standoff.banded());
}
