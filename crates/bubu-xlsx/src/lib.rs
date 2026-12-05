//! bubu-xlsx: xlsx package helpers. Reading and writing cell data goes through
//! bubu-engine (IronCalc); this crate saves the package safely, puts back the
//! worksheet settings IronCalc drops, and inspects packages to check what a
//! save kept (see docs/decisions/0008).
use bubu_model as _;

mod autofilter;
mod border_styles;
mod defaults;
mod defined_names;
mod doc_props;
mod features;
mod page_setup;
mod restore;
mod save;
mod sheet_plan;
mod validations;
mod xls;

pub use autofilter::{auto_filters, load_auto_filters, open_workbook, FilterPlan};
pub use defaults::{sheet_defaults, SheetDefaults};
pub use features::{package_features, unsupported_parts, FeatureCounts};
pub use page_setup::load_print_settings;
pub use restore::restore_dropped;
pub use save::{save_workbook, SaveReport};
pub use sheet_plan::SheetPlan;
pub use validations::{load_validations, read_package_validations};
pub use xls::open_xls;
