//! Tree model and queries. No OS calls live here.
mod category;
mod diff;
mod insights;
pub mod protect;
mod tree;

pub use category::{category_of, CATEGORIES};
pub use diff::{diff, Change, ChangeKind, Diff};
pub use insights::{insights, CategoryTotal, Insights, Item, Junk};
pub use tree::{NodeId, RawDir, RawFile, Segment, Tree, CLOUD, DENIED, DIR, REMOVED};
