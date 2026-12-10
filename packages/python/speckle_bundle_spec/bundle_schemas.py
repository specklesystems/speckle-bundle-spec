# GENERATED FROM spec/bundle-spec.sql — DO NOT EDIT.
# Run `npm run generate` (or node codegen/generate-all.mjs) to refresh.
"""Per-table parquet column descriptors (names, arrow type tokens, nullability).

ArrowType is a string token ("int32" | "int64" | "string" | "float64" | "bool" |
"binary"); the producer maps it to a pyarrow type once. Keeps this generated module
dependency-free. Single source of truth: speckle-bundle-spec/spec/bundle-spec.sql.
"""

from typing import NamedTuple


class ColumnSpec(NamedTuple):
    name: str
    type: str  # arrow type token; see module docstring
    nullable: bool


# table name -> ordered column descriptors (matches the parquet field order producers write).
BY_TABLE: dict[str, list[ColumnSpec]] = {
    "camera_views": [
        ColumnSpec("view", "int32", False),
        ColumnSpec("name", "string", True),
        ColumnSpec("is_default", "bool", False),
        ColumnSpec("ord", "int32", True),
        ColumnSpec("pos_x", "float64", False),
        ColumnSpec("pos_y", "float64", False),
        ColumnSpec("pos_z", "float64", False),
        ColumnSpec("forward_x", "float64", False),
        ColumnSpec("forward_y", "float64", False),
        ColumnSpec("forward_z", "float64", False),
        ColumnSpec("up_x", "float64", False),
        ColumnSpec("up_y", "float64", False),
        ColumnSpec("up_z", "float64", False),
        ColumnSpec("target_x", "float64", True),
        ColumnSpec("target_y", "float64", True),
        ColumnSpec("target_z", "float64", True),
        ColumnSpec("units", "string", True),
        ColumnSpec("is_ortho", "bool", False),
        ColumnSpec("fov", "float64", True),
        ColumnSpec("lens_mm", "float64", True),
        ColumnSpec("ortho_height", "float64", True),
        ColumnSpec("aspect", "float64", True),
        ColumnSpec("near", "float64", True),
        ColumnSpec("far", "float64", True),
    ],
    "eav": [
        ColumnSpec("object_index", "int32", False),
        ColumnSpec("path_index", "int32", False),
        ColumnSpec("value_string", "string", True),
        ColumnSpec("value_double", "float64", True),
        ColumnSpec("value_boolean", "bool", True),
        ColumnSpec("unit", "string", True),
        ColumnSpec("internal_definition_name", "string", True),
    ],
    "geometries": [
        ColumnSpec("geometryIndex", "int32", False),
        ColumnSpec("content", "binary", False),
        ColumnSpec("id", "string", False),
        ColumnSpec("type", "string", False),
    ],
    "images": [
        ColumnSpec("id", "int32", False),
        ColumnSpec("content", "binary", False),
        ColumnSpec("hash", "string", False),
        ColumnSpec("mime_type", "string", False),
    ],
    "model": [
        ColumnSpec("path", "string", False),
        ColumnSpec("value_string", "string", True),
        ColumnSpec("value_double", "float64", True),
        ColumnSpec("value_boolean", "bool", True),
        ColumnSpec("unit", "string", True),
    ],
    "nodes": [
        ColumnSpec("id", "int32", False),
        ColumnSpec("kind", "int32", False),
        ColumnSpec("name", "string", True),
        ColumnSpec("def_ref", "int32", True),
        ColumnSpec("transform", "string", True),
        ColumnSpec("units", "string", True),
        ColumnSpec("subtype", "string", True),
        ColumnSpec("argb", "int32", True),
        ColumnSpec("opacity", "float64", True),
        ColumnSpec("metalness", "float64", True),
        ColumnSpec("roughness", "float64", True),
        ColumnSpec("emissive", "int32", True),
        ColumnSpec("ior", "float64", True),
        ColumnSpec("elevation", "float64", True),
        ColumnSpec("gh_topology", "string", True),
    ],
    "object_type": [
        ColumnSpec("object_index", "int32", False),
        ColumnSpec("type_index", "int32", False),
    ],
    "objects": [
        ColumnSpec("object_index", "int32", False),
        ColumnSpec("application_id", "string", False),
    ],
    "paths": [
        ColumnSpec("path_index", "int32", False),
        ColumnSpec("path", "string", False),
    ],
    "property_set_definitions": [
        ColumnSpec("set_name", "string", False),
        ColumnSpec("set_key", "string", False),
        ColumnSpec("set_description", "string", True),
        ColumnSpec("field_name", "string", False),
        ColumnSpec("field_bucket_id", "string", True),
        ColumnSpec("data_type", "string", True),
        ColumnSpec("default_string", "string", True),
        ColumnSpec("default_double", "float64", True),
        ColumnSpec("default_boolean", "bool", True),
        ColumnSpec("unit", "string", True),
        ColumnSpec("description", "string", True),
        ColumnSpec("applies_to", "string", True),
    ],
    "relations": [
        ColumnSpec("rel", "int32", False),
        ColumnSpec("src", "int32", False),
        ColumnSpec("dst", "int32", False),
        ColumnSpec("ord", "int32", True),
    ],
    "revit_external_links": [
        ColumnSpec("kind", "string", False),
        ColumnSpec("element_id", "string", False),
        ColumnSpec("name", "string", True),
        ColumnSpec("view_specific", "bool", False),
        ColumnSpec("is_included", "bool", True),
        ColumnSpec("workset", "string", True),
        ColumnSpec("transform", "string", True),
        ColumnSpec("source_path", "string", True),
    ],
    "revit_views": [
        ColumnSpec("element_id", "string", False),
        ColumnSpec("name", "string", True),
        ColumnSpec("view_type", "string", False),
        ColumnSpec("is_template", "bool", False),
        ColumnSpec("view_template_id", "string", True),
        ColumnSpec("sheet_number", "string", True),
        ColumnSpec("sheet_placements", "int32", True),
        ColumnSpec("orientation", "string", True),
    ],
    "revit_warnings": [
        ColumnSpec("warning_index", "int32", False),
        ColumnSpec("warning_class", "string", False),
        ColumnSpec("warning_type", "int32", True),
        ColumnSpec("warning_kind", "string", False),
        ColumnSpec("failure_definition_id", "string", True),
        ColumnSpec("description", "string", False),
        ColumnSpec("element_id", "string", True),
        ColumnSpec("element_application_id", "string", True),
        ColumnSpec("element_category", "string", True),
    ],
    "scene_views": [
        ColumnSpec("view", "int32", False),
        ColumnSpec("name", "string", False),
        ColumnSpec("is_default", "bool", False),
        ColumnSpec("ord", "int32", False),
        ColumnSpec("source", "string", False),
        ColumnSpec("ref", "string", False),
    ],
    "structural_results": [
        ColumnSpec("object_index", "int32", True),
        ColumnSpec("element_name", "string", True),
        ColumnSpec("location", "string", True),
        ColumnSpec("result_type", "string", False),
        ColumnSpec("load_case", "string", False),
        ColumnSpec("component", "string", False),
        ColumnSpec("position_label", "string", True),
        ColumnSpec("station", "float64", True),
        ColumnSpec("step", "int32", True),
        ColumnSpec("value", "float64", True),
        ColumnSpec("value_text", "string", True),
    ],
    "textured_materials": [
        ColumnSpec("id", "int32", False),
        ColumnSpec("name", "string", True),
        ColumnSpec("diffuse_texture", "int32", False),
        ColumnSpec("roughness_texture", "int32", True),
        ColumnSpec("metalness_texture", "int32", True),
    ],
    "textures": [
        ColumnSpec("id", "int32", False),
        ColumnSpec("image", "int32", False),
        ColumnSpec("transform", "string", True),
        ColumnSpec("wrap_u", "int32", True),
        ColumnSpec("wrap_v", "int32", True),
    ],
    "type_eav": [
        ColumnSpec("type_index", "int32", False),
        ColumnSpec("path_index", "int32", False),
        ColumnSpec("value_string", "string", True),
        ColumnSpec("value_double", "float64", True),
        ColumnSpec("value_boolean", "bool", True),
        ColumnSpec("unit", "string", True),
        ColumnSpec("internal_definition_name", "string", True),
    ],
    "types": [
        ColumnSpec("type_index", "int32", False),
        ColumnSpec("type_key", "string", False),
    ],
}
