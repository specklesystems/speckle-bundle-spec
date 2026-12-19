# Model health

Model health is facts about an authored source file, measured when it is converted:
how many warnings, views, families, links and so on it holds. The table shapes and
every key's definition are in [`../reference.md`](../reference.md) (`model`,
`revit_warnings`, `revit_external_links`, `revit_views`, `revit_families`); this page
is the rules those definitions follow, so a new fact lands in the same place as the
existing ones (FEA-576, ENG-11115, ENG-12256).

## Two tiers

| Tier | Where | Read by |
|---|---|---|
| Totals | `modelHealth.<key>` rows of `{base}.eav.model.parquet`, one number each | Copied by the converter into the version's summary, so many versions and models can be listed in one API query without opening a bundle |
| Items | One row per element in a Revit file: `revit_warnings`, `revit_external_links`, `revit_views`, `revit_families` | Read from the bundle when someone opens one version's detail |

A total is the count of its items: the table comment of each file says which rows give
which `modelHealth.*` key, and a consumer can always reproduce the number with a
`COUNT(*)` on those rows. When an item list is wanted, the file gets a column that
states the fact, not just the inputs to it. `revit_views.on_sheet` exists because
`sheet_placements = 0` silently leaves out unplaced schedules, whose placement the
column does not hold.

Rankings and breakdowns (largest families, families per category, warnings per
problem) are queries on the items, never stored: the items are the answer to every
"top N", and storing one ranking would fix N and the sort key for every consumer.

## Rules for a new fact

1. **Name it by what it counts.** `familiesWithoutInstances`, not `unusedFamilies` or
   `purgeable`. Model health is measurement; whether a number is bad is the consumer's
   wording and may change. A count that only approximates an authoring-tool action says
   so in its definition (the "without instances" counts are not Purge Unused).
2. **Write a total only when it is certain.** An absent row means "not measured" and a
   consumer shows a dash. A producer that could not resolve part of what a count needs
   leaves the count out; it never writes the partial number. The exception is a count
   of candidates, such as the "without instances" counts: an element whose type the
   producer could not resolve does not count as a use, so the count may hold a few
   items that are in fact used, and it is still written. Its definition says so.
3. **Items carry the same rule per row.** A column the producer could not decide for a
   row is NULL, and its total is then absent. The candidate exception above holds per
   row too: `revit_families.has_instances` is false when no resolved element uses the
   family.
4. **The spec owns the list.** Every key and file is defined here before a producer
   writes it, and the frontend's list of shown metrics follows this one.
5. **Revit only, for now.** The keys follow the authoring tool's definitions. Another
   authoring tool gets its own keys and files when it gets health; nothing here is
   generic across tools.
