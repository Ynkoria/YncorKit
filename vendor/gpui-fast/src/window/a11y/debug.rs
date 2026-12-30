// Modified by Longbridge for gpui-fast.
// Modified by YNCOR for YncorKit.
//! What the window keeps about its last accessibility tree.

use accesskit::TreeUpdate;

#[cfg(debug_assertions)]
#[allow(dead_code)]
#[derive(Clone, Default)]
pub(crate) struct NodeDebugInfo {
    /// Whether the node was synthesized via
    /// [`crate::Element::a11y_synthetic_children`] rather than created from a
    /// real element with a role and ID.
    pub(crate) synthetic: bool,
    /// The type name of the `Render` view that was rendering when the node was
    /// created.
    pub(crate) view: Option<&'static str>,
    /// The [`ElementId`](crate::ElementId) of the creating element (the leaf of
    /// its `GlobalElementId`, not the full path). For a synthetic node, this is
    /// the real element whose `a11y_synthetic_children` produced it.
    pub(crate) element_id: Option<String>,
    /// Source location where the creating element was constructed.
    pub(crate) source_location: Option<&'static core::panic::Location<'static>>,
}

#[cfg(debug_assertions)]
#[derive(Clone, Default)]
pub(crate) struct NodeCreator {
    pub(crate) view: Option<&'static str>,
    pub(crate) element_id: Option<String>,
    pub(crate) source_location: Option<&'static core::panic::Location<'static>>,
}

#[derive(Default)]
pub(crate) struct A11yDebug {
    pub(crate) last_tree_update: Option<TreeUpdate>,
}
