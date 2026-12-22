//! Compile TOML catalogs for the same NSH translation API used by `nsh run`.
use std::{collections::BTreeMap, env, fs, path::Path};

fn flatten(prefix: &str, value: &toml::Value, out: &mut BTreeMap<String, String>) {
    match value {
        toml::Value::String(text) => {
            assert!(
                out.insert(prefix.to_owned(), text.clone()).is_none(),
                "duplicate translation: {prefix}"
            );
        }
        toml::Value::Table(table) => {
            for (key, value) in table {
                let key = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten(&key, value, out);
            }
        }
        _ => panic!("translation {prefix} must be a string"),
    }
}

fn read_catalogs(dir: &Path, catalogs: &mut BTreeMap<String, BTreeMap<String, String>>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut paths: Vec<_> = fs::read_dir(dir)
        .expect("locales directory")
        .map(|e| e.expect("locale entry").path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            read_catalogs(&path, catalogs);
            continue;
        }
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        let locale = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("locale filename")
            .rsplit('.')
            .next()
            .unwrap()
            .to_owned();
        let value: toml::Value = toml::from_str(&fs::read_to_string(&path).expect("read locale"))
            .expect("valid TOML locale");
        flatten("", &value, catalogs.entry(locale).or_default());
    }
}

fn main() {
    let root = env::var("CARGO_MANIFEST_DIR").unwrap();
    let mut catalogs = BTreeMap::new();
    read_catalogs(&Path::new(&root).join("locales"), &mut catalogs);
    let out = env::var("OUT_DIR").unwrap();
    fs::write(
        Path::new(&out).join("translations.json"),
        serde_json::to_vec(&catalogs).unwrap(),
    )
    .expect("write compiled NSH translations");
}
