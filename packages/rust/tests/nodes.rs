use speckle_bundle_spec::{
    Color, Container, Definition, Instance, Level, Material, Node, NodeError, NodeKind, NodeRow,
    NODE_KINDS,
};

fn one_of_each() -> Vec<Node> {
    vec![
        Definition {
            name: Some("door".into()),
            def_ref: None,
        }
        .into(),
        Instance {
            transform: "1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1".into(),
            units: Some("mm".into()),
            def_ref: 3,
        }
        .into(),
        Material {
            name: None,
            argb: -1,
            opacity: 1.0,
            metalness: 0.0,
            roughness: 0.5,
            emissive: Some(0),
            ior: None,
        }
        .into(),
        Color { argb: 0x00FF_00FF }.into(),
        Level {
            name: Some("Level 1".into()),
            elevation: Some(3.2),
        }
        .into(),
        Container {
            name: None,
            def_ref: Some(9),
            subtype: "Model".into(),
            gh_topology: None,
        }
        .into(),
    ]
}

#[test]
fn every_live_kind_is_covered_here() {
    let mut covered: Vec<NodeKind> = one_of_each().iter().map(Node::kind).collect();
    covered.sort_by_key(|k| k.id());
    assert_eq!(covered, NodeKind::ALL);
}

#[test]
fn a_kind_survives_the_trip_through_a_row() {
    for (id, node) in one_of_each().into_iter().enumerate() {
        let row = node.clone().into_row(id as i32);
        assert_eq!(row.id, id as i32);
        assert_eq!(row.kind, node.kind().id());
        assert_eq!(Node::try_from(row), Ok(node));
    }
}

#[test]
fn into_row_fills_only_the_columns_the_kind_declares() {
    let row = Level {
        name: None,
        elevation: Some(3.2),
    }
    .into_row(5);
    let expected = NodeRow {
        id: 5,
        kind: NodeKind::Level.id(),
        name: None,
        def_ref: None,
        transform: None,
        units: None,
        subtype: None,
        argb: None,
        opacity: None,
        metalness: None,
        roughness: None,
        emissive: None,
        ior: None,
        elevation: Some(3.2),
        gh_topology: None,
    };
    assert_eq!(row, expected);
}

#[test]
fn a_null_in_a_required_column_is_rejected() {
    let mut row = Instance {
        transform: "t".into(),
        units: None,
        def_ref: 1,
    }
    .into_row(0);
    row.transform = None;
    assert_eq!(
        Node::try_from(row),
        Err(NodeError::MissingColumn {
            kind: NodeKind::Instance,
            column: "transform"
        })
    );
}

#[test]
fn a_level_without_an_elevation_is_a_valid_level() {
    let level = Level {
        name: Some("Level 1".into()),
        elevation: None,
    };
    let row = level.clone().into_row(0);
    assert_eq!(row.elevation, None);
    assert_eq!(Node::try_from(row), Ok(Node::Level(level)));
}

#[test]
fn columns_the_kind_does_not_declare_are_ignored() {
    let mut row = Color { argb: 7 }.into_row(0);
    row.elevation = Some(1.0);
    assert_eq!(Node::try_from(row), Ok(Node::Color(Color { argb: 7 })));
}

#[test]
fn a_retired_or_undefined_kind_is_an_error() {
    let retired = NODE_KINDS
        .iter()
        .find(|k| k.status == "retired")
        .expect("the catalog keeps retired kinds");
    for kind in [retired.id, 9_999] {
        let mut row = Color { argb: 7 }.into_row(0);
        row.kind = kind;
        assert_eq!(Node::try_from(row), Err(NodeError::UnknownKind(kind)));
    }
}

#[test]
fn a_row_of_another_kind_is_rejected() {
    let row = Color { argb: 7 }.into_row(0);
    assert_eq!(
        Level::try_from(row),
        Err(NodeError::WrongKind {
            expected: NodeKind::Level,
            found: NodeKind::Color.id()
        })
    );
}
