use speckle_bundle_spec::{cols, schemas, NodeKind, Rel, UnknownId, NODE_KINDS, REL_TYPES};

#[test]
fn column_indices_address_the_descriptor_of_the_same_name() {
    assert_eq!(schemas::NODES.len(), cols::nodes::COLUMN_COUNT);
    assert_eq!(schemas::NODES[cols::nodes::KIND].name, "kind");
    assert_eq!(schemas::NODES[cols::nodes::GH_TOPOLOGY].name, "gh_topology");
    assert_eq!(
        schemas::GEOMETRIES[cols::geometries::GEOMETRY_INDEX].name,
        "geometryIndex"
    );
}

#[test]
fn nullability_follows_the_spec() {
    assert!(!schemas::NODES[cols::nodes::ID].nullable);
    assert!(schemas::NODES[cols::nodes::NAME].nullable);
}

#[test]
fn tables_resolve_by_spec_name() {
    assert_eq!(schemas::table("nodes"), Some(schemas::NODES));
    assert_eq!(schemas::table("no_such_table"), None);
    for (name, columns) in schemas::BY_TABLE {
        assert!(!columns.is_empty(), "{name} has no columns");
    }
}

#[test]
fn enums_cover_exactly_the_live_catalog_rows() {
    let live_rels: Vec<i32> = REL_TYPES
        .iter()
        .filter(|r| r.status != "retired")
        .map(|r| r.id)
        .collect();
    assert_eq!(
        Rel::ALL.iter().map(|r| r.id()).collect::<Vec<_>>(),
        live_rels
    );
    let live_kinds: Vec<i32> = NODE_KINDS
        .iter()
        .filter(|k| k.status != "retired")
        .map(|k| k.id)
        .collect();
    assert_eq!(
        NodeKind::ALL.iter().map(|k| k.id()).collect::<Vec<_>>(),
        live_kinds
    );
}

#[test]
fn ids_convert_both_ways_and_retired_ids_are_refused() {
    for rel in Rel::ALL {
        assert_eq!(Rel::try_from(rel.id()), Ok(*rel));
        assert!(REL_TYPES
            .iter()
            .any(|row| row.id == rel.id() && row.name == rel.name()));
    }
    for row in REL_TYPES.iter().filter(|r| r.status == "retired") {
        assert_eq!(Rel::try_from(row.id), Err(UnknownId(row.id)));
    }
    for row in NODE_KINDS.iter().filter(|k| k.status == "retired") {
        assert_eq!(NodeKind::try_from(row.id), Err(UnknownId(row.id)));
    }
}
