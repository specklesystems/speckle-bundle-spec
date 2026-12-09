// GENERATED FROM spec/bundle-spec.sql — DO NOT EDIT.
// Run `npm run generate` (or node codegen/generate-all.mjs) to refresh.
//! Typed node kinds and their mapping onto the wide `nodes` table.
//!
//! Writers build a kind and call `into_row`; readers convert a [`NodeRow`] back with
//! `TryFrom`, which rejects a NULL in a column the kind requires. Columns a kind does
//! not declare are written as NULL and ignored when read.

use std::fmt;

use crate::spec::NodeKind;

/// One `nodes` row, in column order. `kind` is the raw id: a bundle written against
/// another version of the spec can carry one this version does not define.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeRow {
    pub id: i32,
    pub kind: i32,
    pub name: Option<String>,
    pub def_ref: Option<i32>,
    pub transform: Option<String>,
    pub units: Option<String>,
    pub subtype: Option<String>,
    pub argb: Option<i32>,
    pub opacity: Option<f64>,
    pub metalness: Option<f64>,
    pub roughness: Option<f64>,
    pub emissive: Option<i32>,
    pub ior: Option<f64>,
    pub elevation: Option<f64>,
    pub gh_topology: Option<String>,
}

/// Why a [`NodeRow`] is not the node kind asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeError {
    /// `kind` is retired or not defined by this version of the spec.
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

/// Shared geometry template. Columns: `name?`, `def_ref?`.
#[derive(Debug, Clone, PartialEq)]
pub struct Definition {
    pub name: Option<String>,
    pub def_ref: Option<i32>,
}

impl Definition {
    /// The `nodes` row for this DEFINITION under the dense id `id`.
    pub fn into_row(self, id: i32) -> NodeRow {
        NodeRow {
            id,
            kind: NodeKind::Definition.id(),
            name: self.name,
            def_ref: self.def_ref,
            transform: None,
            units: None,
            subtype: None,
            argb: None,
            opacity: None,
            metalness: None,
            roughness: None,
            emissive: None,
            ior: None,
            elevation: None,
            gh_topology: None,
        }
    }
}

impl TryFrom<NodeRow> for Definition {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        if row.kind != NodeKind::Definition.id() {
            return Err(NodeError::WrongKind { expected: NodeKind::Definition, found: row.kind });
        }
        Ok(Definition {
            name: row.name,
            def_ref: row.def_ref,
        })
    }
}

impl From<Definition> for Node {
    fn from(node: Definition) -> Node {
        Node::Definition(node)
    }
}

/// A placement / occurrence. Columns: `transform`, `units?`, `def_ref`.
#[derive(Debug, Clone, PartialEq)]
pub struct Instance {
    pub transform: String,
    pub units: Option<String>,
    pub def_ref: i32,
}

impl Instance {
    /// The `nodes` row for this INSTANCE under the dense id `id`.
    pub fn into_row(self, id: i32) -> NodeRow {
        NodeRow {
            id,
            kind: NodeKind::Instance.id(),
            name: None,
            def_ref: Some(self.def_ref),
            transform: Some(self.transform),
            units: self.units,
            subtype: None,
            argb: None,
            opacity: None,
            metalness: None,
            roughness: None,
            emissive: None,
            ior: None,
            elevation: None,
            gh_topology: None,
        }
    }
}

impl TryFrom<NodeRow> for Instance {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        if row.kind != NodeKind::Instance.id() {
            return Err(NodeError::WrongKind { expected: NodeKind::Instance, found: row.kind });
        }
        Ok(Instance {
            transform: required(row.transform, NodeKind::Instance, "transform")?,
            units: row.units,
            def_ref: required(row.def_ref, NodeKind::Instance, "def_ref")?,
        })
    }
}

impl From<Instance> for Node {
    fn from(node: Instance) -> Node {
        Node::Instance(node)
    }
}

/// Full-PBR render asset. Columns: `name?`, `argb`, `opacity`, `metalness`, `roughness`, `emissive?`, `ior?`.
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    pub name: Option<String>,
    pub argb: i32,
    pub opacity: f64,
    pub metalness: f64,
    pub roughness: f64,
    pub emissive: Option<i32>,
    pub ior: Option<f64>,
}

impl Material {
    /// The `nodes` row for this MATERIAL under the dense id `id`.
    pub fn into_row(self, id: i32) -> NodeRow {
        NodeRow {
            id,
            kind: NodeKind::Material.id(),
            name: self.name,
            def_ref: None,
            transform: None,
            units: None,
            subtype: None,
            argb: Some(self.argb),
            opacity: Some(self.opacity),
            metalness: Some(self.metalness),
            roughness: Some(self.roughness),
            emissive: self.emissive,
            ior: self.ior,
            elevation: None,
            gh_topology: None,
        }
    }
}

impl TryFrom<NodeRow> for Material {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        if row.kind != NodeKind::Material.id() {
            return Err(NodeError::WrongKind { expected: NodeKind::Material, found: row.kind });
        }
        Ok(Material {
            name: row.name,
            argb: required(row.argb, NodeKind::Material, "argb")?,
            opacity: required(row.opacity, NodeKind::Material, "opacity")?,
            metalness: required(row.metalness, NodeKind::Material, "metalness")?,
            roughness: required(row.roughness, NodeKind::Material, "roughness")?,
            emissive: row.emissive,
            ior: row.ior,
        })
    }
}

impl From<Material> for Node {
    fn from(node: Material) -> Node {
        Node::Material(node)
    }
}

/// Raw colour override. Columns: `argb`.
#[derive(Debug, Clone, PartialEq)]
pub struct Color {
    pub argb: i32,
}

impl Color {
    /// The `nodes` row for this COLOR under the dense id `id`.
    pub fn into_row(self, id: i32) -> NodeRow {
        NodeRow {
            id,
            kind: NodeKind::Color.id(),
            name: None,
            def_ref: None,
            transform: None,
            units: None,
            subtype: None,
            argb: Some(self.argb),
            opacity: None,
            metalness: None,
            roughness: None,
            emissive: None,
            ior: None,
            elevation: None,
            gh_topology: None,
        }
    }
}

impl TryFrom<NodeRow> for Color {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        if row.kind != NodeKind::Color.id() {
            return Err(NodeError::WrongKind { expected: NodeKind::Color, found: row.kind });
        }
        Ok(Color {
            argb: required(row.argb, NodeKind::Color, "argb")?,
        })
    }
}

impl From<Color> for Node {
    fn from(node: Color) -> Node {
        Node::Color(node)
    }
}

/// A storey. Columns: `name?`, `elevation`.
#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub name: Option<String>,
    pub elevation: f64,
}

impl Level {
    /// The `nodes` row for this LEVEL under the dense id `id`.
    pub fn into_row(self, id: i32) -> NodeRow {
        NodeRow {
            id,
            kind: NodeKind::Level.id(),
            name: self.name,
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
            elevation: Some(self.elevation),
            gh_topology: None,
        }
    }
}

impl TryFrom<NodeRow> for Level {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        if row.kind != NodeKind::Level.id() {
            return Err(NodeError::WrongKind { expected: NodeKind::Level, found: row.kind });
        }
        Ok(Level {
            name: row.name,
            elevation: required(row.elevation, NodeKind::Level, "elevation")?,
        })
    }
}

impl From<Level> for Node {
    fn from(node: Level) -> Node {
        Node::Level(node)
    }
}

/// Polymorphic grouping tree. Columns: `name?`, `def_ref?`, `subtype`, `gh_topology?`.
#[derive(Debug, Clone, PartialEq)]
pub struct Container {
    pub name: Option<String>,
    pub def_ref: Option<i32>,
    pub subtype: String,
    pub gh_topology: Option<String>,
}

impl Container {
    /// The `nodes` row for this CONTAINER under the dense id `id`.
    pub fn into_row(self, id: i32) -> NodeRow {
        NodeRow {
            id,
            kind: NodeKind::Container.id(),
            name: self.name,
            def_ref: self.def_ref,
            transform: None,
            units: None,
            subtype: Some(self.subtype),
            argb: None,
            opacity: None,
            metalness: None,
            roughness: None,
            emissive: None,
            ior: None,
            elevation: None,
            gh_topology: self.gh_topology,
        }
    }
}

impl TryFrom<NodeRow> for Container {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        if row.kind != NodeKind::Container.id() {
            return Err(NodeError::WrongKind { expected: NodeKind::Container, found: row.kind });
        }
        Ok(Container {
            name: row.name,
            def_ref: row.def_ref,
            subtype: required(row.subtype, NodeKind::Container, "subtype")?,
            gh_topology: row.gh_topology,
        })
    }
}

impl From<Container> for Node {
    fn from(node: Container) -> Node {
        Node::Container(node)
    }
}

/// A node of any live kind.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Definition(Definition),
    Instance(Instance),
    Material(Material),
    Color(Color),
    Level(Level),
    Container(Container),
}

impl Node {
    pub fn kind(&self) -> NodeKind {
        match self {
            Node::Definition(_) => NodeKind::Definition,
            Node::Instance(_) => NodeKind::Instance,
            Node::Material(_) => NodeKind::Material,
            Node::Color(_) => NodeKind::Color,
            Node::Level(_) => NodeKind::Level,
            Node::Container(_) => NodeKind::Container,
        }
    }

    /// The `nodes` row for this node under the dense id `id`.
    pub fn into_row(self, id: i32) -> NodeRow {
        match self {
            Node::Definition(node) => node.into_row(id),
            Node::Instance(node) => node.into_row(id),
            Node::Material(node) => node.into_row(id),
            Node::Color(node) => node.into_row(id),
            Node::Level(node) => node.into_row(id),
            Node::Container(node) => node.into_row(id),
        }
    }
}

impl TryFrom<NodeRow> for Node {
    type Error = NodeError;

    fn try_from(row: NodeRow) -> Result<Self, NodeError> {
        match NodeKind::try_from(row.kind) {
            Ok(NodeKind::Definition) => Definition::try_from(row).map(Node::Definition),
            Ok(NodeKind::Instance) => Instance::try_from(row).map(Node::Instance),
            Ok(NodeKind::Material) => Material::try_from(row).map(Node::Material),
            Ok(NodeKind::Color) => Color::try_from(row).map(Node::Color),
            Ok(NodeKind::Level) => Level::try_from(row).map(Node::Level),
            Ok(NodeKind::Container) => Container::try_from(row).map(Node::Container),
            Err(_) => Err(NodeError::UnknownKind(row.kind)),
        }
    }
}
