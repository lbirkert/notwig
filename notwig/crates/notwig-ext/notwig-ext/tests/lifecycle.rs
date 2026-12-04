use std::collections::BTreeMap;

use notwig_ext::ExtensionHost;
use notwig_ext_api::ExtensionStatus;

fn preload_once_module() -> String {
    r#"(module
  (memory (export "memory") 1)
  (global $preloads (mut i32) (i32.const 0))
  (func (export "notwig_abi_version") (result i32) i32.const 10)
  (func (export "notwig_alloc") (param i32) (result i32) i32.const 4096)
  (func (export "notwig_free") (param i32 i32))
  (func (export "notwig_ext_preload") (result i32)
    global.get $preloads
    i32.const 1
    i32.add
    global.set $preloads
    global.get $preloads
    i32.const 1
    i32.eq
    if (result i32) i32.const 0 else i32.const -1 end)
  (func (export "notwig_ext_load") (result i32) i32.const 0)
  (func (export "notwig_device_describe") (param i32 i32) (result i64) i64.const 0)
  (func (export "notwig_device_create") (param i32 i32) (result i32) i32.const -1)
  (func (export "notwig_device_destroy") (param i32))
  (func (export "notwig_device_prepare") (param i32 i32 i32 i32) (result i32) i32.const 0)
  (func (export "notwig_device_set_param") (param i32 i32 i32 i32 f64) (result i32) i32.const 0)
  (func (export "notwig_device_process") (param i32 i32 i32 i32 i32 i64 i32) (result i32) i32.const 0)
  (func (export "notwig_device_latency") (param i32) (result i32) i32.const 0)
  (func (export "notwig_device_draw") (param i32 i32 i32) (result i64) i64.const 0)
)"#
    .to_owned()
}

#[test]
fn preload_phase_runs_once_per_wasm_instance() {
    let root = std::env::temp_dir().join(format!("notwig-lifecycle-{}", uuid::Uuid::new_v4()));
    let extension = root.join("com.test.lifecycle");
    std::fs::create_dir_all(&extension).unwrap();
    let manifest = serde_json::json!({
        "id": "com.test.lifecycle",
        "name": "Lifecycle",
        "vendor": "Test",
        "version": "0.1.0",
        "api_version": 10,
        "entrypoints": [{ "entrypoint": "extension.wasm", "target": "wasm" }]
    });
    std::fs::write(
        extension.join("extension.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
    std::fs::write(
        extension.join("extension.wasm"),
        wat::parse_str(preload_once_module()).unwrap(),
    )
    .unwrap();

    let host = ExtensionHost::load(&root, &BTreeMap::new()).expect("load host");
    assert_eq!(host.infos().len(), 1);
    assert_eq!(host.infos()[0].status, ExtensionStatus::Loaded);

    let _ = std::fs::remove_dir_all(root);
}
