//! The official schema of the [Speckle](https://speckle.systems) bundle format, generated
//! from the executable spec in
//! [speckle-bundle-spec](https://github.com/specklesystems/speckle-bundle-spec). The format
//! is described in the
//! [Speckle developer docs](https://docs.speckle.systems/developers/building-integrations/bundles).
//!
//! - [`SCHEMA_VERSION`], the [`Rel`] and [`NodeKind`] ids, and the catalog rows a
//!   producer ships ([`REL_TYPES`], [`NODE_KINDS`]).
//! - [`schemas`]: a [`ColumnSpec`] list per table (name, type, nullability).
//! - [`cols`]: the index of every column, by name.
//! - One struct per node kind, with [`NodeRow`] and the mapping between the two.
//! - One struct per row-shaped table.
//!
//! The crate has no dependencies. A writer maps [`ColumnType`] onto its own arrow or
//! parquet version.
//!
//! ```
//! use speckle_bundle_spec::{Instance, Node, NodeKind};
//!
//! let instance = Instance { transform: "1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1".into(), units: None, def_ref: 7 };
//! let row = instance.clone().into_row(42);
//! assert_eq!(row.kind, NodeKind::Instance.id());
//! assert_eq!(Node::try_from(row), Ok(Node::Instance(instance)));
//! ```

#![forbid(unsafe_code)]

// The generated modules are not rustfmt-formatted, so that `npm run generate` needs no
// Rust toolchain.
#[rustfmt::skip]
pub mod cols;
#[rustfmt::skip]
pub mod nodes;
#[rustfmt::skip]
pub mod rows;
#[rustfmt::skip]
pub mod schemas;
#[rustfmt::skip]
pub mod spec;

pub use nodes::*;
pub use rows::*;
pub use schemas::{ColumnSpec, ColumnType};
pub use spec::*;
