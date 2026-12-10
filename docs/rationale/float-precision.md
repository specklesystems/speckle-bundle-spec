# Float precision: where double was not needed

> A note on an oversight, not a decision. The machine reference (columns and types) is
> generated into `../reference.md` from `spec/bundle-spec.sql`.

Single precision (32-bit float) is plenty for texture coordinates and for many `MATERIAL`
node properties. The bundle stores them as double precision (64-bit float). That was a simple
oversight, not a requirement.

## Where it applies

- **Texture coordinates.** Mesh geometry blobs carry one UV pair per vertex as two 64-bit
  floats.
- **`MATERIAL` node properties.** `nodes.opacity`, `nodes.metalness`, `nodes.roughness` and
  `nodes.ior` are `DOUBLE`.

## What it means

A consumer may narrow these values to 32-bit floats. Nothing in the format relies on the
extra bits.
