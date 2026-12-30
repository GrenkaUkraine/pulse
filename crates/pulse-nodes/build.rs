use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn collect(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("read built-in directory") {
        let path = entry.expect("read built-in entry").path();
        if path.is_dir() {
            collect(&path, files);
        } else {
            files.push(path);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=builtins");
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("builtins");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let mut source = String::new();
    for (name, directory, extension) in [
        ("NODE_FILES", "nodes", ".json"),
        ("TEMPLATE_FILES", "templates", ".cpp.tpl"),
        ("MODULE_FILES", "modules", ".json"),
        ("MODULE_ASSETS", "modules", ".cpp"),
        ("MODULE_HEADER_FILES", "modules", ".h"),
    ] {
        source.push_str(&format!("pub(crate) const {name}: &[(&str, &str)] = &[\n"));
        for path in &files {
            if path.starts_with(root.join(directory)) && path.to_string_lossy().ends_with(extension)
            {
                let relative = path
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                source.push_str(&format!(
                    "({relative:?}, include_str!({:?})),\n",
                    path.to_string_lossy()
                ));
            }
        }
        source.push_str("];\n");
    }
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("builtins.rs");
    fs::write(output, source).expect("write embedded built-ins");
}
