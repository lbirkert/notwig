use std::path::PathBuf;
use std::sync::Arc;

use teilbar_ui::{UiFileDrag, UiInput};

#[test]
fn os_file_drags_survive_transport_encoding() {
    let input = UiInput {
        hovered_files: vec![UiFileDrag {
            path: Some(PathBuf::from("/tmp/hovered.wav")),
            name: "hovered.wav".into(),
            mime: "audio/wav".into(),
            bytes: None,
        }],
        dropped_files: vec![UiFileDrag {
            path: Some(PathBuf::from("/tmp/dropped.wav")),
            name: "dropped.wav".into(),
            mime: "audio/wav".into(),
            bytes: Some(Arc::from([1_u8, 2, 3].as_slice())),
        }],
        ..UiInput::default()
    };

    let encoded = bitcode::serialize(&input).expect("encode input");
    let decoded: UiInput = bitcode::deserialize(&encoded).expect("decode input");

    assert_eq!(decoded, input);
}
