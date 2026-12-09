// Emit packages/rust/src/rows.rs — one struct per row-shaped table, in DDL column
// order. Producers construct one instead of passing a dozen loose scalars, and the 1:1
// column correspondence is what stops a writer silently reordering them.
import { writeFileSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { OUT, GENERATED_HEADER } from './lib/duck.mjs'
import { mapType, rustIdent } from './lib/types.mjs'
import { tableRows } from './lib/tables.mjs'

const rs = (f) => {
  const t = mapType(f.duckType).rsType
  return f.optional ? `Option<${t}>` : t
}

export function emitRustTables() {
  const structs = tableRows()
    .map((t) => {
      const fields = t.fields.map((f) => `    pub ${rustIdent(f.column)}: ${rs(f)},`).join('\n')
      return (
        `/// One \`${t.table}\` row, in column order.\n` +
        `#[derive(Debug, Clone, PartialEq)]\n` +
        `pub struct ${t.typeName} {\n${fields}\n}`
      )
    })
    .join('\n\n')

  const out =
    GENERATED_HEADER('rs') +
    `//! One struct per row-shaped table. \`Option\` marks a nullable column.

${structs}
`

  mkdirSync(OUT.rs, { recursive: true })
  const file = join(OUT.rs, 'rows.rs')
  writeFileSync(file, out)
  return file
}

if (import.meta.url === `file://${process.argv[1]}`) console.log('wrote', emitRustTables())
