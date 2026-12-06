//! Rust only, no wash-fps source: Babylon builds these materials itself. The
//! one place Washoi spells out a SHAGGER `ModelMaterial`, for the models it
//! builds in code (sparkles, gibs, dust, symbols, procedural pickups).
//!
//! Each new `ModelMaterial` field breaks every struct literal of it, so the
//! literals elsewhere start from [`model_material`] and name only what they
//! change. SHAGGER's `ModelMaterial::default()` holds glTF's defaults, so
//! later fields need no change here at all.

use shagger::loader::model::gltf_model::ModelMaterial;

/// glTF's material defaults, named: white, fully metallic and rough, no
/// images, opaque, one-sided, as the loader reads a material that sets
/// nothing.
#[must_use]
pub fn model_material(name: impl Into<String>) -> ModelMaterial {
    ModelMaterial {
        name: name.into(),
        ..Default::default()
    }
}
