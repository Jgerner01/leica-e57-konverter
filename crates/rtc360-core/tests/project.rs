//! Zweck: Dateivollständigkeit und Posen an synthetischen Projekten prüfen.
//! Hardware: keine. Autor: Codex für Johann Gerner.
use rtc360_core::{MARKER, TOC, inspect_project};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
struct Fixture {
    root: PathBuf,
}
impl Fixture {
    fn new(references: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "rtc360-tests-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        // create_dir verhindert die Übernahme eines bereits bestehenden Testverzeichnisses.
        fs::create_dir(&root).unwrap();
        let setup = root.join("job/setup");
        fs::create_dir_all(&setup).unwrap();
        fs::write(root.join(MARKER), "").unwrap();
        fs::write(root.join("job").join(TOC), "<Job/>").unwrap();
        fs::write(
            setup.join(TOC),
            format!(
                "<Setup Id=\"scan-1\" Name=\"Prüfung\" Status=\"Completed\">{references}</Setup>"
            ),
        )
        .unwrap();
        Self { root }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let parent = std::env::temp_dir().canonicalize().unwrap();
        let target = self.root.canonicalize().unwrap();
        assert!(target.starts_with(&parent) && target != parent);
        fs::remove_dir_all(target).unwrap();
    }
}
#[test]
fn missing_slice_is_reported_without_hiding_the_scan() {
    let fixture = Fixture::new("<ScanSlice filename=\"missing.scan\"/>");
    let project = inspect_project(&fixture.root).unwrap();
    assert_eq!(project.scans.len(), 1);
    assert_eq!(project.scans[0].scan_files, 0);
    assert!(
        project.scans[0]
            .warnings
            .iter()
            .any(|w| w.contains("missing.scan"))
    );
}
#[test]
fn referenced_files_and_position_are_associated_by_id() {
    let fixture =
        Fixture::new("<ScanSlice filename=\"part.scan\"/><ImagingSlice filename=\"camera.img\"/>");
    fs::write(fixture.root.join("job/setup/part.scan"), b"fixture").unwrap();
    fs::write(fixture.root.join("job/setup/camera.img"), b"fixture").unwrap();
    fs::write(fixture.root.join("job/SetupPositions"), r#"<Positions><SetupPosition SetupId="other" Pose="bad"/><SetupPosition SetupId="scan-1" Pose="[[1,0,0,12],[0,1,0,0],[0,0,1,0],[0,0,0,1]]"/></Positions>"#).unwrap();
    let project = inspect_project(&fixture.root.join(MARKER)).unwrap();
    let scan = &project.scans[0];
    assert_eq!((scan.scan_files, scan.image_files), (1, 1));
    assert_eq!(scan.pose.unwrap()[0][3], 12.0);
    assert!(scan.warnings.is_empty());
}
#[test]
fn traversal_reference_is_not_read() {
    let fixture = Fixture::new("<ScanSlice filename=\"../outside.scan\"/>");
    fs::write(fixture.root.join("job/outside.scan"), b"outside").unwrap();
    let project = inspect_project(&fixture.root).unwrap();
    assert_eq!(project.scans[0].bytes, 0);
    assert!(
        project.scans[0]
            .warnings
            .iter()
            .any(|w| w.contains("Ungültiger Dateiverweis"))
    );
}
#[test]
fn malformed_setup_is_a_visible_project_warning() {
    let fixture = Fixture::new("");
    fs::write(fixture.root.join("job/setup").join(TOC), "<Setup>").unwrap();
    let project = inspect_project(&fixture.root).unwrap();
    assert!(project.scans.is_empty());
    assert!(project.warnings.iter().any(|w| w.contains("setup")));
}
