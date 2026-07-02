mod andromeda;
pub mod generate;
pub(crate) mod milky_way;
pub mod model;
pub mod orbit;
pub mod palette;
pub mod spec;

pub use generate::generate;
pub use spec::{GalaxyKind, GalaxySpec, all_specs};
