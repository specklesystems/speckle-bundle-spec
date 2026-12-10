// GENERATED FROM spec/bundle-spec.sql — DO NOT EDIT.
// Run `npm run generate` (or node codegen/generate-all.mjs) to refresh.
//! Column index of every produced table's parquet field, in spec order (matches the
//! `schemas` descriptor order 1:1).

pub mod camera_views {
    pub const VIEW: usize = 0;
    pub const NAME: usize = 1;
    pub const IS_DEFAULT: usize = 2;
    pub const ORD: usize = 3;
    pub const POS_X: usize = 4;
    pub const POS_Y: usize = 5;
    pub const POS_Z: usize = 6;
    pub const FORWARD_X: usize = 7;
    pub const FORWARD_Y: usize = 8;
    pub const FORWARD_Z: usize = 9;
    pub const UP_X: usize = 10;
    pub const UP_Y: usize = 11;
    pub const UP_Z: usize = 12;
    pub const TARGET_X: usize = 13;
    pub const TARGET_Y: usize = 14;
    pub const TARGET_Z: usize = 15;
    pub const UNITS: usize = 16;
    pub const IS_ORTHO: usize = 17;
    pub const FOV: usize = 18;
    pub const LENS_MM: usize = 19;
    pub const ORTHO_HEIGHT: usize = 20;
    pub const ASPECT: usize = 21;
    pub const NEAR: usize = 22;
    pub const FAR: usize = 23;
    pub const COLUMN_COUNT: usize = 24;
}

pub mod eav {
    pub const OBJECT_INDEX: usize = 0;
    pub const PATH_INDEX: usize = 1;
    pub const VALUE_STRING: usize = 2;
    pub const VALUE_DOUBLE: usize = 3;
    pub const VALUE_BOOLEAN: usize = 4;
    pub const UNIT: usize = 5;
    pub const INTERNAL_DEFINITION_NAME: usize = 6;
    pub const COLUMN_COUNT: usize = 7;
}

pub mod geometries {
    pub const GEOMETRY_INDEX: usize = 0;
    pub const CONTENT: usize = 1;
    pub const ID: usize = 2;
    pub const TYPE: usize = 3;
    pub const COLUMN_COUNT: usize = 4;
}

pub mod images {
    pub const ID: usize = 0;
    pub const CONTENT: usize = 1;
    pub const HASH: usize = 2;
    pub const MIME_TYPE: usize = 3;
    pub const COLUMN_COUNT: usize = 4;
}

pub mod model {
    pub const PATH: usize = 0;
    pub const VALUE_STRING: usize = 1;
    pub const VALUE_DOUBLE: usize = 2;
    pub const VALUE_BOOLEAN: usize = 3;
    pub const UNIT: usize = 4;
    pub const COLUMN_COUNT: usize = 5;
}

pub mod nodes {
    pub const ID: usize = 0;
    pub const KIND: usize = 1;
    pub const NAME: usize = 2;
    pub const DEF_REF: usize = 3;
    pub const TRANSFORM: usize = 4;
    pub const UNITS: usize = 5;
    pub const SUBTYPE: usize = 6;
    pub const ARGB: usize = 7;
    pub const OPACITY: usize = 8;
    pub const METALNESS: usize = 9;
    pub const ROUGHNESS: usize = 10;
    pub const EMISSIVE: usize = 11;
    pub const IOR: usize = 12;
    pub const ELEVATION: usize = 13;
    pub const GH_TOPOLOGY: usize = 14;
    pub const COLUMN_COUNT: usize = 15;
}

pub mod object_type {
    pub const OBJECT_INDEX: usize = 0;
    pub const TYPE_INDEX: usize = 1;
    pub const COLUMN_COUNT: usize = 2;
}

pub mod objects {
    pub const OBJECT_INDEX: usize = 0;
    pub const APPLICATION_ID: usize = 1;
    pub const COLUMN_COUNT: usize = 2;
}

pub mod paths {
    pub const PATH_INDEX: usize = 0;
    pub const PATH: usize = 1;
    pub const COLUMN_COUNT: usize = 2;
}

pub mod property_set_definitions {
    pub const SET_NAME: usize = 0;
    pub const SET_KEY: usize = 1;
    pub const SET_DESCRIPTION: usize = 2;
    pub const FIELD_NAME: usize = 3;
    pub const FIELD_BUCKET_ID: usize = 4;
    pub const DATA_TYPE: usize = 5;
    pub const DEFAULT_STRING: usize = 6;
    pub const DEFAULT_DOUBLE: usize = 7;
    pub const DEFAULT_BOOLEAN: usize = 8;
    pub const UNIT: usize = 9;
    pub const DESCRIPTION: usize = 10;
    pub const APPLIES_TO: usize = 11;
    pub const COLUMN_COUNT: usize = 12;
}

pub mod relations {
    pub const REL: usize = 0;
    pub const SRC: usize = 1;
    pub const DST: usize = 2;
    pub const ORD: usize = 3;
    pub const COLUMN_COUNT: usize = 4;
}

pub mod revit_external_links {
    pub const KIND: usize = 0;
    pub const ELEMENT_ID: usize = 1;
    pub const NAME: usize = 2;
    pub const VIEW_SPECIFIC: usize = 3;
    pub const IS_INCLUDED: usize = 4;
    pub const WORKSET: usize = 5;
    pub const TRANSFORM: usize = 6;
    pub const SOURCE_PATH: usize = 7;
    pub const COLUMN_COUNT: usize = 8;
}

pub mod revit_views {
    pub const ELEMENT_ID: usize = 0;
    pub const NAME: usize = 1;
    pub const VIEW_TYPE: usize = 2;
    pub const IS_TEMPLATE: usize = 3;
    pub const VIEW_TEMPLATE_ID: usize = 4;
    pub const SHEET_NUMBER: usize = 5;
    pub const SHEET_PLACEMENTS: usize = 6;
    pub const ORIENTATION: usize = 7;
    pub const COLUMN_COUNT: usize = 8;
}

pub mod revit_warnings {
    pub const WARNING_INDEX: usize = 0;
    pub const WARNING_CLASS: usize = 1;
    pub const WARNING_TYPE: usize = 2;
    pub const WARNING_KIND: usize = 3;
    pub const FAILURE_DEFINITION_ID: usize = 4;
    pub const DESCRIPTION: usize = 5;
    pub const ELEMENT_ID: usize = 6;
    pub const ELEMENT_APPLICATION_ID: usize = 7;
    pub const ELEMENT_CATEGORY: usize = 8;
    pub const COLUMN_COUNT: usize = 9;
}

pub mod scene_views {
    pub const VIEW: usize = 0;
    pub const NAME: usize = 1;
    pub const IS_DEFAULT: usize = 2;
    pub const ORD: usize = 3;
    pub const SOURCE: usize = 4;
    pub const REF: usize = 5;
    pub const COLUMN_COUNT: usize = 6;
}

pub mod structural_results {
    pub const OBJECT_INDEX: usize = 0;
    pub const ELEMENT_NAME: usize = 1;
    pub const LOCATION: usize = 2;
    pub const RESULT_TYPE: usize = 3;
    pub const LOAD_CASE: usize = 4;
    pub const COMPONENT: usize = 5;
    pub const POSITION_LABEL: usize = 6;
    pub const STATION: usize = 7;
    pub const STEP: usize = 8;
    pub const VALUE: usize = 9;
    pub const VALUE_TEXT: usize = 10;
    pub const COLUMN_COUNT: usize = 11;
}

pub mod textured_materials {
    pub const ID: usize = 0;
    pub const NAME: usize = 1;
    pub const DIFFUSE_TEXTURE: usize = 2;
    pub const ROUGHNESS_TEXTURE: usize = 3;
    pub const METALNESS_TEXTURE: usize = 4;
    pub const COLUMN_COUNT: usize = 5;
}

pub mod textures {
    pub const ID: usize = 0;
    pub const IMAGE: usize = 1;
    pub const TRANSFORM: usize = 2;
    pub const WRAP_U: usize = 3;
    pub const WRAP_V: usize = 4;
    pub const COLUMN_COUNT: usize = 5;
}

pub mod type_eav {
    pub const TYPE_INDEX: usize = 0;
    pub const PATH_INDEX: usize = 1;
    pub const VALUE_STRING: usize = 2;
    pub const VALUE_DOUBLE: usize = 3;
    pub const VALUE_BOOLEAN: usize = 4;
    pub const UNIT: usize = 5;
    pub const INTERNAL_DEFINITION_NAME: usize = 6;
    pub const COLUMN_COUNT: usize = 7;
}

pub mod types {
    pub const TYPE_INDEX: usize = 0;
    pub const TYPE_KEY: usize = 1;
    pub const COLUMN_COUNT: usize = 2;
}
