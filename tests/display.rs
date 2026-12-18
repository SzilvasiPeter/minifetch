use minifetch::display::fetch_from;
use std::fs;
use tempfile::tempdir;

#[test]
fn missing_drm_directory_returns_none() {
    let drm = tempdir().unwrap();
    assert_eq!(fetch_from(drm.path().join("missing")), None);
}

#[test]
fn empty_drm_directory_returns_none() {
    let drm = tempdir().unwrap();
    assert_eq!(fetch_from(drm.path()), None);
}

#[test]
fn ignores_names_without_a_connector_separator() {
    let drm = tempdir().unwrap();
    let entry = drm.path().join("card0");
    fs::create_dir(&entry).unwrap();
    fs::write(entry.join("enabled"), "enabled").unwrap();
    fs::write(entry.join("edid"), monitor_edid()).unwrap();
    assert_eq!(fetch_from(drm.path()), None);
}

// macOS filesystems reject non-UTF-8 names at creation time.
#[cfg(target_os = "linux")]
#[test]
fn non_utf8_connector_name_returns_none() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};

    let drm = tempdir().unwrap();
    let connector = drm.path().join(OsStr::from_bytes(b"card0-\xFF"));
    fs::create_dir(&connector).unwrap();
    fs::write(connector.join("enabled"), "enabled").unwrap();
    fs::write(connector.join("edid"), monitor_edid()).unwrap();
    assert_eq!(fetch_from(drm.path()), None);
}

fn connector(root: &std::path::Path) -> std::path::PathBuf {
    let path = root.join("card0-HDMI-A-1");
    fs::create_dir(&path).unwrap();
    path
}

#[test]
fn missing_enabled_file_returns_none() {
    let drm = tempdir().unwrap();
    fs::write(connector(drm.path()).join("edid"), monitor_edid()).unwrap();
    assert_eq!(fetch_from(drm.path()), None);
}

#[test]
fn disabled_connector_is_ignored() {
    let drm = tempdir().unwrap();
    let entry = connector(drm.path());
    fs::write(entry.join("enabled"), "disabled\n").unwrap();
    fs::write(entry.join("edid"), monitor_edid()).unwrap();
    assert_eq!(fetch_from(drm.path()), None);
}

#[test]
fn enabled_connector_without_edid_returns_none() {
    let drm = tempdir().unwrap();
    fs::write(connector(drm.path()).join("enabled"), "enabled\n").unwrap();
    assert_eq!(fetch_from(drm.path()), None);
}

#[test]
fn empty_or_malformed_edid_returns_none() {
    let drm = tempdir().unwrap();
    let entry = connector(drm.path());
    fs::write(entry.join("enabled"), "enabled").unwrap();
    for bytes in [b"".as_slice(), b"invalid EDID".as_slice()] {
        fs::write(entry.join("edid"), bytes).unwrap();
        assert_eq!(fetch_from(drm.path()), None);
    }
}

#[test]
fn enabled_connector_with_valid_edid_reports_display() {
    let drm = tempdir().unwrap();
    let entry = connector(drm.path());
    fs::write(entry.join("enabled"), "enabled\n").unwrap();
    fs::write(entry.join("edid"), monitor_edid()).unwrap();
    assert_eq!(
        fetch_from(drm.path()).as_deref(),
        Some("DEL, 640x480 in 24\", 59 Hz"),
    );
}

fn monitor_edid() -> [u8; 128] {
    let mut bytes = [0; 128];
    bytes[..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
    bytes[8..12].copy_from_slice(&[0x10, 0xAC, 0x01, 0x00]);
    bytes[18..23].copy_from_slice(&[1, 4, 0, 52, 32]);
    bytes[54..65].copy_from_slice(&[
        0xD6, 0x09, 0x80, 0xA0, 0x20, 0xE0, 0x2D, 0x10, 0x10, 0x60, 0xA2,
    ]);
    for offset in [72, 90, 108] {
        bytes[offset + 3] = 0x10;
    }
    bytes[127] = bytes[..127]
        .iter()
        .fold(0_u8, |sum, &byte| sum.wrapping_add(byte))
        .wrapping_neg();
    bytes
}
