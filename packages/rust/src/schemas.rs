// GENERATED FROM spec/bundle-spec.sql — DO NOT EDIT.
// Run `npm run generate` (or node codegen/generate-all.mjs) to refresh.
//! Per-table column descriptors: name, physical type and nullability, in parquet field order.

/// Physical type of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColumnType {
    Int32,
    Int64,
    Utf8,
    Float64,
    Boolean,
    Binary,
}

/// One column of a table. `nullable: false` is the spec's NOT NULL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColumnSpec {
    pub name: &'static str,
    pub ty: ColumnType,
    pub nullable: bool,
}

/// Columns of `camera_views`, in parquet field order.
pub const CAMERA_VIEWS: &[ColumnSpec] = &[
    ColumnSpec { name: "view", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "name", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "is_default", ty: ColumnType::Boolean, nullable: false },
    ColumnSpec { name: "ord", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "pos_x", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "pos_y", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "pos_z", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "forward_x", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "forward_y", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "forward_z", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "up_x", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "up_y", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "up_z", ty: ColumnType::Float64, nullable: false },
    ColumnSpec { name: "target_x", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "target_y", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "target_z", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "units", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "is_ortho", ty: ColumnType::Boolean, nullable: false },
    ColumnSpec { name: "fov", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "lens_mm", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "ortho_height", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "aspect", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "near", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "far", ty: ColumnType::Float64, nullable: true },
];

/// Columns of `eav`, in parquet field order.
pub const EAV: &[ColumnSpec] = &[
    ColumnSpec { name: "object_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "path_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "value_string", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "value_double", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "value_boolean", ty: ColumnType::Boolean, nullable: true },
    ColumnSpec { name: "unit", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "internal_definition_name", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `geometries`, in parquet field order.
pub const GEOMETRIES: &[ColumnSpec] = &[
    ColumnSpec { name: "geometryIndex", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "content", ty: ColumnType::Binary, nullable: false },
    ColumnSpec { name: "id", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "type", ty: ColumnType::Utf8, nullable: false },
];

/// Columns of `images`, in parquet field order.
pub const IMAGES: &[ColumnSpec] = &[
    ColumnSpec { name: "id", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "content", ty: ColumnType::Binary, nullable: false },
    ColumnSpec { name: "hash", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "mime_type", ty: ColumnType::Utf8, nullable: false },
];

/// Columns of `model`, in parquet field order.
pub const MODEL: &[ColumnSpec] = &[
    ColumnSpec { name: "path", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "value_string", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "value_double", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "value_boolean", ty: ColumnType::Boolean, nullable: true },
    ColumnSpec { name: "unit", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `nodes`, in parquet field order.
pub const NODES: &[ColumnSpec] = &[
    ColumnSpec { name: "id", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "kind", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "name", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "def_ref", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "transform", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "units", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "subtype", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "argb", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "opacity", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "metalness", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "roughness", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "emissive", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "ior", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "elevation", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "gh_topology", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `object_type`, in parquet field order.
pub const OBJECT_TYPE: &[ColumnSpec] = &[
    ColumnSpec { name: "object_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "type_index", ty: ColumnType::Int32, nullable: false },
];

/// Columns of `objects`, in parquet field order.
pub const OBJECTS: &[ColumnSpec] = &[
    ColumnSpec { name: "object_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "application_id", ty: ColumnType::Utf8, nullable: false },
];

/// Columns of `paths`, in parquet field order.
pub const PATHS: &[ColumnSpec] = &[
    ColumnSpec { name: "path_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "path", ty: ColumnType::Utf8, nullable: false },
];

/// Columns of `property_set_definitions`, in parquet field order.
pub const PROPERTY_SET_DEFINITIONS: &[ColumnSpec] = &[
    ColumnSpec { name: "set_name", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "set_key", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "set_description", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "field_name", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "field_bucket_id", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "data_type", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "default_string", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "default_double", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "default_boolean", ty: ColumnType::Boolean, nullable: true },
    ColumnSpec { name: "unit", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "description", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "applies_to", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `relations`, in parquet field order.
pub const RELATIONS: &[ColumnSpec] = &[
    ColumnSpec { name: "rel", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "src", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "dst", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "ord", ty: ColumnType::Int32, nullable: true },
];

/// Columns of `revit_external_links`, in parquet field order.
pub const REVIT_EXTERNAL_LINKS: &[ColumnSpec] = &[
    ColumnSpec { name: "kind", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "element_id", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "name", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "view_specific", ty: ColumnType::Boolean, nullable: false },
    ColumnSpec { name: "is_included", ty: ColumnType::Boolean, nullable: true },
    ColumnSpec { name: "workset", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "transform", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "source_path", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `revit_views`, in parquet field order.
pub const REVIT_VIEWS: &[ColumnSpec] = &[
    ColumnSpec { name: "element_id", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "name", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "view_type", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "is_template", ty: ColumnType::Boolean, nullable: false },
    ColumnSpec { name: "view_template_id", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "sheet_number", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "sheet_placements", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "orientation", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `revit_warnings`, in parquet field order.
pub const REVIT_WARNINGS: &[ColumnSpec] = &[
    ColumnSpec { name: "warning_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "warning_class", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "warning_type", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "warning_kind", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "failure_definition_id", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "description", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "element_id", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "element_application_id", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "element_category", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `scene_views`, in parquet field order.
pub const SCENE_VIEWS: &[ColumnSpec] = &[
    ColumnSpec { name: "view", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "name", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "is_default", ty: ColumnType::Boolean, nullable: false },
    ColumnSpec { name: "ord", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "source", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "ref", ty: ColumnType::Utf8, nullable: false },
];

/// Columns of `structural_results`, in parquet field order.
pub const STRUCTURAL_RESULTS: &[ColumnSpec] = &[
    ColumnSpec { name: "object_index", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "element_name", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "location", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "result_type", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "load_case", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "component", ty: ColumnType::Utf8, nullable: false },
    ColumnSpec { name: "position_label", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "station", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "step", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "value", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "value_text", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `textured_materials`, in parquet field order.
pub const TEXTURED_MATERIALS: &[ColumnSpec] = &[
    ColumnSpec { name: "id", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "name", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "diffuse_texture", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "roughness_texture", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "metalness_texture", ty: ColumnType::Int32, nullable: true },
];

/// Columns of `textures`, in parquet field order.
pub const TEXTURES: &[ColumnSpec] = &[
    ColumnSpec { name: "id", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "image", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "transform", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "wrap_u", ty: ColumnType::Int32, nullable: true },
    ColumnSpec { name: "wrap_v", ty: ColumnType::Int32, nullable: true },
];

/// Columns of `type_eav`, in parquet field order.
pub const TYPE_EAV: &[ColumnSpec] = &[
    ColumnSpec { name: "type_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "path_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "value_string", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "value_double", ty: ColumnType::Float64, nullable: true },
    ColumnSpec { name: "value_boolean", ty: ColumnType::Boolean, nullable: true },
    ColumnSpec { name: "unit", ty: ColumnType::Utf8, nullable: true },
    ColumnSpec { name: "internal_definition_name", ty: ColumnType::Utf8, nullable: true },
];

/// Columns of `types`, in parquet field order.
pub const TYPES: &[ColumnSpec] = &[
    ColumnSpec { name: "type_index", ty: ColumnType::Int32, nullable: false },
    ColumnSpec { name: "type_key", ty: ColumnType::Utf8, nullable: false },
];

/// Every table by its spec name.
pub const BY_TABLE: &[(&str, &[ColumnSpec])] = &[
    ("camera_views", CAMERA_VIEWS),
    ("eav", EAV),
    ("geometries", GEOMETRIES),
    ("images", IMAGES),
    ("model", MODEL),
    ("nodes", NODES),
    ("object_type", OBJECT_TYPE),
    ("objects", OBJECTS),
    ("paths", PATHS),
    ("property_set_definitions", PROPERTY_SET_DEFINITIONS),
    ("relations", RELATIONS),
    ("revit_external_links", REVIT_EXTERNAL_LINKS),
    ("revit_views", REVIT_VIEWS),
    ("revit_warnings", REVIT_WARNINGS),
    ("scene_views", SCENE_VIEWS),
    ("structural_results", STRUCTURAL_RESULTS),
    ("textured_materials", TEXTURED_MATERIALS),
    ("textures", TEXTURES),
    ("type_eav", TYPE_EAV),
    ("types", TYPES),
];

/// The columns of the table called `name`, or `None` when the spec has no such table.
pub fn table(name: &str) -> Option<&'static [ColumnSpec]> {
    BY_TABLE.iter().find(|(table, _)| *table == name).map(|(_, columns)| *columns)
}
