use std::fs;

use teilbar::{Runtime, RuntimeConfig};

const DEVICE_WAT: &str = r#"
(module
  (memory (export "memory") 1)
  (data (i32.const 1024) "[\"test.gain\"]")
  (data (i32.const 1050) "gain")

  (func (export "teilbar_abi_version") (result i32) i32.const 0)
  (func (export "teilbar_alloc") (param i32) (result i32) i32.const 2048)
  (func (export "teilbar_free") (param i32 i32))
  (func (export "teilbar_ext_load") (result i32) i32.const 0)

  (func (export "teilbar_device_types") (param i32 i32) (result i32)
    local.get 0
    i32.const 1024
    i32.const 13
    memory.copy
    i32.const 13)

  (func (export "teilbar_device_descriptor") (param i32 i32 i32 i32) (result i32)
    local.get 2
    i32.const 1050
    i32.const 4
    memory.copy
    i32.const 4)

  (func (export "teilbar_device_create") (param i32 i32) (result i32)
    i32.const 1)

  (func (export "teilbar_device_destroy") (param i32))

  (func (export "teilbar_device_prepare") (param i32 i32 i32) (result i32)
    i32.const 0)

  (func (export "teilbar_device_set_param") (param i32 i64 f32) (result i32)
    i32.const 0)

  (func (export "teilbar_device_process") (param i32 i32 i32 i32 i32 i32 i64) (result i32) (local $p i32)
    local.get 1
    i32.const 0
    i32.add
    local.set $p
    local.get $p
    local.get $p
    f32.load
    f32.const 2.0
    f32.mul
    f32.store
    local.get 1
    i32.const 4
    i32.add
    local.set $p
    local.get $p
    local.get $p
    f32.load
    f32.const 2.0
    f32.mul
    f32.store
    local.get 1
    i32.const 8
    i32.add
    local.set $p
    local.get $p
    local.get $p
    f32.load
    f32.const 2.0
    f32.mul
    f32.store
    local.get 1
    i32.const 12
    i32.add
    local.set $p
    local.get $p
    local.get $p
    f32.load
    f32.const 2.0
    f32.mul
    f32.store
    i32.const 0)

  (func (export "teilbar_device_latency") (param i32) (result i32)
    i32.const 5))
"#;

#[test]
fn loads_devices_from_a_wasm_pack() {
    let root = tempfile::tempdir().expect("tempdir");
    let path = root.path().join("device.wasm");
    fs::write(&path, wat::parse_str(DEVICE_WAT).expect("valid wat")).expect("write wasm");

    let runtime = Runtime::builder(RuntimeConfig::default())
        .add_wasm_named("test.device", &path)
        .expect("add wasm")
        .build()
        .expect("build runtime");

    let descriptors = runtime.devices();
    assert_eq!(descriptors.len(), 1);
    assert_eq!(descriptors[0].type_id, "test.gain");
    assert_eq!(descriptors[0].descriptor, b"gain");

    let shared = runtime
        .device_instance("test.gain")
        .expect("registered device");
    let mut device = shared
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    device.prepare(48_000, 256).expect("prepare");
    device.set_param(1, 0.5).expect("set param");
    assert_eq!(device.latency(), 5);

    let mut samples = [1.0_f32, 2.0, 3.0, 4.0];
    device
        .process(2, 2, &mut samples, &[], 99)
        .expect("process block");
    assert_eq!(samples, [2.0, 4.0, 6.0, 8.0]);
}
