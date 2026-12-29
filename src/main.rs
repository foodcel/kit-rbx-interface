// No black box behind the window.
#![windows_subsystem = "windows"]

fn main() {
    #[cfg(windows)]
    studio_kit::open();
}
