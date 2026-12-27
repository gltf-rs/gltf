use gltf_json::{material::Material, texture::Sampler};
use serde_json::to_value;

#[test]
fn default_material_matches_empty_material() {
    let empty: Material = serde_json::from_str("{}").unwrap();
    assert_eq!(
        to_value(Material::DEFAULT_MATERIAL).unwrap(),
        to_value(empty).unwrap()
    );
}

#[test]
fn default_sampler_matches_empty_sampler() {
    let empty: Sampler = serde_json::from_str("{}").unwrap();
    assert_eq!(
        to_value(Sampler::DEFAULT_SAMPLER).unwrap(),
        to_value(empty).unwrap()
    );
}
