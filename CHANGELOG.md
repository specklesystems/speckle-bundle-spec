# Changelog

Schema versions track `meta.schema_version` in `spec/bundle-spec.sql` — the semver
of every package this repo publishes (see `VERSIONING.md`).

## unreleased (schema_version 1.7.0, additive)

- `eav` and `type_eav` gain nullable `source_type` and `source_set` (ENG-12349, ENG-12365). `source_type` is the type name as the source format writes it; NULL when unknown, and other rows may be NULL. `source_set` is the original property-set name, written only when the flattened path does not show where that name ends. Older bundles lack the columns; a reader that does not find them keeps today's behaviour.

## schema_version 1.6.0 — the 1.5.4 additions under a minor number (no schema change)

The same schema as 1.5.4, renumbered. 1.5.4 added an optional file and optional columns
under a patch number, against `VERSIONING.md`: a consumer on a `1.5` range met the new
file and `revit_views` columns without choosing to, and a `1.5.x` bundle no longer had one
shape.
1.6.0 is the number that change should have carried (ENG-12256).

- No table, column, id or documented key differs from 1.5.4.
- 1.5.4 stays published and is superseded: pin 1.6.0. A reader treats a bundle stamped
  1.5.4 as it treats one stamped 1.6.0.

## schema_version 1.5.4 — more model health: view and sheet flags, revit_families (additive)

Released as a patch by decision, although `VERSIONING.md` makes an additive change a minor:
a 1.5.x reader can meet the new file and columns. Writers pin exactly and adopt it as
they would a minor.

The model health a customer checklist asks for, from the Rust rvextract (ENG-12256).
Rules for every model health fact: `docs/rationale/model-health.md`.

- `model` gains documented `modelHealth.*` rows, no schema change: `viewsOffSheets`,
  `viewsWithoutTemplate`, `unassignedViewTemplates`, `sheetsWithTitleBlockOnly`,
  `sheetsWithoutTitleBlock`, `lineStyles`, `fillPatterns`, `linePatterns`,
  `designOptions`, `designOptionSets`, `rasterImages`, `pdfPages`, `pointCloudInstances`,
  `coordinationModelInstances`, `topographyLinkInstances`, `unplacedRooms`,
  `unplacedAreas`, `unplacedSpaces`, `familiesWithoutInstances`,
  `modelTypesWithoutInstances`, `annotationTypesWithoutInstances`. A count the producer
  could not finish is left out, never written lower.
- `revit_views` gains `on_sheet` (views and schedules), `has_title_block` and
  `has_content` (sheets), appended and nullable, so its rows reproduce `viewsOffSheets`
  and the two sheet counts. Schedules needed `on_sheet`: their `sheet_placements` is NULL,
  so counting `sheet_placements = 0` misses unplaced schedules.
- New optional file `revit_families` (`{base}.eav.revit_families.parquet`): one row per
  family, loadable and in-place, with category, whether it is built in, type count, whether any element uses it,
  and the estimated size of its definition in the file. Its rows reproduce
  `loadableFamilies`, `inPlaceFamilies` and `familiesWithoutInstances`; largest families
  and families per category are queries on it.
- Additive: every new file and column is optional. Older bundles lack them; a reader
  treats absent as NULL.

## schema_version 1.5.3 — LEVEL elevation is optional

- `node_kinds.columns` for LEVEL becomes `name?,elevation?`. 1.2.0 marked it mandatory,
  but the Navisworks producers rebuild levels from Revit's per-element `Level` property
  tab and write NULL when that tab carries no parseable `Elevation`, and the shared C++
  writer has always accepted a level without one. The physical `nodes.elevation` column
  was always nullable, so no existing bundle changes meaning.
- Generated `Level` records now type elevation as optional (`std::optional<double>`,
  `double?`, `float | None`, `number | null`, `Option<f64>`). Rust, C++ and TypeScript
  code that builds or reads a `Level` needs that edit when it adopts this version. C# and
  Python still compile unchanged, so a reader there must remove its own "elevation is
  required" check by hand, or it keeps rejecting such levels.
- Python: the `Level` dataclass fields are now ordered `name, elevation` (optional fields
  come last), so a positional `Level(3.2, "L1")` swaps them. Pass keywords.
- Consumers that sort storeys by elevation must order NULL deterministically.

## schema_version 1.5.2 — crates.io trusted publishing (tooling)

- The Rust crate is published with crates.io trusted publishing (OIDC) instead of a
  token. No schema or generated-code change beyond the version.
- 1.5.1 has no C++ header tarball (its GitHub Release was published without one and
  releases are immutable); C++ consumers take 1.5.2.

## schema_version 1.5.1 — revit_external_links.source_path, Rust crate (additive)

- `revit_external_links` gains `source_path` (nullable, appended): for an `rvt_link`
  placement, where its supplied linked file is stored at its source, e.g.
  `Autodesk Docs://<hub>/<project>/Project Files/…/<file>.rvt`. Lets a consumer show which file a linked model came from.
  Older bundles lack the column; a reader treats absent as NULL.
- New Rust crate `speckle-bundle-spec` (crates.io, `packages/rust/`), with no dependencies:
  the `Rel` / `NodeKind` ids and catalog rows, per-table column descriptors and column
  indices, and a struct per node kind and row-shaped table. It also carries `NodeRow` and
  a generated mapping between it and each node kind, in both directions, so a writer or
  reader never hand-codes which `nodes` columns a kind fills. No schema change.
- The repository carries its `LICENSE` (Apache-2.0); the Rust crate ships it.

## schema_version 1.5.0 — revit_views, link workset and transform, more model health rows (additive)

- New optional file `revit_views` (`{base}.eav.revit_views.parquet`): the source document's
  views, view templates and sheets, one row per element, with the applied view template,
  sheet number, how many sheet viewports show the view, and plan orientation. Its rows are
  exactly what `modelHealth.views` / `viewTemplates` / `sheets` count, so a check can judge
  views and sheets by name, template and placement (ENG-11116).
- `revit_external_links` gains `workset` and `transform` (nullable, appended): the link
  instance's workset and, for `rvt_link`, its placement transform (ENG-11122). Older
  bundles lack the columns; a reader treats absent as NULL.
- `model` gains documented rows, no schema change:
  - `modelHealth.*` annotation and housekeeping counts: `modelLines`, `detailLines`,
    `referencePlanes`, `textNotes`, `textNotesNotUppercase`, `filledRegions`,
    `maskingRegions`, `dimensionsWithOverride`, `revisionClouds`, `revisions`,
    `viewFilters`, `scopeBoxes`, `sheetSets`, `parts`, `masses` (ENG-11118);
  - `projectInfo.<parameter name>`: the document's project information (ENG-11117);
  - `document.fileName`, `document.isCentral`, `document.isLocal`,
    `document.centralModelPath`, `document.lengthUnit` (ENG-11121).
- Additive: every new file and column is optional and only rvextract writes them.

## schema_version 1.4.1 — first complete registry release (patch)

- No schema change. `1.4.0` reached PyPI, nuget.org and the internal npm registry but its
  GitHub Release was created by hand before the workflow ran; the repo has immutable
  releases, so the C++ tarball could never be attached and the tag cannot be reused. The
  C++ target starts at `1.4.1` and the other targets ship `1.4.1` for one number everywhere.
- `release.yml` creates the GitHub Release with its assets in one step (draft → upload →
  publish) and refuses a release that already exists; `VERSIONING.md` says to tag with git,
  never through the GitHub "Draft a new release" UI.

## schema_version 1.4.0 — revit_warnings.warning_kind, revit_external_links.is_included (additive)

- `revit_warnings` gains `warning_kind` (NOT NULL): a closed, neutral taxonomy of each
  warning — `overlap`, `duplicate`, `room_space`, `stairs_railings`, `insert_join`,
  `mep_system`, `off_axis`, `geometry`, `other` — derived by the producer from the warning
  class. Lets every consumer group warnings the same way without its own class map; which
  kinds "need attention" stays a consumer judgement (FEA-576).
- Additive: the file is optional and only rvextract writes it.
- `revit_external_links` gains `is_included` (nullable): for an `rvt_link` row, whether that
  placement's linked model was converted into the bundle. Lets a consumer show which linked
  models a version carries from the rows it already lists. Additive: older bundles lack
  the column, and a reader treats absent as NULL.
- `model` gains the documented `modelHealth.rvtLinksIncluded` row: the number of
  `rvtLinkInstances` placements whose linked model is in the bundle. No schema change.
- First version distributed as registry packages (ENG-10426): `@speckle/bundle-spec` and
  `@speckle/bundle-spec-conformance` on npm, `speckle-bundle-spec` on PyPI,
  `Speckle.Bundle.Spec` on nuget.org and the C++ header tarball on the GitHub Release, all
  at this version. Packaging adds no schema change.

## schema_version 1.3.0 — model health files (additive)

**Two optional files and the `modelHealth.*` model rows (FEA-576)**
- `revit_warnings` (`{base}.eav.revit_warnings.parquet`): warnings Revit persists in the
  source document, one row per (warning, offending element), with the tool's display text.
  The source file stores only the internal warning class, its message selector and the
  offending elements, so `description` is the producer's reproduction of the tool's wording
  (rvextract: verified against Revit 2026 on 14 files, exact on 2,192 of 2,196 warnings).
  Offending elements are referenced by `element_application_id` (→ `objects.application_id`),
  not `object_index`: they are often not exported objects (sketch lines, reference planes).
- `revit_external_links` (`{base}.eav.revit_external_links.parquet`): linked models and linked/imported
  CAD the document references, one row per placed instance.
- `model` gains documented `modelHealth.*` rows (file size, warning / link / import counts,
  in-place families, groups, worksets, views, sheets, …). No schema change to `model`.
- Purely additive: new optional files, no existing meaning changes. Consumers that do not
  know the files ignore them.

## schema_version 1.2.0

**camera/scene view booleans are now NOT NULL**
- `camera_views.is_default`, `camera_views.is_ortho` and `scene_views.is_default`
  were declared nullable, but no producer in any language has ever been able to
  write a null into them: the .NET record has typed them non-nullable since the
  single commit that created the table, specklepy types them non-optional, and the
  native producers write no camera views at all (and a literal `true` for
  `scene_views.is_default`).
- The declaration now matches what every producer already guarantees, which lets
  the generated records carry a plain `bool` instead of `bool?` and restores
  compile-time non-nullability at the call site.
- No existing bundle changes meaning, so this is not a breaking read: nothing
  rewrites existing files, none of them can hold a null in these columns, and the
  readers coalesce anyway. Minor bump because the column semantics are tighter
  than they were, not because old data is at risk.
- Note for consumers regenerating against this: `is_ortho` sits after
  `target_x/y/z` and `units`, so those four can no longer carry defaults in
  languages that allow them only on trailing parameters.

**More columns declared NOT NULL, on the same evidence**
- `geometries.content` / `id` / `type`, `scene_views.name` / `ord` / `source` /
  `ref`, and `meta.schema_version` / `produced_by`. An audit of every producer —
  the .NET SDK and connectors, the six native extractors, and specklepy — found no
  path in any language that can write a null into them: the writer parameters are
  non-nullable types, or the value is a generated constant, a loop counter, a
  SHA256, or a total ternary with a fallback.
- `scene_views.ord` is the one that was actively wrong: the .NET writer already
  emits it as a required field, so the spec was describing something nobody wrote.
- `CONTAINER` no longer marks `subtype` optional. Every producer passes a literal
  (`Layer`, `Group`, `Model`, `MEP System`, …) and the .NET builder's parameter is
  already non-nullable. **Consumers should know this changes a read:** `subtype`
  replaced the former units overload, so a bundle written before that column
  existed carries a null there, and a strict reader will now reject it rather than
  surfacing a null subtype.
- No version bump beyond the 1.2.0 above, and no existing bundle changes meaning.

**Row records for the table-shaped writers**
- New emitters (`emit-{csharp,ts,python,cpp}-tables.mjs` + `lib/tables.mjs`) turn
  `structural_results`, `property_set_definitions` and `camera_views` into one
  record each: `generated/csharp/BundleRows.cs` and its ts/python/cpp siblings.
  Those three tables were being restated by hand in the .NET SDK as 11- and
  12-parameter method signatures and as a 24-member `CameraView` record — twice
  over for camera views and property sets, since the read side had its own mirror.
- Declaration order is the DDL column order, unconditionally. That 1:1
  correspondence is the point: the SDK's pipeline was silently reordering its own
  parameters into the writer's order for two of these tables.
- Defaults are emitted only on the maximal trailing run of nullable columns, the
  most any target language allows. Optionality comes from the DDL's `NOT NULL`;
  unlike `node_kinds.columns` there is no per-kind subset to mark, so richer
  per-row rules (structural results' three identity shapes, its exactly-one-of
  `value`/`value_text`) stay prose.
- `scene_views` is deliberately excluded: its SDK type aggregates many rows behind
  a key list, so it is not a row mirror.
- Conformance asserts every table the emitter names exists in the DDL.
- No schema bump and no change to any pre-existing generated output — nothing
  about the format changes, only what is generated from it.

**Per-kind node records generated from `node_kinds.columns`**
- `node_kinds.columns` now marks a field optional with a `?` suffix
  (`name?,argb,opacity,metalness,roughness,emissive?,ior?` for MATERIAL). The CSV
  already said which of the wide `nodes` row a kind populates; it could not say
  which of those may be NULL, so every SDK restated that per language.
- New emitters (`emit-{csharp,ts,python,cpp}-kinds.mjs`) turn each live kind into
  one record: `generated/csharp/BundleNodes.cs`, `generated/ts/bundleNodes.ts`,
  `generated/python/bundle_nodes.py`, `generated/cpp/bundle_nodes.h`. Writers
  construct one instead of passing loose scalars; readers project a `nodes` row
  into one and reject a NULL in a mandatory slot.
- **COLOR no longer declares `opacity`.** It was scaffold copy-symmetry with
  MATERIAL from the initial spec commit — no producer in any language has ever
  written it (the C++ writer nulls it explicitly), and its only readers feed a
  `.dat` channel nothing consumes. A COLOR node's alpha is its argb alpha byte.
  `nodes.opacity` now carries a COMMENT scoping it to MATERIAL.
- Conformance now asserts every live kind declares at least one column and names
  only real `nodes` columns — codegen depends on the CSV, so a typo must break the
  build rather than emit a wrong field.
- No schema bump: the physical `nodes` DDL is untouched, MATERIAL still uses
  `opacity`, and the pre-existing `generated/` outputs are byte-identical, so the
  C++ and Python pins stay valid.

**Generated Python uses PEP 604 unions**
- `Optional[X]` becomes `X | None` across `bundle_nodes.py`, `bundle_rows.py` and
  `bundle_spec.py`, dropping the `typing.Optional` import. This aligns the vendored
  output with specklepy's ruff rules, which select `UP` and do not ignore `UP045` —
  43 violations before, none after.
- The published package's `requires-python` moves from `>=3.9` to `>=3.11`, since
  `X | None` is only evaluable at runtime from 3.10. Nothing else about the generated
  API changes.

**Generated TypeScript emits type aliases, not interfaces**
- The per-kind and per-row shapes in `bundleNodes.ts`, `bundleRows.ts` and
  `RelTypeMeta` become `export type X = { … }`. Structurally identical, so no
  consumer's assignability changes.
- The reason is declaration merging: two interfaces of the same name in one scope
  merge silently, and these names — `Material`, `Color`, `Level`, `Container`,
  `Definition`, `Instance` — are exactly the ones a host or viewer package is likely
  to also declare. A type alias collides loudly instead. `RelName` and `NodeKindName`
  were already aliases; an interface cannot express a string-literal union.

## schema_version 1.1.0 — CENTERLINE

**CENTERLINE (rel 30, new) — object → geometry**
- The authored location curve of an element, as a first-class edge. A duct, pipe, conduit or
  tray IS its centerline in the authoring tool, and every downstream use of one — routing,
  length take-off, clash lines, single-line drawings — needs the curve rather than the
  tessellated tube that `DISPLAY` carries. Producers already compute the curve to place the
  element; before this rel there was nowhere in a bundle to put it.
- Two shapes under one rel, because a consumer asking "where is the axis" does not care which:
  (a) the element's own authored location curve; (b) for a point-placed MEP fitting (elbow, tee,
  cross, transition), which has no location curve at all, one segment per connector from the
  connector to the fitting's node. (b) is what closes the gap a run otherwise has at every
  fitting, is what a single-line drawing draws, and is the only shape that survives a branch —
  no single curve can express a tee. `ord` is the branch index, so (b) is multi-valued.
- Emitted for every element whose location is a curve, not only MEP: framing and wall axes are
  the same datum and the same ask. For some families the authored curve is not literally the
  centre (a Revit wall's location line follows its Location Line type parameter), so the rel
  carries the element's own location curve faithfully and a consumer needing the true centre
  offsets it.
- Its own rel rather than a role on `DISPLAY` (1) because it is **not** a render edge: a
  consumer drawing every geometry-target rel would draw the axis through the middle of the
  duct. Receivers resolve `DISPLAY`/`SOLID` exactly as before and reach `CENTERLINE` only when
  asked, so no deployed consumer changes behaviour.
- Minor bump, not major: purely additive id, no existing meaning changed. Readers built
  against 1.0.0 report it as an unknown rel and drop the edges.

The entries below shipped under `schema_version` 1.0.0 and are closed into this release; none
of them changed the vocabulary.

**Catalog primary keys aligned with the deployed bundle contract**
- `rel_types.id` is corrected to `rel_types.rel`, and `node_kinds.id` to
  `node_kinds.kind`. Existing producers, SDKs, frontend queries, and bundle files
  already use `rel` / `kind`; only the standalone executable spec used generic
  `id` names.
- Generated language APIs continue exposing catalog entries through `id`, so this
  correction does not rename generated constants or record fields. Conformance now
  guards the physical parquet column names explicitly.
- No schema bump: this restores the already-deployed wire contract before the
  standalone `id` spelling was adopted by production producers or consumers.

**Mount contract: `paths_raw` + the virtual `applicationId` path** (query conformance)
- Ratifies the mounted-schema change the three JS mount replicas shipped in
  specklesystems/speckle-server-internal#2649. No bundle-file change: the spec DDL,
  `generated/` and the golden parquet bytes are untouched — this is the *mount* contract,
  the shape an engine must expose over an unchanged bundle.
- The paths parquet now mounts as **`paths_raw`**; the public `paths` view is the raw
  dictionary `UNION ALL` a `(-1, 'applicationId')` sentinel, and `object_properties` grows
  a third arm read from `objects` (`path_index` `-1`, `value_string` = `application_id`).
  Producers carry applicationId only in `objects`, so without this the path-keyed lanes
  (filter criteria, catalogs, value lists) could not reach it. Normative for every engine,
  not a capability — the whole point is cross-engine filter parity.
- Both halves are guarded on the producer not already emitting a real `applicationId` path
  (teklaextract, specklepy), so no bundle sees duplicate rows. The golden bundle does not
  emit it, so the goldens pin the synthesized branch; `tests/query-conformance/run.mjs`
  replays the mount over a `paths_raw` that carries the path to pin the guarded branch.
- `harness.mjs` gains `pathsViewSql` / `bundleMountExtraSql` and the renaming `mountPlan`
  (SQL byte-identical to the ts-sdk original, as the replica invariant requires);
  `schema.json` lists `paths_raw` + `paths` and `objectPropertiesRowCount` 6597 → 6797
  (one virtual row per object, 200 objects); four goldens added, three updated.

**BOUNDS (rel 23) — description corrected to the whole room envelope**
- Text only; no id, namespace, status or column change, so no bump (`VERSIONING.md`:
  comment/rationale edits are additive). `generated/` is untouched by this edit — the
  descriptions live in `spec/bundle-spec.sql` and `docs/reference.md` only. `specHash`
  does change, by design.
- rel 23 was described as "Bounding wall → room object", which understated it. rvextract
  now emits BOTH halves of the envelope, undifferentiated: the plan perimeter (walls,
  columns, room separation lines) and the horizontal caps (floors, ceilings, roofs).
  Consumers wanting the plan-only footprint filter the src object by category.
  Producer side: specklesystems/speckle-converters#116.

**`meta.schema_version` is a semver string**
- `meta.schema_version` changes type `INTEGER` → `VARCHAR` and now carries the spec's
  package semver (`'1.0.0'`) instead of a bare integer. One value names the vocabulary a
  bundle was written against; minor/patch (additive) releases become visible in
  provenance instead of only the major. Generated constants follow (`SchemaVersion`,
  `kSchemaVersion`, `SCHEMA_VERSION` are strings); `publish.mjs` and a conformance
  check enforce `meta.schema_version == package.json version`.
- Not bumped: v1 was pinned but unreleased, so it is re-stamped as `1.0.0`. Readers
  must treat the column as text (old bundles carry the integer `5`/`1`).
- `migrated_from_schema_version` stays `INTEGER` — it records the legacy object-model
  vintage (2/3), a different number.

**Pinned to schema_version 1 (#22)** — the standalone spec restarts its version line at 1.

**Query conformance suite** (`conformance/query/`, ENG-9305)
- The portable suite every bundle query engine runs: one committed KB-scale synthetic
  bundle (every `bundle_files` view incl. the type tables and catalogs, `eav` across 3
  parquet row groups, geometries as 2 shards), golden `(sql, expected)` pairs, a
  `read_csv()` local-data-join case, and `schema.json` pinning the mounted-schema
  invariant (filename → view, schema-per-alias, the `object_properties` union view,
  geometry shards never mounted). `harness.mjs` carries the loader, mount plan and
  result comparison for the JS engines; `README.md` is the engine-facing contract.
- Reference runner `tests/query-conformance/run.mjs` joins `npm test`;
  `npm run build:query-fixture` regenerates the bundle from `fixture.sql`.
- Distribution: `publish:artifacts` pins every suite file under the lock's
  `queryConformance` target; `verify-pin -- --query-conformance <dir>` checks a
  vendored copy. No format change.

**Reference point moves to eav.model; meta.reference_point_* removed**
- The reference-point record now lives ONLY as model-scoped eav rows in the
  `model` file: `referencePoint.kind` / `.transform` (full 16-double rigid
  transform, InstanceProxy layout) / `.units`. The former meta columns
  `reference_point_kind` / `reference_point_offset` are removed — the xyz-only
  offset for point kinds lost rotation, and meta is the wrong home for model
  data. Consumers tolerate the columns as extras on old bundles (the validator
  only requires spec columns) but must not read them.

**Container appearance: NODE_HAS_MATERIAL (28) / NODE_HAS_COLOR (29)**
- Two node→node rels carrying the authored layer/tag appearance (Rhino layer
  material, AutoCAD/Civil3D layer material, SketchUp tag material/colour) —
  previously inexpressible: producers flatten layer-inherited materials onto
  member geometry [ENG-9108], which preserves the render but erases the layer
  assignment on receive.
- Both sit at the WEAKEST tier of their ladders, so existing precedence is
  untouched: material resolves geometry > object > container (fill, rel 26);
  colour resolves object > geometry > container (override, rel 27). Producers
  keep flattening — render-only consumers never need the ladder walk.
- `NODE_HAS_COLOR` supersedes the undocumented `argb` stamped directly on
  CONTAINER rows; consumers prefer the edge and keep the argb read fallback
  for older bundles.
- Validator: dst-kind invariants (28 → MATERIAL, 29 → COLOR), vacuous when
  unemitted, fixture-tested.

**Vocabulary follow-ups: OBJECT_HAS_COLOR precedence, member ordinal contract, emitted_by refresh, member invariants** (amends #15)
- `OBJECT_HAS_COLOR` (27) precedence corrected to OVERRIDE (object > geometry >
  none) — the deliberate INVERSE of `OBJECT_HAS_MATERIAL`'s fill semantics.
  Material is intrinsic (geometry owns, object fills); colour is presentational
  (object overrides). Deployed receives already resolve object colour
  last-write-wins, and the rel's own use cases (per-object colour on deduped twin
  meshes, clash/status highlights, ByBlock-style inheritance) only work when the
  object wins. The fill wording shipped in #15 was never implemented by any
  consumer, so this is a catalog-text correction, not a behaviour change.
- Member ordinal contract made explicit: one authored member sequence per
  definition, shared by `DEFINES` (4), `DEFINES_INSTANCE` (9) and
  `DEFINES_MEMBER` (25) — matching the shipped managed emitter — so interleaved
  geometry/instance member order round-trips. `DEFINES_MEMBER` documented as
  emitted for EVERY member (instance members carry it alongside `PLACES`).
- `emitted_by` refreshed from producer source (grep of every `Rel::` emission +
  the managed pipeline call sites): rows 1–22 now name all actual emitters;
  producer vocabulary extended with `dgnextract` (and `dwgextract`/`skpextract`,
  documented in #15's column comment but used by no row until now).
- Validator: three member/association invariants, vacuous on bundles that don't
  emit the new rels — `PLACES`.dst is an INSTANCE node; `DEFINES_MEMBER` members
  carry no top-level render edge (`DISPLAY`/`SOLID`/`DISPLAY_INSTANCE` — the
  ENG-8782 double-bake shape); every `DEFINES_MEMBER` row resolves via `DEFINES`
  on (definition, ord) or a `PLACES` placement. Fixture-tested in
  `tests/validator/run.mjs`.
- Catalog text + validator + tests only ⇒ **no `schema_version` bump**: no table
  shape changed, no ids minted or retired.

**Member/appearance vocabulary: rels 24–27, unions removed; property-set/model files; `nodes.gh_topology`** (#15)
- `PLACES` (24, `object → node`): association-only tie from a render-edge-less
  definition-member object to its INSTANCE node — replaces the
  `@speckle.instance_k` eav stamp [ENG-9110]. Never a render root (that is
  `DISPLAY_INSTANCE`, now pinned as strictly a top-level render contract).
- `DEFINES_MEMBER` (25, `node → object`): definition membership on the object
  plane, where nothing is deduped; ord joins the member's `DEFINES` rows —
  replaces the `@speckle.geometry_k` eav stamp. `DEFINES` ord declared the
  member ordinal; `SOLID` (2) live.
- `OBJECT_HAS_MATERIAL` (26) / `OBJECT_HAS_COLOR` (27): object-plane appearance;
  `HAS_MATERIAL`/`HAS_COLOR` src narrowed to `geometry` only (union namespaces
  removed; pre-split bundles keep the ord=1 fallback).
- New optional files: `eav.property_set_definitions` (AEC property-set schemas —
  values stay in eav) and `eav.model` (object-less document-scoped eav rows);
  new `nodes.gh_topology` column (Grasshopper collection topology).
- Additive ⇒ no `schema_version` bump: ids minted above the retired range, old
  bundles ship their own catalogs, consumers feature-detect by rel presence.

**`IN_ASSEMBLY` (18) un-retired** (`object → object`, emitted by teklaextract)
- A source member points to its containing source assembly object. Assemblies
  remain objects because they carry stable source identity and arbitrary EAV
  properties; they are not synthetic graph nodes.
- `ord=0` identifies the main member. `ord>=1` gives secondary members and
  nested assembly members a stable source order. An assembly object can itself
  point to a parent assembly, so `IN_SUBASSEMBLY` (19) remains retired.
- Deliberately NOT `SUBELEMENT`: assembly membership is a fabrication axis
  independent from component ownership, hosting, and connectivity.
- Additive ⇒ no `schema_version` bump: the id was retired in place (never
  reused), the catalog is self-describing, and consumers feature-detect by
  relation presence.

**Named column-index constants for writers** (codegen-only)
- New generated targets — `cpp/bundle_cols.h` (`bundlespec::col::<table>::<column>`,
  include-light, no arrow), `csharp/BundleCols.cs` (`BundleCols.<Table>.<Column>`,
  `Speckle.Bundle.Spec`), `python/bundle_cols.py` (`<TABLE>.<COLUMN>`, upper snake) —
  one index constant per produced-table column plus a `columnCount` /
  `ColumnCount` / `COLUMN_COUNT`, in spec order (matches the generated schemas 1:1).
- Why: writers built their schemas FROM the spec but filled rows with hard-coded
  ordinals; the `emissive`/`ior` insertion before `elevation` (12→14 nodes columns)
  silently shifted `elevation`'s ordinal and native producers dropped every nodes
  row (valid-but-empty `envelope.nodes.parquet` → invisible models, fleet-wide).
  With named constants an insertion shifts writers automatically and a
  rename/removal is a compile/import error, never silent drift.
- Validator: new cross-table referential-integrity rule — every relation endpoint
  whose namespace (per `rel_types`) is `node` must resolve to an existing
  `nodes.id`; an EMPTY nodes table while relations reference node endpoints (the
  incident shape) and any dangling endpoint are hard errors. Regression-tested in
  `tests/validator/run.mjs` (fixture bundles, runs under `npm test`).
- Codegen + validator only ⇒ **no `schema_version` bump**: no table shape or
  catalog row changed; published cpp/python artifacts gain one file each.

**MATERIAL nodes: `name` declared + new `emissive`/`ior` columns** [ENG-8791]
- `name` (existing shared column, nullable) is now declared in MATERIAL's catalog
  columns: the authored host material name (Rhino/Revit/AutoCAD material table
  entry), so receivers recreate the host material under it instead of a
  colour-derived placeholder. Producers had always written NULL here.
- New nullable `nodes` columns `emissive` (packed ARGB; NULL = no emission —
  producers normalize black RGB to NULL, consumers default NULL to black) and
  `ior` (index of refraction, NULL = the host has no IOR concept) complete the
  universal PBR scalar set on MATERIAL. Host-specific material enums (e.g.
  Rhino `typeName`) deliberately stay out — not reducible to a cross-host
  scalar.
- Additive ⇒ no `schema_version` bump: all consumers read columns by name and
  guard absence (SDK `Has()`, viewer fallback SELECT); nullable columns are
  invisible to readers that don't ask for them.

**`HOSTED_ON` (22) un-retired** (`object → object`, emitted by rvextract)
- Revit hosting from ODA `getHostId()`: door/window → wall, fixture →
  ceiling/floor/face, window → roof. Direction is hosted element → host,
  as the retired vocabulary already specified.
- Deliberately NOT `SUBELEMENT`: ownership (`owningElemId` — curtain panels,
  mullions, railing supports) means the child is a *component* of the owner;
  hosting means the element is *placed on* the host. Legacy collapsed both into
  one `parentApplicationId` property; the graph keeps them distinct. Producer
  precedence matches legacy: a valid owner wins (SUBELEMENT), host is the
  fallback (HOSTED_ON).
- No dangling edges: emitted only when both endpoints are converted objects
  (a filtered-out host means no edge, not a property fallback).
- Additive ⇒ no `schema_version` bump: the id was retired in place (never
  reused), the catalog is self-describing, and consumers feature-detect by
  rel presence.

**`IN_GROUP` (17) un-retired** (`object → node`, emitted by managed connectors)
- Authored scene-group membership (Rhino groups, AutoCAD groups) → `CONTAINER`
  with new subtype `Group`; groups nest via `def_ref` and may overlap.
- Deliberately NOT `IN_COLLECTION`: the receive side stores IN_COLLECTION
  last-wins single-valued (it *is* the scene tree) — reusing it for groups would
  pull members out of their layer collection. IN_GROUP is a separate,
  multi-valued axis: an object keeps its layer AND its group(s).
- Additive ⇒ no `schema_version` bump: the id was retired in place (never
  reused), the catalog is self-describing, and consumers feature-detect by
  rel presence.

**New optional file: `{base}.envelope.camera_views.parquet`** (`camera_views`, `bundle_files` ord 14)
- Named camera viewpoints authored in the source model (Rhino named views, Revit 3D views,
  SketchUp scenes). One row per view: eye position + forward/up unit vectors (+ optional
  target), projection (`is_ortho`, `fov` = vertical degrees, `lens_mm`, `ortho_height`),
  optional `aspect`/`near`/`far`, `is_default` home-view flag, `units` for all length-bearing
  columns (model units, consumer scales like geometry).
- Distinct from `scene_views` (the explorer *grouping* projection — not viewpoints).
- Additive + `required=false` ⇒ **no `schema_version` bump**: old consumers skip the unknown
  optional file; consumers feature-detect and fall back when absent.

**New optional file: `{base}.eav.structural_results.parquet`** (`structural_results`, `bundle_files` ord 15)

- New **optional per-domain purpose file** `structural_results` — structural analysis +
  design results in long/tidy form. One file **per analysis domain**, shared by every
  producer in it (ETABS/CSi/SAP2000/TSD write the same schema); non-structural domains
  get their own `eav.{domain}_results.parquet`. Columns: `object_index, element_name, location,
  result_type, load_case, component, position_label, station, step, value, value_text`.
- **Backward-compatible, no `meta.schema_version` bump**: no existing table changed, and
  a consumer that doesn't recognise the file simply skips it (it's `required=false` in
  `bundle_files`). Design, the 8 ETABS/TSD type mappings, locked decisions and caveats
  live in `docs/rationale/structural-results.md`.

## schema_version 5 (pre-pin) — vocabulary harmonization

First version published as a standalone spec (extracted from the producers'
`envelope_catalog.h` / managed `EnvelopeWriter`).

**Relations**
- `IN_NETWORK` (15) **retired** → collapsed into `IN_SYSTEM` (14); the CONTAINER
  `subtype` (`MEP System` | `Network`) now distinguishes authored vs derived MEP groupings.
- `IN_SPACE` (13) **retired** — no ODA element→space membership API; spaces ship as objects (eav).
- `IN_LINE` (16), `IN_GROUP` (17), `IN_ASSEMBLY` (18), `IN_SUBASSEMBLY` (19),
  `HOSTED_ON` (22), `XREF` (20) **retired** — vocabulary-only, never emitted.
- `SOLID` (2) kept as **reserved** — planned for Rhino / Civil3D (solid vs display mesh).
- All retired ids are kept in place and never reused.

**Node kinds**
- `COLLECTION` (6) **retired** → folded into `CONTAINER` (7) with `subtype='Collection'`.
  CONTAINER is now the single grouping node; `subtype` is its only discriminator.
- `MATERIAL` (3) / `COLOR` (4) kept split — they drive different viewer render modes.

**Nodes table**
- Added `subtype` column; retired the `units`-as-subtype overload.
- Fixed-column design retained (nodes are bounded structural scaffolding; unbounded
  metadata stays on objects via eav).

Live: 15 relations, 6 node kinds.
