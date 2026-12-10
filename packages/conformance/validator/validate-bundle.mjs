#!/usr/bin/env node
// Validate a real bundle against the spec. Usage:
//   validate-bundle <bundle-dir> [base]        (the @speckle/bundle-spec-conformance bin)
// Attaches the bundle's parquets and checks: required files present, node.kind
// and relation.rel values are known (not retired), and the nodes table carries
// the spec's columns. Run this in each PRODUCER's CI against a freshly emitted
// bundle → a producer cannot drift from the spec without going red. The spec is
// the SQL shipped in the @speckle/bundle-spec version this package depends on.
import { readdirSync } from 'node:fs'
import { join } from 'node:path'
import { packagedSpec } from '../lib/spec.mjs'

const { query, relTypes, nodeKinds, wrapModes, bundleFiles, tableColumns } = packagedSpec()

const dir = process.argv[2]
if (!dir) {
  console.error('usage: validate-bundle <bundle-dir> [base]')
  process.exit(2)
}
const files = readdirSync(dir)
// Detect base from `<base>.envelope.meta.parquet`.
let base = process.argv[3]
if (!base) {
  const m = files.find((f) => f.endsWith('.envelope.meta.parquet'))
  if (!m) {
    console.error('no *.envelope.meta.parquet in', dir)
    process.exit(2)
  }
  base = m.slice(0, -'.envelope.meta.parquet'.length)
}

const specFiles = bundleFiles()
const spec = (logical) => specFiles.find((f) => f.name === logical)
// Presence: the canonical/shard-0 file is always present if the table is.
const present = (logical) =>
  files.includes(spec(logical).file_pattern.replace('{base}', base).split('/').pop())
// Reads use the glob (covers sharded tables like geometries).
const pq = (logical) =>
  `read_parquet('${join(dir, spec(logical).file_glob.replace('{base}', base)).replace(/'/g, "''")}')`

let fails = 0
const check = (cond, msg) => {
  if (!cond) { console.error(`  ✗ ${msg}`); fails++ } else console.log(`  ✓ ${msg}`)
}

// 1. required files present.
for (const f of specFiles.filter((f) => f.required))
  check(present(f.name), `required file present: ${f.name}`)

// 2. relation.rel values are all live/reserved (never retired/unknown).
const knownRel = new Map(relTypes().map((r) => [r.id, r.status]))
const usedRels = present('relations')
  ? query(`SELECT DISTINCT rel FROM ${pq('relations')}`, { withSpec: false }).map((r) => r.rel)
  : []
for (const rel of usedRels) {
  const st = knownRel.get(rel)
  check(st === 'live' || st === 'reserved', `relation rel=${rel} is known & not retired (status=${st ?? 'UNKNOWN'})`)
}

// 3. node.kind values are all live.
const knownKind = new Map(nodeKinds().map((k) => [k.id, k.status]))
const usedKinds = present('nodes')
  ? query(`SELECT DISTINCT kind FROM ${pq('nodes')}`, { withSpec: false }).map((r) => r.kind)
  : []
for (const k of usedKinds) {
  const st = knownKind.get(k)
  check(st === 'live', `node kind=${k} is known & live (status=${st ?? 'UNKNOWN'})`)
}

// 4. every produced table carries the spec's columns (validates the generated schemas).
const byTable = {}
for (const c of tableColumns()) (byTable[c.table_name] ??= []).push(c.column_name)
for (const [table, specCols] of Object.entries(byTable)) {
  if (!present(table)) continue
  const cols = new Set(
    query(`SELECT column_name FROM (DESCRIBE SELECT * FROM ${pq(table)})`, { withSpec: false }).map((d) => d.column_name)
  )
  const missing = specCols.filter((c) => !cols.has(c))
  check(missing.length === 0, `${table}: all spec columns present${missing.length ? ` (missing: ${missing.join(', ')})` : ''}`)
}

// 5. K-space columns are dense, contiguous and unique (exactly {0..N-1}). Each spec
// comment already calls these "Dense int K"; this enforces it. The renderer's .dat
// builder sizes typed arrays to max(K)+1 and indexes positionally by K, so a gap or
// a duplicate is not cosmetic drift — it OOMs or corrupts the build. A parallel
// producer that mis-numbers a shard (or a merge that double-mints) fails HERE,
// loudly, instead of at GPU-buffer allocation in a consumer. geometries is sharded,
// so pq() reads the glob and the check spans all shards. Empty table = vacuously dense.
const kSpaces = [
  { table: 'objects', col: 'object_index' },
  { table: 'nodes', col: 'id' },
  { table: 'geometries', col: 'geometryIndex' },
  { table: 'textured_materials', col: 'id' },
  { table: 'textures', col: 'id' },
  { table: 'images', col: 'id' }
]
for (const { table, col } of kSpaces) {
  if (!present(table)) continue
  const [r] = query(
    `SELECT count(*) AS n, count(DISTINCT "${col}") AS d,
            min("${col}") AS lo, max("${col}") AS hi FROM ${pq(table)}`,
    { withSpec: false }
  )
  const n = Number(r.n)
  const dense = n === 0 || (Number(r.d) === n && Number(r.lo) === 0 && Number(r.hi) === n - 1)
  check(
    dense,
    `${table}.${col}: dense contiguous K-space (0..N-1, unique)` +
      (dense ? '' : ` — count=${r.n} distinct=${r.d} min=${r.lo} max=${r.hi} (expected 0..${n - 1})`)
  )
}

// 6. cross-table referential integrity: every relation endpoint whose namespace
// (per the rel_types catalog) is `node` must resolve to an existing nodes.id.
// THE incident shape this guards (Jul 2025, empty-nodes fleet-wide): a producer
// uploads a valid-but-EMPTY nodes parquet while relations still reference node
// endpoints — every placement edge dangles and the viewer builds 0 placements.
// Empty-nodes-with-node-refs and any individually dangling endpoint both fail
// HERE, in producer CI, instead of rendering an invisible model. Mixed
// namespaces (`geometry|instance`) are ambiguous by design and are not checked.
if (present('relations') && present('nodes')) {
  const catalog = new Map(relTypes().map((r) => [r.id, r]))
  const nodeEndpoints = usedRels.flatMap((id) => {
    const r = catalog.get(id)
    return ['src', 'dst']
      .filter((c) => r?.[`${c}_ns`] === 'node')
      .map((c) => ({ id, name: r.name, col: c }))
  })
  const nodeCount = Number(
    query(`SELECT count(*) AS n FROM ${pq('nodes')}`, { withSpec: false })[0].n
  )
  if (nodeEndpoints.length)
    check(
      nodeCount > 0,
      `nodes non-empty while relations reference node endpoints (${[...new Set(nodeEndpoints.map((e) => e.name))].join(', ')})`
    )
  for (const { id, name, col } of nodeEndpoints) {
    const [r] = query(
      `SELECT count(*) AS total, count(*) FILTER (WHERE n.id IS NULL) AS dangling
       FROM ${pq('relations')} r LEFT JOIN ${pq('nodes')} n ON r.${col} = n.id
       WHERE r.rel = ${id}`,
      { withSpec: false }
    )
    check(
      Number(r.dangling) === 0,
      `${name}(${id}).${col} → node endpoints resolve to nodes.id` +
        (Number(r.dangling) ? ` — ${r.dangling}/${r.total} dangling (nodes rows=${nodeCount})` : '')
    )
  }
}

// 7. member/association invariants (PLACES 24 / DEFINES_MEMBER 25). These rels are
// additive — every check below is vacuous on a bundle that doesn't emit them — but
// where they appear their contracts are load-bearing and fail silently downstream:
// a member object that also carries a top-level render edge bakes TWICE (once
// untransformed at the origin — the ENG-8782 shape the vocabulary exists to
// prevent), and a DEFINES_MEMBER row with neither DEFINES rows on (definition, ord)
// nor a PLACES placement is a member no consumer can reach (its layer and
// properties silently vanish from rebuilt definitions).
if (present('relations')) {
  const relByName = new Map(relTypes().map((r) => [r.name, r.id]))
  const PLACES = relByName.get('PLACES')
  const DEFINES_MEMBER = relByName.get('DEFINES_MEMBER')
  const DEFINES = relByName.get('DEFINES')
  const renderRoots = ['DISPLAY', 'SOLID', 'DISPLAY_INSTANCE'].map((n) => relByName.get(n))
  const R = pq('relations')

  if (usedRels.includes(PLACES) && present('nodes')) {
    const [r] = query(
      `SELECT count(*) AS total, count(*) FILTER (WHERE n.kind IS DISTINCT FROM 2) AS bad
       FROM ${R} r LEFT JOIN ${pq('nodes')} n ON r.dst = n.id WHERE r.rel = ${PLACES}`,
      { withSpec: false }
    )
    check(
      Number(r.bad) === 0,
      `PLACES(${PLACES}).dst → every target is an INSTANCE node` +
        (Number(r.bad) ? ` — ${r.bad}/${r.total} target a non-INSTANCE kind` : '')
    )
  }

  if (usedRels.includes(DEFINES_MEMBER)) {
    const [b] = query(
      `SELECT count(DISTINCT m.dst) AS bad FROM ${R} m
       JOIN ${R} r ON r.src = m.dst AND r.rel IN (${renderRoots.join(', ')})
       WHERE m.rel = ${DEFINES_MEMBER}`,
      { withSpec: false }
    )
    check(
      Number(b.bad) === 0,
      `DEFINES_MEMBER(${DEFINES_MEMBER}) members carry no top-level render edge (DISPLAY/SOLID/DISPLAY_INSTANCE)` +
        (Number(b.bad) ? ` — ${b.bad} member object(s) would bake twice` : '')
    )
    const [u] = query(
      `SELECT count(*) AS bad FROM ${R} m WHERE m.rel = ${DEFINES_MEMBER}
       AND NOT EXISTS (SELECT 1 FROM ${R} g WHERE g.rel = ${DEFINES} AND g.src = m.src AND g.ord = m.ord)
       AND NOT EXISTS (SELECT 1 FROM ${R} p WHERE p.rel = ${PLACES} AND p.src = m.dst)`,
      { withSpec: false }
    )
    check(
      Number(u.bad) === 0,
      `DEFINES_MEMBER(${DEFINES_MEMBER}) members resolve — DEFINES on (definition, ord) or a PLACES placement` +
        (Number(u.bad) ? ` — ${u.bad} unreachable member(s)` : '')
    )
  }
}

// 8. container appearance invariants (NODE_HAS_MATERIAL 28 / NODE_HAS_COLOR 29).
// Additive like section 7 — vacuous when unemitted. Both are node→node, so the
// generic endpoint checks can't type them: a NODE_HAS_MATERIAL pointing at a COLOR
// node (or vice versa) resolves silently to a null appearance on every consumer.
if (present('relations') && present('nodes')) {
  const relByName = new Map(relTypes().map((r) => [r.name, r.id]))
  const R = pq('relations')
  for (const [name, kind, kindName] of [
    ['NODE_HAS_MATERIAL', 3, 'MATERIAL'],
    ['NODE_HAS_COLOR', 4, 'COLOR'],
  ]) {
    const rel = relByName.get(name)
    if (!usedRels.includes(rel)) continue
    const [r] = query(
      `SELECT count(*) AS total, count(*) FILTER (WHERE n.kind IS DISTINCT FROM ${kind}) AS bad
       FROM ${R} r LEFT JOIN ${pq('nodes')} n ON r.dst = n.id WHERE r.rel = ${rel}`,
      { withSpec: false }
    )
    check(
      Number(r.bad) === 0,
      `${name}(${rel}).dst → every target is a ${kindName} node` +
        (Number(r.bad) ? ` — ${r.bad}/${r.total} target a non-${kindName} kind` : '')
    )
  }
}

// 9. textured materials (HAS_TEXTURED_MATERIAL 31 → textured_materials → textures →
// images). Additive like sections 7-8 — vacuous when unemitted. The references between
// the three tables are plain K columns, not relations, so nothing above reaches them:
// a dangling one is a texture a consumer indexes out of bounds.
{
  const one = (sql) => query(sql, { withSpec: false })[0]
  // Every non-null child[col] resolves to parent.id.
  const resolves = (child, col, parent) => {
    if (!present(parent)) {
      check(false, `${child}.${col} → ${parent}.id: the ${parent} file is present`)
      return
    }
    const r = one(
      `SELECT count(*) FILTER (WHERE c."${col}" IS NOT NULL) AS total,
              count(*) FILTER (WHERE c."${col}" IS NOT NULL AND p.id IS NULL) AS dangling
       FROM ${pq(child)} c LEFT JOIN ${pq(parent)} p ON c."${col}" = p.id`
    )
    check(
      Number(r.dangling) === 0,
      `${child}.${col} → resolves to ${parent}.id` +
        (Number(r.dangling) ? ` — ${r.dangling}/${r.total} dangling` : '')
    )
  }

  if (present('textured_materials'))
    for (const col of ['diffuse_texture', 'roughness_texture', 'metalness_texture'])
      resolves('textured_materials', col, 'textures')

  if (present('textures')) {
    resolves('textures', 'image', 'images')
    const liveWraps = wrapModes()
      .filter((w) => w.status === 'live')
      .map((w) => w.id)
      .join(', ')
    const w = one(
      `SELECT count(*) AS bad FROM ${pq('textures')}
       WHERE (wrap_u IS NOT NULL AND wrap_u NOT IN (${liveWraps}))
          OR (wrap_v IS NOT NULL AND wrap_v NOT IN (${liveWraps}))`
    )
    check(
      Number(w.bad) === 0,
      'textures.wrap_u / wrap_v are live wrap modes' +
        (Number(w.bad) ? ` — ${w.bad} row(s) with an unknown mode` : '')
    )
    const t = one(
      `SELECT count(*) AS bad FROM ${pq('textures')}
       WHERE transform IS NOT NULL
         AND (len(string_split(transform, ',')) <> 9
              OR TRY_CAST('[' || transform || ']' AS DOUBLE[]) IS NULL
              OR list_count(TRY_CAST('[' || transform || ']' AS DOUBLE[])) <> 9
              OR NOT isfinite(list_sum(TRY_CAST('[' || transform || ']' AS DOUBLE[]))))`
    )
    check(
      Number(t.bad) === 0,
      'textures.transform is NULL or 9 numbers (row-major 3x3)' +
        (Number(t.bad) ? ` — ${t.bad} malformed` : '')
    )
  }

  if (present('images')) {
    const h = one(`SELECT count(*) AS n, count(DISTINCT hash) AS d FROM ${pq('images')}`)
    check(
      Number(h.n) === Number(h.d),
      'images.hash is unique (content-hash deduped)' +
        (Number(h.n) !== Number(h.d) ? ` — ${h.n} rows, ${h.d} distinct` : '')
    )
    const hx = one(
      `SELECT count(*) AS bad FROM ${pq('images')} WHERE NOT regexp_full_match(hash, '[0-9a-f]{64}')`
    )
    check(
      Number(hx.bad) === 0,
      'images.hash is 64 lowercase hex characters (SHA-256)' +
        (Number(hx.bad) ? ` — ${hx.bad} malformed` : '')
    )
    const mt = one(
      `SELECT count(*) AS bad FROM ${pq('images')}
       WHERE NOT regexp_full_match(mime_type, 'image/[a-z0-9][a-z0-9.+-]*')`
    )
    check(
      Number(mt.bad) === 0,
      'images.mime_type is an image media type' + (Number(mt.bad) ? ` — ${mt.bad} malformed` : '')
    )
  }

  const HTM = relTypes().find((r) => r.name === 'HAS_TEXTURED_MATERIAL')?.id
  if (HTM != null && usedRels.includes(HTM)) {
    const name = `HAS_TEXTURED_MATERIAL(${HTM})`
    if (!present('textured_materials'))
      check(false, `${name}.dst → the textured_materials file is present`)
    else {
      const r = one(
        `SELECT count(*) AS total, count(*) FILTER (WHERE t.id IS NULL) AS dangling
         FROM ${pq('relations')} r LEFT JOIN ${pq('textured_materials')} t ON r.dst = t.id
         WHERE r.rel = ${HTM}`
      )
      check(
        Number(r.dangling) === 0,
        `${name}.dst → resolves to textured_materials.id` +
          (Number(r.dangling) ? ` — ${r.dangling}/${r.total} dangling` : '')
      )
    }
    if (present('geometries')) {
      const g = one(
        `SELECT count(*) AS bad FROM ${pq('relations')} r
         LEFT JOIN ${pq('geometries')} g ON g.geometryIndex = r.src
         WHERE r.rel = ${HTM} AND g.type IS DISTINCT FROM 'mesh'`
      )
      check(
        Number(g.bad) === 0,
        `${name}.src → every source is a mesh geometry` +
          (Number(g.bad) ? ` — ${g.bad} on a non-mesh or missing geometry` : '')
      )
    }
    const m = one(
      `SELECT count(*) AS bad FROM (
         SELECT src FROM ${pq('relations')} WHERE rel = ${HTM} GROUP BY src HAVING count(*) > 1)`
    )
    check(
      Number(m.bad) === 0,
      `${name}: at most one textured material per geometry` +
        (Number(m.bad) ? ` — ${m.bad} geometry K(s) with several` : '')
    )
  }
}

console.log(fails === 0 ? '\nvalidate: PASS' : `\nvalidate: ${fails} FAILURE(S)`)
process.exit(fails === 0 ? 0 : 1)
