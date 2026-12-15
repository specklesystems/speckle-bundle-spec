// GENERATED FROM spec/bundle-spec.sql — DO NOT EDIT.
// Run `npm run generate` (or node codegen/generate-all.mjs) to refresh.
//! Speckle bundle vocabulary (schema_version 1.5.3).

use std::fmt;

/// The `meta.schema_version` a writer stamps into every bundle.
pub const SCHEMA_VERSION: &str = "1.5.3";

/// An id that is retired or not defined by this version of the spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnknownId(pub i32);

impl fmt::Display for UnknownId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "id {} is retired or not in schema_version {}", self.0, SCHEMA_VERSION)
    }
}

impl std::error::Error for UnknownId {}

/// Live relation ids (typed envelope edges).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Rel {
    Display = 1,
    Solid = 2,
    Subelement = 3,
    Defines = 4,
    HasMaterial = 5,
    HasColor = 6,
    OnLevel = 7,
    DisplayInstance = 8,
    DefinesInstance = 9,
    InCollection = 10,
    InModel = 11,
    InRoom = 12,
    InSystem = 14,
    InGroup = 17,
    InAssembly = 18,
    ConnectsTo = 21,
    HostedOn = 22,
    Bounds = 23,
    Places = 24,
    DefinesMember = 25,
    ObjectHasMaterial = 26,
    ObjectHasColor = 27,
    NodeHasMaterial = 28,
    NodeHasColor = 29,
    Centerline = 30,
    HasTexturedMaterial = 31,
}

impl Rel {
    /// Every live id, in ascending order.
    pub const ALL: &'static [Rel] = &[
        Rel::Display,
        Rel::Solid,
        Rel::Subelement,
        Rel::Defines,
        Rel::HasMaterial,
        Rel::HasColor,
        Rel::OnLevel,
        Rel::DisplayInstance,
        Rel::DefinesInstance,
        Rel::InCollection,
        Rel::InModel,
        Rel::InRoom,
        Rel::InSystem,
        Rel::InGroup,
        Rel::InAssembly,
        Rel::ConnectsTo,
        Rel::HostedOn,
        Rel::Bounds,
        Rel::Places,
        Rel::DefinesMember,
        Rel::ObjectHasMaterial,
        Rel::ObjectHasColor,
        Rel::NodeHasMaterial,
        Rel::NodeHasColor,
        Rel::Centerline,
        Rel::HasTexturedMaterial,
    ];

    /// The id written to the bundle.
    pub const fn id(self) -> i32 {
        self as i32
    }

    /// The catalog name, as the spec spells it.
    pub const fn name(self) -> &'static str {
        match self {
            Rel::Display => "DISPLAY",
            Rel::Solid => "SOLID",
            Rel::Subelement => "SUBELEMENT",
            Rel::Defines => "DEFINES",
            Rel::HasMaterial => "HAS_MATERIAL",
            Rel::HasColor => "HAS_COLOR",
            Rel::OnLevel => "ON_LEVEL",
            Rel::DisplayInstance => "DISPLAY_INSTANCE",
            Rel::DefinesInstance => "DEFINES_INSTANCE",
            Rel::InCollection => "IN_COLLECTION",
            Rel::InModel => "IN_MODEL",
            Rel::InRoom => "IN_ROOM",
            Rel::InSystem => "IN_SYSTEM",
            Rel::InGroup => "IN_GROUP",
            Rel::InAssembly => "IN_ASSEMBLY",
            Rel::ConnectsTo => "CONNECTS_TO",
            Rel::HostedOn => "HOSTED_ON",
            Rel::Bounds => "BOUNDS",
            Rel::Places => "PLACES",
            Rel::DefinesMember => "DEFINES_MEMBER",
            Rel::ObjectHasMaterial => "OBJECT_HAS_MATERIAL",
            Rel::ObjectHasColor => "OBJECT_HAS_COLOR",
            Rel::NodeHasMaterial => "NODE_HAS_MATERIAL",
            Rel::NodeHasColor => "NODE_HAS_COLOR",
            Rel::Centerline => "CENTERLINE",
            Rel::HasTexturedMaterial => "HAS_TEXTURED_MATERIAL",
        }
    }
}

impl TryFrom<i32> for Rel {
    type Error = UnknownId;

    /// Fails for a retired id and for one this version of the spec does not define.
    fn try_from(id: i32) -> Result<Self, UnknownId> {
        match id {
            1 => Ok(Rel::Display),
            2 => Ok(Rel::Solid),
            3 => Ok(Rel::Subelement),
            4 => Ok(Rel::Defines),
            5 => Ok(Rel::HasMaterial),
            6 => Ok(Rel::HasColor),
            7 => Ok(Rel::OnLevel),
            8 => Ok(Rel::DisplayInstance),
            9 => Ok(Rel::DefinesInstance),
            10 => Ok(Rel::InCollection),
            11 => Ok(Rel::InModel),
            12 => Ok(Rel::InRoom),
            14 => Ok(Rel::InSystem),
            17 => Ok(Rel::InGroup),
            18 => Ok(Rel::InAssembly),
            21 => Ok(Rel::ConnectsTo),
            22 => Ok(Rel::HostedOn),
            23 => Ok(Rel::Bounds),
            24 => Ok(Rel::Places),
            25 => Ok(Rel::DefinesMember),
            26 => Ok(Rel::ObjectHasMaterial),
            27 => Ok(Rel::ObjectHasColor),
            28 => Ok(Rel::NodeHasMaterial),
            29 => Ok(Rel::NodeHasColor),
            30 => Ok(Rel::Centerline),
            31 => Ok(Rel::HasTexturedMaterial),
            other => Err(UnknownId(other)),
        }
    }
}

/// Live node-kind ids (synthetic envelope nodes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NodeKind {
    Definition = 1,
    Instance = 2,
    Material = 3,
    Color = 4,
    Level = 5,
    Container = 7,
}

impl NodeKind {
    /// Every live id, in ascending order.
    pub const ALL: &'static [NodeKind] = &[
        NodeKind::Definition,
        NodeKind::Instance,
        NodeKind::Material,
        NodeKind::Color,
        NodeKind::Level,
        NodeKind::Container,
    ];

    /// The id written to the bundle.
    pub const fn id(self) -> i32 {
        self as i32
    }

    /// The catalog name, as the spec spells it.
    pub const fn name(self) -> &'static str {
        match self {
            NodeKind::Definition => "DEFINITION",
            NodeKind::Instance => "INSTANCE",
            NodeKind::Material => "MATERIAL",
            NodeKind::Color => "COLOR",
            NodeKind::Level => "LEVEL",
            NodeKind::Container => "CONTAINER",
        }
    }
}

impl TryFrom<i32> for NodeKind {
    type Error = UnknownId;

    /// Fails for a retired id and for one this version of the spec does not define.
    fn try_from(id: i32) -> Result<Self, UnknownId> {
        match id {
            1 => Ok(NodeKind::Definition),
            2 => Ok(NodeKind::Instance),
            3 => Ok(NodeKind::Material),
            4 => Ok(NodeKind::Color),
            5 => Ok(NodeKind::Level),
            7 => Ok(NodeKind::Container),
            other => Err(UnknownId(other)),
        }
    }
}

/// Values of `textures.wrap_u` / `wrap_v`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum WrapMode {
    Repeat = 0,
    Clamp = 1,
    MirroredRepeat = 2,
}

impl WrapMode {
    /// Every live id, in ascending order.
    pub const ALL: &'static [WrapMode] = &[
        WrapMode::Repeat,
        WrapMode::Clamp,
        WrapMode::MirroredRepeat,
    ];

    /// The id written to the bundle.
    pub const fn id(self) -> i32 {
        self as i32
    }

    /// The catalog name, as the spec spells it.
    pub const fn name(self) -> &'static str {
        match self {
            WrapMode::Repeat => "REPEAT",
            WrapMode::Clamp => "CLAMP",
            WrapMode::MirroredRepeat => "MIRRORED_REPEAT",
        }
    }
}

impl TryFrom<i32> for WrapMode {
    type Error = UnknownId;

    /// Fails for a retired id and for one this version of the spec does not define.
    fn try_from(id: i32) -> Result<Self, UnknownId> {
        match id {
            0 => Ok(WrapMode::Repeat),
            1 => Ok(WrapMode::Clamp),
            2 => Ok(WrapMode::MirroredRepeat),
            other => Err(UnknownId(other)),
        }
    }
}

/// One `rel_types` catalog row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelTypeRow {
    pub id: i32,
    pub name: &'static str,
    pub src_ns: Option<&'static str>,
    pub dst_ns: Option<&'static str>,
    pub status: &'static str,
    pub ord_semantics: Option<&'static str>,
}

/// One `node_kinds` catalog row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeKindRow {
    pub id: i32,
    pub name: &'static str,
    pub status: &'static str,
    pub subtype_values: Option<&'static str>,
}

/// The full `rel_types` catalog, retired rows included (ids are retired in place, never reused).
pub const REL_TYPES: &[RelTypeRow] = &[
    RelTypeRow { id: 1, name: "DISPLAY", src_ns: Some("object"), dst_ns: Some("geometry"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 2, name: "SOLID", src_ns: Some("object"), dst_ns: Some("geometry"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 3, name: "SUBELEMENT", src_ns: Some("object"), dst_ns: Some("object"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 4, name: "DEFINES", src_ns: Some("node"), dst_ns: Some("geometry"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 5, name: "HAS_MATERIAL", src_ns: Some("geometry"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 6, name: "HAS_COLOR", src_ns: Some("geometry"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 7, name: "ON_LEVEL", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 8, name: "DISPLAY_INSTANCE", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 9, name: "DEFINES_INSTANCE", src_ns: Some("node"), dst_ns: Some("node"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 10, name: "IN_COLLECTION", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 11, name: "IN_MODEL", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 12, name: "IN_ROOM", src_ns: Some("object"), dst_ns: Some("object"), status: "live", ord_semantics: None },
    RelTypeRow { id: 13, name: "IN_SPACE", src_ns: None, dst_ns: None, status: "retired", ord_semantics: None },
    RelTypeRow { id: 14, name: "IN_SYSTEM", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 15, name: "IN_NETWORK", src_ns: None, dst_ns: None, status: "retired", ord_semantics: None },
    RelTypeRow { id: 16, name: "IN_LINE", src_ns: None, dst_ns: None, status: "retired", ord_semantics: None },
    RelTypeRow { id: 17, name: "IN_GROUP", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 18, name: "IN_ASSEMBLY", src_ns: Some("object"), dst_ns: Some("object"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 19, name: "IN_SUBASSEMBLY", src_ns: None, dst_ns: None, status: "retired", ord_semantics: None },
    RelTypeRow { id: 20, name: "XREF", src_ns: None, dst_ns: None, status: "retired", ord_semantics: None },
    RelTypeRow { id: 21, name: "CONNECTS_TO", src_ns: Some("object"), dst_ns: Some("object"), status: "live", ord_semantics: Some("scope") },
    RelTypeRow { id: 22, name: "HOSTED_ON", src_ns: Some("object"), dst_ns: Some("object"), status: "live", ord_semantics: None },
    RelTypeRow { id: 23, name: "BOUNDS", src_ns: Some("object"), dst_ns: Some("object"), status: "live", ord_semantics: None },
    RelTypeRow { id: 24, name: "PLACES", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 25, name: "DEFINES_MEMBER", src_ns: Some("node"), dst_ns: Some("object"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 26, name: "OBJECT_HAS_MATERIAL", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 27, name: "OBJECT_HAS_COLOR", src_ns: Some("object"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 28, name: "NODE_HAS_MATERIAL", src_ns: Some("node"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 29, name: "NODE_HAS_COLOR", src_ns: Some("node"), dst_ns: Some("node"), status: "live", ord_semantics: None },
    RelTypeRow { id: 30, name: "CENTERLINE", src_ns: Some("object"), dst_ns: Some("geometry"), status: "live", ord_semantics: Some("ordinal") },
    RelTypeRow { id: 31, name: "HAS_TEXTURED_MATERIAL", src_ns: Some("geometry"), dst_ns: Some("textured_material"), status: "live", ord_semantics: None },
];

/// The full `node_kinds` catalog, retired rows included.
pub const NODE_KINDS: &[NodeKindRow] = &[
    NodeKindRow { id: 1, name: "DEFINITION", status: "live", subtype_values: None },
    NodeKindRow { id: 2, name: "INSTANCE", status: "live", subtype_values: None },
    NodeKindRow { id: 3, name: "MATERIAL", status: "live", subtype_values: None },
    NodeKindRow { id: 4, name: "COLOR", status: "live", subtype_values: None },
    NodeKindRow { id: 5, name: "LEVEL", status: "live", subtype_values: None },
    NodeKindRow { id: 6, name: "COLLECTION", status: "retired", subtype_values: None },
    NodeKindRow { id: 7, name: "CONTAINER", status: "live", subtype_values: Some("Collection,Layer,Folder,Model,MEP System,Network,Group") },
];
