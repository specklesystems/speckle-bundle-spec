// Emit packages/rust/src/spec.rs — schema version, live Rel / NodeKind enums and the
// full catalog rows (retired ids included) a producer ships as rel_types / node_kinds.
import { writeFileSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { OUT, GENERATED_HEADER, relTypes, nodeKinds, wrapModes, schemaVersion } from './lib/duck.mjs'
import { screamingToPascal } from './lib/types.mjs'

const str = (v) => JSON.stringify(String(v))
const opt = (v) => (v == null ? 'None' : `Some(${str(v)})`)
const live = (rows) => rows.filter((r) => r.status !== 'retired')

function idEnum(name, doc, rows) {
  const variants = rows.map((r) => `    ${screamingToPascal(r.name)} = ${r.id},`).join('\n')
  const all = rows.map((r) => `        ${name}::${screamingToPascal(r.name)},`).join('\n')
  const names = rows
    .map((r) => `            ${name}::${screamingToPascal(r.name)} => ${str(r.name)},`)
    .join('\n')
  const fromId = rows
    .map((r) => `            ${r.id} => Ok(${name}::${screamingToPascal(r.name)}),`)
    .join('\n')
  return `/// ${doc}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ${name} {
${variants}
}

impl ${name} {
    /// Every live id, in ascending order.
    pub const ALL: &'static [${name}] = &[
${all}
    ];

    /// The id written to the bundle.
    pub const fn id(self) -> i32 {
        self as i32
    }

    /// The catalog name, as the spec spells it.
    pub const fn name(self) -> &'static str {
        match self {
${names}
        }
    }
}

impl TryFrom<i32> for ${name} {
    type Error = UnknownId;

    /// Fails for a retired id and for one this version of the spec does not define.
    fn try_from(id: i32) -> Result<Self, UnknownId> {
        match id {
${fromId}
            other => Err(UnknownId(other)),
        }
    }
}`
}

export function emitRust() {
  const rels = relTypes()
  const kinds = nodeKinds()

  const relRows = rels
    .map(
      (r) =>
        `    RelTypeRow { id: ${r.id}, name: ${str(r.name)}, src_ns: ${opt(r.src_ns)}, dst_ns: ${opt(r.dst_ns)}, status: ${str(r.status)}, ord_semantics: ${opt(r.ord_semantics)} },`
    )
    .join('\n')
  const kindRows = kinds
    .map(
      (k) =>
        `    NodeKindRow { id: ${k.id}, name: ${str(k.name)}, status: ${str(k.status)}, subtype_values: ${opt(k.subtype_values)} },`
    )
    .join('\n')

  const out =
    GENERATED_HEADER('rs') +
    `//! Speckle bundle vocabulary (schema_version ${schemaVersion()}).

use std::fmt;

/// The \`meta.schema_version\` a writer stamps into every bundle.
pub const SCHEMA_VERSION: &str = ${str(schemaVersion())};

/// An id that is retired or not defined by this version of the spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnknownId(pub i32);

impl fmt::Display for UnknownId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "id {} is retired or not in schema_version {}", self.0, SCHEMA_VERSION)
    }
}

impl std::error::Error for UnknownId {}

${idEnum('Rel', 'Live relation ids (typed envelope edges).', live(rels))}

${idEnum('NodeKind', 'Live node-kind ids (synthetic envelope nodes).', live(kinds))}

${idEnum('WrapMode', 'Values of `textures.wrap_u` / `wrap_v`.', live(wrapModes()))}

/// One \`rel_types\` catalog row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelTypeRow {
    pub id: i32,
    pub name: &'static str,
    pub src_ns: Option<&'static str>,
    pub dst_ns: Option<&'static str>,
    pub status: &'static str,
    pub ord_semantics: Option<&'static str>,
}

/// One \`node_kinds\` catalog row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeKindRow {
    pub id: i32,
    pub name: &'static str,
    pub status: &'static str,
    pub subtype_values: Option<&'static str>,
}

/// The full \`rel_types\` catalog, retired rows included (ids are retired in place, never reused).
pub const REL_TYPES: &[RelTypeRow] = &[
${relRows}
];

/// The full \`node_kinds\` catalog, retired rows included.
pub const NODE_KINDS: &[NodeKindRow] = &[
${kindRows}
];
`

  mkdirSync(OUT.rs, { recursive: true })
  const file = join(OUT.rs, 'spec.rs')
  writeFileSync(file, out)
  return file
}

if (import.meta.url === `file://${process.argv[1]}`) console.log('wrote', emitRust())
