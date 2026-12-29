//! Puts the page into one file, makes the shaders into code, and gives the program its name and icon. After a change of those: `python draw.py`
//! and `rc /fo kit.res kit.rc` in icon/.
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=icon/kit.res");
    println!("cargo:rustc-link-arg-bins={}/icon/kit.res", env!("CARGO_MANIFEST_DIR"));
    let (dir, out) = (env!("CARGO_MANIFEST_DIR"), std::env::var("OUT_DIR").unwrap());
    for file in
        ["build.mjs", "page.html", "page.js", "town.js", "host.js", "fox.png", "board/core.ts"]
    {
        println!("cargo:rerun-if-changed={file}");
    }
    let made = Command::new("node")
        .args([format!("{dir}/build.mjs"), format!("{out}/page.html")])
        .status();
    assert!(made.is_ok_and(|s| s.success()), "node could not make the page");
    println!("cargo:rerun-if-changed=src/world.hlsl");
    for (entry, target) in [("place", "vs_5_0"), ("solid", "ps_5_0"), ("flat_", "ps_5_0")] {
        std::fs::write(format!("{out}/{entry}.cso"), shader(entry, target)).unwrap();
    }
}

/// With the compiler that is part of Windows. The tests on Linux draw nothing.
#[cfg(not(windows))]
fn shader(_: &str, _: &str) -> Vec<u8> {
    vec![]
}
#[cfg(windows)]
fn shader(entry: &str, target: &str) -> Vec<u8> {
    use std::ffi::{CString, c_char, c_void};
    #[repr(C)]
    struct Blob(*const Calls);
    #[repr(C)]
    struct Calls {
        unknown: [usize; 3],
        at: unsafe extern "system" fn(*mut Blob) -> *const u8,
        long: unsafe extern "system" fn(*mut Blob) -> usize,
    }
    #[link(name = "d3dcompiler_47", kind = "raw-dylib")]
    unsafe extern "system" {
        fn D3DCompile(
            text: *const u8,
            long: usize,
            name: *const c_char,
            defines: *const c_void,
            include: *const c_void,
            entry: *const c_char,
            target: *const c_char,
            how: u32,
            effects: u32,
            code: *mut *mut Blob,
            says: *mut *mut Blob,
        ) -> i32;
    }
    let text = std::fs::read("src/world.hlsl").unwrap();
    let (entry, target) = (CString::new(entry).unwrap(), CString::new(target).unwrap());
    let (mut code, mut says) = (std::ptr::null_mut(), std::ptr::null_mut());
    const BEST: u32 = 1 << 15; // D3DCOMPILE_OPTIMIZATION_LEVEL3
    unsafe {
        let done = D3DCompile(
            text.as_ptr(),
            text.len(),
            c"src/world.hlsl".as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            entry.as_ptr(),
            target.as_ptr(),
            BEST,
            0,
            &mut code,
            &mut says,
        );
        let read = |b: *mut Blob| {
            std::slice::from_raw_parts(((*(*b).0).at)(b), ((*(*b).0).long)(b)).to_vec()
        };
        if done < 0 {
            let why = if says.is_null() { vec![] } else { read(says) };
            panic!("{}", String::from_utf8_lossy(&why));
        }
        read(code)
    }
}
