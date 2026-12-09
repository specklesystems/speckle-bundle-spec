// Emit packages/rust/src/schemas.rs — a typed column descriptor per produced table.
// Library-agnostic like the C# and Python descriptors: the crate has no dependencies,
// and a writer maps ColumnType onto its own arrow / parquet version once.
import { writeFileSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { OUT, GENERATED_HEADER, tableColumns } from './lib/duck.mjs'
import { mapType, RS_COL_TYPES } from './lib/types.mjs'

export function emitRustSchemas() {
  const byTable = {}
  for (const c of tableColumns()) (byTable[c.table_name] ??= []).push(c)

  const tables = Object.entries(byTable)
    .map(([table, cols]) => {
      const fields = cols
        .map(
          (c) =>
            `    ColumnSpec { name: ${JSON.stringify(c.column_name)}, ty: ColumnType::${mapType(c.data_type).rsCol}, nullable: ${c.is_nullable ? 'true' : 'false'} },`
        )
        .join('\n')
      return `/// Columns of \`${table}\`, in parquet field order.\npub const ${table.toUpperCase()}: &[ColumnSpec] = &[\n${fields}\n];`
    })
    .join('\n\n')

  const byTableRows = Object.keys(byTable)
    .map((t) => `    (${JSON.stringify(t)}, ${t.toUpperCase()}),`)
    .join('\n')

  const out =
    GENERATED_HEADER('rs') +
    `//! Per-table column descriptors: name, physical type and nullability, in parquet field order.

/// Physical type of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColumnType {
${RS_COL_TYPES.map((t) => `    ${t},`).join('\n')}
}

/// One column of a table. \`nullable: false\` is the spec's NOT NULL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColumnSpec {
    pub name: &'static str,
    pub ty: ColumnType,
    pub nullable: bool,
}

${tables}

/// Every table by its spec name.
pub const BY_TABLE: &[(&str, &[ColumnSpec])] = &[
${byTableRows}
];

/// The columns of the table called \`name\`, or \`None\` when the spec has no such table.
pub fn table(name: &str) -> Option<&'static [ColumnSpec]> {
    BY_TABLE.iter().find(|(table, _)| *table == name).map(|(_, columns)| *columns)
}
`

  mkdirSync(OUT.rs, { recursive: true })
  const file = join(OUT.rs, 'schemas.rs')
  writeFileSync(file, out)
  return file
}

if (import.meta.url === `file://${process.argv[1]}`) console.log('wrote', emitRustSchemas())
