// Emit packages/rust/src/nodes.rs — one struct per live node kind carrying exactly the
// columns that kind declares, the wide NodeRow the nodes table stores, and the mapping
// between the two in both directions. The mapping is generated so that no writer or
// reader hand-codes which nodes columns a kind fills.
import { writeFileSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { OUT, GENERATED_HEADER, tableColumns } from './lib/duck.mjs'
import { mapType, rustIdent, screamingToPascal } from './lib/types.mjs'
import { nodeKindFields } from './lib/kinds.mjs'

// The two nodes columns every row carries; no kind declares them.
const ROW_KEYS = ['id', 'kind']

export function emitRustKinds() {
  const kinds = nodeKindFields()
  const nodeCols = tableColumns().filter((c) => c.table_name === 'nodes')
  for (const key of ROW_KEYS) {
    const col = nodeCols.find((c) => c.column_name === key)
    if (!col || col.is_nullable || col.data_type !== 'INTEGER')
      throw new Error(`nodes.${key} must be INTEGER NOT NULL for the Rust NodeRow mapping`)
  }
  const payloadCols = nodeCols.filter((c) => !ROW_KEYS.includes(c.column_name))
  const required = payloadCols.find((c) => !c.is_nullable)
  if (required)
    throw new Error(
      `nodes.${required.column_name} is NOT NULL, but a kind that does not declare it cannot fill it`
    )

  const rowFields = nodeCols
    .map((c) => {
      const t = mapType(c.data_type).rsType
      return `    pub ${rustIdent(c.column_name)}: ${c.is_nullable ? `Option<${t}>` : t},`
    })
    .join('\n')

  const structs = kinds
    .map((k) => {
      const type = screamingToPascal(k.name)
      const cols = k.fields.map((f) => `\`${f.column}${f.optional ? '?' : ''}\``).join(', ')
      const fields = k.fields
        .map((f) => {
          const t = mapType(f.duckType).rsType
          return `    pub ${rustIdent(f.column)}: ${f.optional ? `Option<${t}>` : t},`
        })
        .join('\n')
      const declared = new Map(k.fields.map((f) => [f.column, f]))
      const intoRow = payloadCols
        .map((c) => {
          const id = rustIdent(c.column_name)
          const f = declared.get(c.column_name)
          if (!f) return `            ${id}: None,`
          return f.optional ? `            ${id}: self.${id},` : `            ${id}: Some(self.${id}),`
        })
        .join('\n')
      const fromRow = k.fields
        .map((f) => {
          const id = rustIdent(f.column)
          return f.optional
            ? `            ${id}: row.${id},`
            : `            ${id}: required(row.${id}, NodeKind::${type}, ${JSON.stringify(f.column)})?,`
        })
        .join('\n')
      return `/// ${k.description} Columns: ${cols}.
#[derive(Debug, Clone, PartialEq)]
pub struct ${type} {
${fields}
}

impl ${type} {
    /// The \`nodes\` row for this ${k.name} under the dense id \`id\`.
    pub fn into_row(self, id: i32) -> NodeRow {
        NodeRow {
            id,
            kind: NodeKind::${type}.id(),
${intoRow}
        }
    }
}

impl TryFrom<NodeRow> for ${type} {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        if row.kind != NodeKind::${type}.id() {
            return Err(NodeError::WrongKind { expected: NodeKind::${type}, found: row.kind });
        }
        Ok(${type} {
${fromRow}
        })
    }
}

impl From<${type}> for Node {
    fn from(node: ${type}) -> Node {
        Node::${type}(node)
    }
}`
    })
    .join('\n\n')

  const types = kinds.map((k) => screamingToPascal(k.name))
  const out =
    GENERATED_HEADER('rs') +
    `//! Typed node kinds and their mapping onto the wide \`nodes\` table.
//!
//! Writers build a kind and call \`into_row\`; readers convert a [\`NodeRow\`] back with
//! \`TryFrom\`, which rejects a NULL in a column the kind requires. Columns a kind does
//! not declare are written as NULL and ignored when read.

use std::fmt;

use crate::spec::NodeKind;

/// One \`nodes\` row, in column order. \`kind\` is the raw id: a bundle written against
/// another version of the spec can carry one this version does not define.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeRow {
${rowFields}
}

/// Why a [\`NodeRow\`] is not the node kind asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeError {
    /// \`kind\` is retired or not defined by this version of the spec.
    UnknownKind(i32),
    /// The row is a live kind, but not the one it was converted to.
    WrongKind { expected: NodeKind, found: i32 },
    /// A column the kind requires is NULL.
    MissingColumn { kind: NodeKind, column: &'static str },
}

impl fmt::Display for NodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NodeError::UnknownKind(kind) => write!(f, "node kind {kind} is retired or unknown"),
            NodeError::WrongKind { expected, found } => {
                write!(f, "expected a {} node (kind {}), found kind {found}", expected.name(), expected.id())
            }
            NodeError::MissingColumn { kind, column } => {
                write!(f, "{} node has NULL in required column {column}", kind.name())
            }
        }
    }
}

impl std::error::Error for NodeError {}

fn required<T>(value: Option<T>, kind: NodeKind, column: &'static str) -> Result<T, NodeError> {
    value.ok_or(NodeError::MissingColumn { kind, column })
}

${structs}

/// A node of any live kind.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
${types.map((t) => `    ${t}(${t}),`).join('\n')}
}

impl Node {
    pub fn kind(&self) -> NodeKind {
        match self {
${types.map((t) => `            Node::${t}(_) => NodeKind::${t},`).join('\n')}
        }
    }

    /// The \`nodes\` row for this node under the dense id \`id\`.
    pub fn into_row(self, id: i32) -> NodeRow {
        match self {
${types.map((t) => `            Node::${t}(node) => node.into_row(id),`).join('\n')}
        }
    }
}

impl TryFrom<NodeRow> for Node {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        match NodeKind::try_from(row.kind) {
${types.map((t) => `            Ok(NodeKind::${t}) => ${t}::try_from(row).map(Node::${t}),`).join('\n')}
            Err(_) => Err(NodeError::UnknownKind(row.kind)),
        }
    }
}
`

  mkdirSync(OUT.rs, { recursive: true })
  const file = join(OUT.rs, 'nodes.rs')
  writeFileSync(file, out)
  return file
}

if (import.meta.url === `file://${process.argv[1]}`) console.log('wrote', emitRustKinds())
