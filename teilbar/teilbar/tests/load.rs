use std::fs;

use teilbar::{Runtime, RuntimeConfig, teilbar_ext::PackStatus};
use teilbar_container::add_directory;

const WAT: &str = r#"
(module
  (memory (export "memory") 1)
  (func (export "teilbar_abi_version") (result i32) i32.const 0)
  (func (export "teilbar_alloc") (param i32) (result i32) i32.const 1024)
  (func (export "teilbar_free") (param i32 i32))
  (func (export "teilbar_ext_load") (result i32) i32.const 0)
)
"#;

#[test]
fn loads_a_minimal_wasm_extension() {
    let root = tempfile::tempdir().unwrap();
    let extension = root.path().join("com.example.hello");
    fs::create_dir(&extension).unwrap();
    fs::write(
        extension.join("pack.json"),
        r#"{
  "manifest_version": 1,
  "id": "com.example.hello",
  "name": "Hello",
  "version": "0.1.0",
  "api_version": 0,
  "entrypoints": [{ "entrypoint": "hello.wasm", "target": "wasm" }]
}"#,
    )
    .unwrap();
    fs::write(
        extension.join("hello.wasm"),
        wat::parse_str(WAT).expect("valid wat"),
    )
    .unwrap();

    let builder = add_directory(Runtime::builder(RuntimeConfig::default()), root.path()).unwrap();
    let host = builder.build().unwrap();
    assert_eq!(host.infos().len(), 1);
    assert_eq!(host.infos()[0].status, PackStatus::Loaded);
    assert_eq!(host.infos()[0].key.get(), 0);
}
