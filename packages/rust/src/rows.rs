// GENERATED FROM spec/bundle-spec.sql — DO NOT EDIT.
// Run `npm run generate` (or node codegen/generate-all.mjs) to refresh.
//! One struct per row-shaped table. `Option` marks a nullable column.

/// One `structural_results` row, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct StructuralResult {
    pub object_index: Option<i32>,
    pub element_name: Option<String>,
    pub location: Option<String>,
    pub result_type: String,
    pub load_case: String,
    pub component: String,
    pub position_label: Option<String>,
    pub station: Option<f64>,
    pub step: Option<i32>,
    pub value: Option<f64>,
    pub value_text: Option<String>,
}

/// One `property_set_definitions` row, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct PropertySetField {
    pub set_name: String,
    pub set_key: String,
    pub set_description: Option<String>,
    pub field_name: String,
    pub field_bucket_id: Option<String>,
    pub data_type: Option<String>,
    pub default_string: Option<String>,
    pub default_double: Option<f64>,
    pub default_boolean: Option<bool>,
    pub unit: Option<String>,
    pub description: Option<String>,
    pub applies_to: Option<String>,
}

/// One `camera_views` row, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraView {
    pub view: i32,
    pub name: Option<String>,
    pub is_default: bool,
    pub ord: Option<i32>,
    pub pos_x: f64,
    pub pos_y: f64,
    pub pos_z: f64,
    pub forward_x: f64,
    pub forward_y: f64,
    pub forward_z: f64,
    pub up_x: f64,
    pub up_y: f64,
    pub up_z: f64,
    pub target_x: Option<f64>,
    pub target_y: Option<f64>,
    pub target_z: Option<f64>,
    pub units: Option<String>,
    pub is_ortho: bool,
    pub fov: Option<f64>,
    pub lens_mm: Option<f64>,
    pub ortho_height: Option<f64>,
    pub aspect: Option<f64>,
    pub near: Option<f64>,
    pub far: Option<f64>,
}

/// One `revit_warnings` row, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct RevitWarning {
    pub warning_index: i32,
    pub warning_class: String,
    pub warning_type: Option<i32>,
    pub warning_kind: String,
    pub failure_definition_id: Option<String>,
    pub description: String,
    pub element_id: Option<String>,
    pub element_application_id: Option<String>,
    pub element_category: Option<String>,
}

/// One `revit_external_links` row, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct RevitExternalLink {
    pub kind: String,
    pub element_id: String,
    pub name: Option<String>,
    pub view_specific: bool,
    pub is_included: Option<bool>,
    pub workset: Option<String>,
    pub transform: Option<String>,
    pub source_path: Option<String>,
}

/// One `revit_views` row, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct RevitView {
    pub element_id: String,
    pub name: Option<String>,
    pub view_type: String,
    pub is_template: bool,
    pub view_template_id: Option<String>,
    pub sheet_number: Option<String>,
    pub sheet_placements: Option<i32>,
    pub orientation: Option<String>,
    pub on_sheet: Option<bool>,
    pub has_title_block: Option<bool>,
    pub has_content: Option<bool>,
}

/// One `revit_families` row, in column order.
#[derive(Debug, Clone, PartialEq)]
pub struct RevitFamily {
    pub element_id: String,
    pub name: Option<String>,
    pub category: Option<String>,
    pub is_in_place: bool,
    pub is_built_in: Option<bool>,
    pub type_count: Option<i32>,
    pub has_instances: Option<bool>,
    pub estimated_bytes: Option<i64>,
}
