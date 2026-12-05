//! Rust only, no wash-fps source: Babylon builds these materials itself. The
//! one place Washoi spells out a SHAGGER `ModelMaterial`, for the models it
//! builds in code (sparkles, gibs, dust, symbols, procedural pickups).
//!
//! Each new `ModelMaterial` field breaks every struct literal of it, so the
//! literals elsewhere start from [`model_material`] and name only what they
//! change. When the pinned SHAGGER has `ModelMaterial::default()`, this body
//! becomes `ModelMaterial { name: name.into(), ..Default::default() }` and
//! later fields need no change here at all.

use shagger::loader::model::gltf_model::{AlphaMode, ModelMaterial};

/// glTF's material defaults, named: white, fully metallic and rough, no
/// images, opaque, one-sided, as the loader reads a material that sets
/// nothing.
#[must_use]
pub fn model_material(name: impl Into<String>) -> ModelMaterial {
    ModelMaterial {
        name: name.into(),
        base_color: [1.0; 4],
        base_color_image: None,
        metallic: 1.0,
        roughness: 1.0,
        metallic_roughness_image: None,
        normal_image: None,
        emissive: [0.0; 3],
        emissive_image: None,
        alpha_mode: AlphaMode::Opaque,
        alpha_cutoff: 0.5,
        double_sided: false,
    }
}
