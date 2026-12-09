// Emit packages/rust/src/cols.rs — named column-index constants per produced table, so
// a writer addresses its column arrays by name instead of hard-coded ordinals. A spec
// column insertion shifts these automatically; a rename or removal breaks the consumer's
// compile. Mirrors bundle_cols.h and BundleCols.cs.
import { writeFileSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { OUT, GENERATED_HEADER, tableColumns } from './lib/duck.mjs'
import { snake } from './lib/types.mjs'

export function emitRustCols() {
  const byTable = {}
  for (const c of tableColumns()) (byTable[c.table_name] ??= []).push(c)

  const modules = Object.entries(byTable)
    .map(([table, cols]) => {
      const consts = cols
        .map((c, i) => `    pub const ${snake(c.column_name).toUpperCase()}: usize = ${i};`)
        .join('\n')
      return `pub mod ${table} {\n${consts}\n    pub const COLUMN_COUNT: usize = ${cols.length};\n}`
    })
    .join('\n\n')

  const out =
    GENERATED_HEADER('rs') +
    `//! Column index of every produced table's parquet field, in spec order (matches the
//! \`schemas\` descriptor order 1:1).

${modules}
`

  mkdirSync(OUT.rs, { recursive: true })
  const file = join(OUT.rs, 'cols.rs')
  writeFileSync(file, out)
  return file
}

if (import.meta.url === `file://${process.argv[1]}`) console.log('wrote', emitRustCols())
