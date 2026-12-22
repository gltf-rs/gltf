#[test]
fn integer_valued_float_length() {
    let bytes = br#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":1}],"bufferViews":[{"buffer":0,"byteLength":1.0}]}"#;
    gltf::Gltf::from_slice(bytes).unwrap();
}

#[test]
fn integer_valued_float_index() {
    let bytes = br#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":1}],"bufferViews":[{"buffer":0.0,"byteLength":1}]}"#;
    gltf::Gltf::from_slice(bytes).unwrap();
}
