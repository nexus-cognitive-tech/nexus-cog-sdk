//! Nexus Cog SDK — single-import facade for the entire cognitive stack.
//!
//! ```rust,ignore
//! use nexus_cog_sdk::prelude::*;
//! ```
//!
//! All engine crates are re-exported under their canonical names.

pub use nexus_cog_core;
pub use nexus_cog_palace;
pub use nexus_cog_brain;
pub use nexus_cog_cognitive;
pub use nexus_cog_patterns;
pub use nexus_cog_provenance;
pub use nexus_cog_causal;
pub use nexus_cog_intel;
pub use nexus_cog_intent;
pub use nexus_cog_antifragile;

pub mod prelude {
    pub use nexus_cog_core::*;
    pub use nexus_cog_palace::*;
    pub use nexus_cog_brain::*;
    pub use nexus_cog_cognitive::*;
    pub use nexus_cog_patterns::*;
    pub use nexus_cog_provenance::*;
    pub use nexus_cog_causal::*;
    pub use nexus_cog_intel::*;
    pub use nexus_cog_intent::*;
    pub use nexus_cog_antifragile::*;
}
