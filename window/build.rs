//! Builds the small piece of C++ between Rust and Qt.
use std::path::Path;
use std::process::Command;
use std::{env, fs};

const PARTS: [&str; 4] = ["Qt6Core", "Qt6Gui", "Qt6Qml", "Qt6QuickControls2"];

fn pkg(a: &[&str]) -> String {
    let out = Command::new("pkg-config").args(a).output().expect("pkg-config is needed to build the window");
    assert!(out.status.success(), "The files for building with Qt 6 are missing: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn main() {
    println!("cargo:rerun-if-changed=src/window.cpp");
    println!("cargo:rerun-if-changed=src/core.h");
    let words = |kind: &str| pkg(&[&[kind][..], &PARTS].concat());
    // moc writes what Qt needs to know about the class in core.h
    let folders = ["--variable=libexecdir", "--variable=bindir"].map(|v| pkg(&[v, "Qt6Core"]));
    let moc = folders.iter().map(|d| Path::new(d).join("moc")).find(|p| p.is_file()).expect("moc of Qt 6 was not found");
    let made = Command::new(moc).args(["-i", "src/core.h"]).output().expect("moc did not start");
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let out = env::var("OUT_DIR").expect("cargo sets it");
    fs::write(Path::new(&out).join("core.moc.h"), made.stdout).expect("the build folder can be written to");

    let mut c = cc::Build::new();
    c.cpp(true).std("c++17").file("src/window.cpp").include("src").include(&out).flag_if_supported("-Wno-unused-parameter");
    words("--cflags").split_whitespace().for_each(|f| {
        c.flag(f);
    });
    c.compile("bachira_window");
    for l in words("--libs").split_whitespace() {
        if let Some(l) = l.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={l}");
        } else if let Some(d) = l.strip_prefix("-L") {
            println!("cargo:rustc-link-search={d}");
        }
    }
}
