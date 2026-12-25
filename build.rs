use std::{env, fs, path::Path};

// https://github.com/rust-lang/cargo/issues/12673#issuecomment-1722215852
fn get_cargo_target_dir() -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR")?);
    let profile = std::env::var("PROFILE")?;
    let mut target_dir = None;
    let mut sub_path = out_dir.as_path();
    while let Some(parent) = sub_path.parent() {
        if parent.ends_with(&profile) {
            target_dir = Some(parent);
            break;
        }
        sub_path = parent;
    }
    let target_dir = target_dir.ok_or("not found")?;
    Ok(target_dir.to_path_buf())
}

fn main() {
    let target_dir = get_cargo_target_dir().expect("Unable to parse cargo target dir");

    let lib_name = "libz3.dll";
    let libz3_dst = Path::new(&target_dir).join(&lib_name);
    let z3_library_path_override =
        env::var_os("Z3_LIBRARY_PATH_OVERRIDE").expect("Z3_LIBRARY_PATH_OVERRIDE not set");
    let libz3_src = Path::new(&z3_library_path_override).join(&lib_name);
    fs::copy(libz3_src, libz3_dst).expect("Unable to copy libz3");
}
