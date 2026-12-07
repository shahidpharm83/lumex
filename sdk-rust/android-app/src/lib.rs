//! Android entry point. NativeActivity loads this library and calls `android_main`,
//! which runs the same Lumex renderer as the desktop window.

use std::path::PathBuf;

use lumex_sdk::lumex_native::{run_android, AndroidApp};

/// Where the `.lumex` project lives on the device. Push it with
/// `adb push <project> /data/local/tmp/lumex/project`.
const PROJECT_DIR: &str = "/data/local/tmp/lumex/project";

#[no_mangle]
fn android_main(app: AndroidApp) {
    let project_root = PathBuf::from(PROJECT_DIR);
    // The IDE opens workspace files relative to the working directory ("." by default),
    // so start in the project folder.
    if let Err(error) = std::env::set_current_dir(&project_root) {
        eprintln!("[lumex] could not enter project folder: {error}");
    }
    if let Err(error) = run_android(app, &project_root, "main.lumex") {
        eprintln!("[lumex] android window failed: {error}");
    }
}
