---
status: accepted
---

# A textured material has no tint colour

A texture is drawn as its image, unmodified. The bundle carries no tint colour for a
textured material, a consumer does not multiply the image by the MATERIAL node's `argb`,
and a producer does not rewrite `argb` or the image to imitate a tint. A host material
that tints its texture (SketchUp "colourise", Revit's appearance tint) arrives untinted.

This is a deferral, decided 2026-12-15, not a judgement that tint is unwanted. Every way
of carrying it has a cost, and nobody yet knows how much host tinting matters to people
viewing models. Deciding now would mean choosing a compromise without that evidence.

## Why the obvious answer does not work

The usual convention is base colour × base texture, with `argb` as the base colour. That
only works when the host's flat colour *is* its tint, and it is not:

- **SketchUp** has one colour per material. On a colourised texture it is the tint. On an
  ordinary textured material it is the average colour of the image, so multiplying by it
  darkens the texture.
- **Revit** keeps them apart. `argb` is the shading colour; the tint is a different colour
  on the render appearance, with its own on/off switch, and the two usually differ. The
  shading colour is often derived from the finished look, texture included.

So `argb` cannot be read as a tint without knowing, per material, whether the host meant
it as one.

## Considered options

- **Multiply by `argb` by default.** Rejected: wrong for every ordinary textured SketchUp
  material and for Revit, as above.
- **The producer writes the host tint into `argb`.** Rejected: `argb` is what a consumer
  draws with textures off or unavailable. Revit models would change colour in every
  viewer that shows flat materials, for the sake of a texture feature.
- **A separate tint colour on `textures` or `textured_materials`.** Keeps `argb` intact
  and is the cleanest shape in the bundle. Not taken now: it needs a second colour beside
  the existing one in the viewer's `.dat` material, or a flag to switch the multiply on,
  and the viewer side does not want a per-material tint on current evidence.
- **The producer bakes the tint into the image.** Needs no format change. Not taken now:
  it puts image decoding and re-encoding into every producer, and one host image used
  with two tints becomes two images, which defeats de-duplication by hash.

## Consequences

- Colourised SketchUp textures and tinted Revit textures look different from the host.
  Producers record this as a known limit and do not work around it.
- ADR-0005's independence rule stands unchanged: geometry may carry a MATERIAL and a
  textured material, and a consumer draws one of them.
- Where a tint would live is open again. ADR-0005 said it would go on `textures` or
  `textured_materials`; that is now one option of the three that stay on the table, not
  a decision.
- **Revisit trigger:** evidence that tinted textures matter to users, such as reports of
  wrong-looking materials from tinted host models. Reopen with the options above.
