---
status: proposed
---

# Textured materials live in their own tables, outside nodes

Image-based materials are three optional tables — `textured_materials`, `textures`,
`images` — each its own parquet file, and `nodes` gains no columns. Geometry reaches a
textured material through one relation, `HAS_TEXTURED_MATERIAL` (31), whose `dst`
namespace is the new `textured_material`. The references *between* the three tables
(`*_texture` → `textures.id`, `textures.image` → `images.id`) are dense-K columns, not
relations.

A textured material is independent of a MATERIAL node. Geometry may carry
`HAS_MATERIAL`, `HAS_TEXTURED_MATERIAL`, both or neither; nothing is multiplied or
tinted across the two, and a consumer picks one to draw. If tinting is ever wanted, the
tint goes on `textures` or `textured_materials`.

## Why not columns on nodes

ADR-0001 keeps `nodes` to a small, bounded set of structural scalars. Textures break
that bound: every slot needs an image, a transform and two wrap modes, so three slots
are a dozen sparse MATERIAL-only columns, and each later slot or sampling option adds
more per slot. The image bytes cannot live in `nodes` at all. A separate family keeps
`nodes` and its hot per-instance scan as they are, and a consumer that ignores
textures never opens the files.

## Considered options

- **Columns on MATERIAL nodes.** Rejected, above.
- **`textured_materials` keyed by a MATERIAL node id** (a textured material *extends* a
  node). Needs no new relation or namespace, and the three material-assignment rels and
  their precedence ladder would apply unchanged. Rejected: it couples the texture files
  to `nodes`, forces a MATERIAL node to exist for every textured material, and implies
  the scalar values and the textures combine — a rule we do not want to define.
- **Relations between the three tables.** Rejected: material → texture → image are
  fixed structural references of one table to another, like `nodes.def_ref`. As
  relations they would need two further namespaces (`texture`, `image`) that every
  namespace-aware consumer must learn, for edges nothing else traverses.

## Consequences

- One new namespace value. A consumer that switches on `dst_ns` must accept
  `textured_material`; the relation validator's node-endpoint check does not cover it,
  so the validator checks these references by hand.
- Assignment is mesh geometry only: nothing else carries texture coordinates, so a raw
  host blob (a 3dm solid) never takes one. There is no object, instance or container twin of rel
  31, so a producer flattens an inherited textured material onto the member geometry,
  as producers already do for inherited plain materials.
- Three more dense K-spaces. Density and write order by id are required, so a consumer
  indexes textures and images positionally instead of joining.
- `wrap_modes` is a spec-only catalogue (three fixed values) generated as an enum; it is
  not shipped in the bundle.
- `images` is one unsharded file at the top level, like `geometries`. The query
  conformance harness mounts only `.eav.` and `.envelope.` files, so the two small
  tables take the `envelope.` prefix and stay queryable.
- **Revisit trigger:** image payloads large enough that one `images` file approaches a
  consumer's per-file limit — then `images` shards like `geometries`, and the query
  contract's file-to-view rules need extending first.
