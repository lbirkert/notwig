use teilbar_ext::{
    DeviceExtension, DeviceHandle, ExtensionError, ExtensionPack, ExtensionPackConfig,
    create_device, destroy_device,
    lifecycle::{run_load, run_preload},
    teilbar_ext_pack, with_device,
};

pub const PACK: ExtensionPackConfig = ExtensionPackConfig {
    id: "test.device",
    name: "Device Test",
    author: "test",
};

#[derive(Default)]
struct Gain {
    calls: u32,
}

impl DeviceExtension for Gain {
    fn descriptor(&self) -> Vec<u8> {
        b"gain-descriptor".to_vec()
    }

    fn prepare(&mut self, sample_rate: u32, block_size: u32) -> Result<(), ExtensionError> {
        if sample_rate == 0 || block_size == 0 {
            return Err(ExtensionError::new("bad format"));
        }
        Ok(())
    }

    fn latency(&self) -> u32 {
        7
    }

    fn set_param(&mut self, id: u64, value: f32) -> Result<(), ExtensionError> {
        if id == 1 && value >= 0.0 {
            Ok(())
        } else {
            Err(ExtensionError::new("bad param"))
        }
    }

    fn process(
        &mut self,
        frames: u32,
        channels: u32,
        samples: &mut [f32],
        events: &[u8],
        _sample_position: u64,
    ) -> Result<(), ExtensionError> {
        self.calls += 1;
        for sample in samples.iter_mut() {
            *sample *= 2.0;
        }
        assert_eq!(samples.len() as u32, frames * channels);
        assert!(events.is_empty() || events.len() % 12 == 0);
        Ok(())
    }
}

#[teilbar_ext_pack(PACK)]
pub fn build(pack: &mut ExtensionPack) {
    pack.adds_device("test.gain", b"gain-descriptor".to_vec(), || {
        Box::<Gain>::default()
    });
}

fn call_types() -> Vec<String> {
    let mut out = vec![0_u8; 4096];
    let len = crate::__teilbar_ext_load_native___teilbar_pack_load_build::teilbar_device_types(
        out.as_mut_ptr(),
        out.len(),
    );
    assert!(len > 0, "device types call failed");
    serde_json::from_slice(&out[..len as usize]).expect("device type list")
}

fn call_descriptor(type_id: &str) -> Vec<u8> {
    let mut out = vec![0_u8; 4096];
    let len = crate::__teilbar_ext_load_native___teilbar_pack_load_build::teilbar_device_descriptor(
        type_id.as_ptr(),
        type_id.len(),
        out.as_mut_ptr(),
        out.len(),
    );
    assert!(len > 0, "descriptor call failed");
    out[..len as usize].to_vec()
}

#[test]
fn native_device_abi_roundtrip() {
    run_preload(build).expect("preload");
    run_load(ExtensionPack::apply).expect("load");

    let types = call_types();
    assert_eq!(types, vec!["test.gain".to_owned()]);
    assert_eq!(call_descriptor("test.gain"), b"gain-descriptor");

    let handle = crate::__teilbar_ext_load_native___teilbar_pack_load_build::teilbar_device_create(
        "test.gain".as_ptr(),
        "test.gain".len(),
    );
    assert_ne!(handle, 0);
    let handle = DeviceHandle::from_raw(handle).expect("handle");

    assert_eq!(
        crate::__teilbar_ext_load_native___teilbar_pack_load_build::teilbar_device_prepare(
            handle.get(),
            48000,
            256
        ),
        0
    );
    assert_eq!(
        crate::__teilbar_ext_load_native___teilbar_pack_load_build::teilbar_device_set_param(
            handle.get(),
            1,
            0.5
        ),
        0
    );
    assert_eq!(
        crate::__teilbar_ext_load_native___teilbar_pack_load_build::teilbar_device_latency(
            handle.get()
        ),
        7
    );

    let mut samples = [1.0_f32, 2.0, 3.0, 4.0];
    let status = crate::__teilbar_ext_load_native___teilbar_pack_load_build::teilbar_device_process(
        handle.get(),
        samples.as_mut_ptr(),
        2,
        2,
        std::ptr::null(),
        0,
        99,
    );
    assert_eq!(status, 0);
    assert_eq!(samples, [2.0, 4.0, 6.0, 8.0]);

    assert_eq!(
        with_device(handle, |device| device.latency()),
        Some(7),
        "guest registry keeps the instance"
    );

    destroy_device(handle);
    assert!(with_device(handle, |device| device.latency()).is_none());

    // The guest registry can create a second independent instance.
    let second = create_device("test.gain").expect("second handle");
    assert_eq!(with_device(second, |device| device.latency()), Some(7));
    destroy_device(second);
}
