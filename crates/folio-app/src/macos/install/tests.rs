//! `install` 的测试：判断应用是否位于「应用程序」文件夹。

use super::*;

#[test]
fn applications_folders_include_the_user_one_and_subfolders() {
    let home = Path::new("/Users/me");
    for inside in [
        "/Applications/Folio.app",
        "/Applications/Utilities/Folio.app",
        "/Users/me/Applications/Folio.app",
    ] {
        assert!(
            inside_applications(Path::new(inside), Some(home)),
            "{inside}"
        );
    }
    for outside in [
        "/Users/me/Downloads/Folio.app",
        "/Volumes/Folio/Folio.app",
        "/ApplicationsOld/Folio.app",
        "/Users/other/Applications/Folio.app",
    ] {
        assert!(
            !inside_applications(Path::new(outside), Some(home)),
            "{outside}"
        );
    }
}
