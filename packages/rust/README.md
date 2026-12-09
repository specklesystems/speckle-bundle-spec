# speckle-bundle-spec

The official schema of the [Speckle](https://speckle.systems) bundle format, published by
Speckle (AEC Systems Ltd). A bundle is the set of Parquet tables a Speckle model version
is stored and exchanged as; the format is described in the
[Speckle developer docs](https://docs.speckle.systems/developers/building-integrations/bundles).

This crate is the bundle format vocabulary for Rust, generated from the executable spec in
[specklesystems/speckle-bundle-spec](https://github.com/specklesystems/speckle-bundle-spec):
`Rel` / `NodeKind` enums, the `REL_TYPES` / `NODE_KINDS` catalog rows a producer ships,
per-table column descriptors (`schemas`), column-index constants (`cols`), and one struct
per node kind and row-shaped table.

`SCHEMA_VERSION` equals the crate version and is the `meta.schema_version` a writer
stamps into every bundle.

Pin the exact version: `speckle-bundle-spec = "=X.Y.Z"`.

The crate has no dependencies. `schemas` describes each column as a name, a `ColumnType`
and a nullability flag; the writer maps `ColumnType` onto its own `arrow` / `parquet`
version.

## Nodes

The `nodes` table is one wide table shared by every node kind. Build the kind, not the
row:

```rust
use speckle_bundle_spec::{Level, Node, NodeRow};

let row: NodeRow = Level { name: Some("Level 1".into()), elevation: Some(3.2) }.into_row(0);
let node = Node::try_from(row)?; // Node::Level(..)
```

`into_row` sets `kind` and leaves every column the kind does not declare as `None`.
`TryFrom<NodeRow>` is the reverse: it fails with `NodeError` when a column the kind
requires is NULL, or when `kind` is retired or unknown to this version.

Writers pin an exact version: an additive spec release shifts the generated column
indices and adds struct fields, so adopting it is a code change.
