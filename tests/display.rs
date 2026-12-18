use minifetch::display::fetch_from;
use std::fs;
use tempfile::tempdir;

fn connector(root: &std::path::Path) -> std::path::PathBuf {
    let path = root.join("card0-HDMI-A-1");
    fs::create_dir(&path).unwrap();
    path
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
