//! Saving, in a folder of its own. One test only: it moves the data folder of the whole process.
use circuit_clap::doc::*;

#[test]
fn a_saved_module_can_be_loaded_by_a_master_preset() {
    let dir = std::env::temp_dir().join(format!("circuit_clap_test_{}", std::process::id()));
    unsafe { std::env::set_var("XDG_DATA_HOME", &dir) };
    #[cfg(target_os = "macos")] // there the folder hangs on the home folder
    unsafe { std::env::set_var("HOME", &dir) };
    assert_eq!(scale(), 1.0);
    save_scale(1.5).unwrap();
    assert_eq!(scale(), 1.5);
    let d = factory().into_iter().rfind(|d| !d.is_effect()).unwrap();
    let keys = d.patch.blocks.iter().find(|b| b.kind == "control").unwrap();
    let file = module_file("control", "My: bass / 1").unwrap();
    assert!(file.starts_with(&dir), "would write to {file:?}");
    assert!(user_modules().is_empty());
    let mut m = Module::of(keys, "My: bass / 1");
    m.setup.as_mut().unwrap().patterns[0][0].note = -7;
    save_module(&m).unwrap();
    assert_eq!(user_modules(), [m.clone()]);
    let master = r#"{"name":"m","patch":{"blocks":[{"id":"k","type":"control","load":"My: bass / 1"},{"id":"o","type":"out"}],"cables":[]}}"#;
    let got = Doc::parse(master).unwrap();
    assert_eq!((&got.patch.blocks[0].knobs, &got.patch.blocks[0].setup), (&m.knobs, &m.setup));
    save("", &got).unwrap();
    std::fs::remove_file(file).unwrap();
    assert_eq!(user_patches().0, [(String::new(), got.clone())], "a saved patch does not need the module any more");
    let (folder, name) = split_name("Acid / 303: wet");
    let mut filed = got.clone();
    filed.name = name.into();
    save(folder, &filed).unwrap();
    assert!(file_for("Acid/303: wet").unwrap().starts_with(user_dir().unwrap().join("Acid")));
    assert_eq!(user_patches().0, [(String::new(), got), ("Acid".into(), filed)]);
    assert!(file_for("../../away").unwrap().starts_with(user_dir().unwrap()), "a name must not lead out of the folder");
    std::fs::remove_dir_all(dir).unwrap();
}

/// Projects saved before the blocks were renamed (version 0.1) still load.
#[test]
fn old_block_names_still_load() {
    let old = r#"{"name":"m","patch":{"blocks":[{"id":"f","type":"flt303"},{"id":"o","type":"out"}],"cables":[]}}"#;
    let doc = Doc::parse(old).unwrap();
    assert_eq!(doc.patch.blocks[0].kind, "acid_filter");
    assert!(serde_json::to_string(&doc).unwrap().contains("acid_filter"));
}
