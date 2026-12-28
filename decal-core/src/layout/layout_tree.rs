use crate::layout::{
    FontRegistry,
    LaidOutNode,
    Node,
    NodeKind,
    TextLayout,
};
use taffy::{
    AvailableSpace,
    CacheTree,
    LayoutContainingBlock,
    LayoutInput,
    LayoutOutput,
    LayoutPartialTree,
    NodeId,
    RoundTree,
    RunMode,
    Size,
    TraversePartialTree,
    TraverseTree,
    compute_block_layout,
    compute_cached_layout,
    compute_flexbox_layout,
    compute_leaf_layout,
    compute_oof_layout,
};
#[cfg(feature = "grid")]
use taffy::{
    DetailedLayoutInfo,
    compute_grid_layout,
    detailed_info::DetailedGridInfo,
};

/// The layout state of a node.
#[derive(Debug)]
struct LayoutState {
    style: taffy::Style,
    cache: taffy::Cache,
    unrounded: taffy::Layout,
    rounded: taffy::Layout,
    /// The absolute nodes that are positioned by this node.
    absolute: Vec<NodeId>,
    /// The tracks of a grid that absolute nodes can be placed in.
    #[cfg(feature = "grid")]
    tracks: DetailedLayoutInfo<String>,
    text: Option<TextLayout>,
}

/// The nodes of a scene as a tree that taffy can lay out.
#[derive(Debug)]
pub(crate) struct LayoutTree<'a, 'f> {
    nodes: &'a [Node],
    states: Vec<LayoutState>,
    fonts: &'f mut FontRegistry,
}

impl<'a, 'f> LayoutTree<'a, 'f> {
    pub(crate) fn new(nodes: &'a [Node], fonts: &'f mut FontRegistry) -> Self {
        let states = nodes
            .iter()
            .map(|node| LayoutState {
                style: node.style.to_taffy(),
                cache: taffy::Cache::new(),
                unrounded: taffy::Layout::with_order(0),
                rounded: taffy::Layout::with_order(0),
                absolute: Vec::new(),
                #[cfg(feature = "grid")]
                tracks: DetailedLayoutInfo::None,
                text: None,
            })
            .collect();

        Self {
            nodes,
            states,
            fonts,
        }
    }

    /// Returns the laid out nodes with their text wrapped at their final width.
    pub(crate) fn into_nodes(self) -> Vec<LaidOutNode<'a>> {
        let mut nodes = Vec::with_capacity(self.nodes.len());

        for (node, mut state) in self.nodes.iter().zip(self.states) {
            if let Some(text) = &mut state.text {
                text.fit(state.unrounded.content_box_width(), self.fonts);
            }

            nodes.push(LaidOutNode::new(node, state.rounded, state.text));
        }

        nodes
    }

    fn node(&self, node_id: NodeId) -> &'a Node {
        &self.nodes[usize::from(node_id)]
    }

    fn state(&self, node_id: NodeId) -> &LayoutState {
        &self.states[usize::from(node_id)]
    }

    fn state_mut(&mut self, node_id: NodeId) -> &mut LayoutState {
        &mut self.states[usize::from(node_id)]
    }

    fn style(&self, node_id: NodeId) -> &taffy::Style {
        &self.state(node_id).style
    }

    /// Lays out a node and its children except for the absolute ones.
    fn compute_node(&mut self, node_id: NodeId, inputs: LayoutInput) -> LayoutOutput {
        let node = self.node(node_id);
        let state = &mut self.states[usize::from(node_id)];

        match &node.kind {
            NodeKind::Block => compute_block_layout(self, node_id, inputs, None),

            NodeKind::Flex | NodeKind::Column | NodeKind::Row => {
                compute_flexbox_layout(self, node_id, inputs)
            }

            #[cfg(feature = "grid")]
            NodeKind::Grid => compute_grid_layout(self, node_id, inputs),

            NodeKind::Text(meta) => {
                let fonts = &mut *self.fonts;
                let text = &mut state.text;

                compute_leaf(inputs, &state.style, |known_dimensions, available_space| {
                    // shaping requires a font
                    if text.is_none() && fonts.check_fonts_loaded() {
                        *text = Some(TextLayout::new(meta, &node.typography, fonts));
                    }

                    match text {
                        Some(text) => text.measure(known_dimensions, available_space, fonts),
                        None => Size::ZERO,
                    }
                })
            }

            NodeKind::Image(meta) => {
                compute_leaf(inputs, &state.style, |known, _| meta.measure(known))
            }

            NodeKind::Path(meta) => {
                compute_leaf(inputs, &state.style, |known, _| meta.measure(known))
            }
        }
    }
}

/// Lays out a node without children.
///
/// `measure` returns the size of its content.
fn compute_leaf<M>(inputs: LayoutInput, style: &taffy::Style, measure: M) -> LayoutOutput
where
    M: FnOnce(Size<Option<f32>>, Size<AvailableSpace>) -> Size<f32>,
{
    compute_leaf_layout(inputs, style, |_val, _basis| 0.0, measure)
}

/// Iterates over the children of a node.
#[derive(Debug)]
pub(crate) struct ChildIter<'a>(std::slice::Iter<'a, usize>);

impl Iterator for ChildIter<'_> {
    type Item = NodeId;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().copied().map(NodeId::from)
    }
}

impl TraversePartialTree for LayoutTree<'_, '_> {
    type ChildIter<'b>
        = ChildIter<'b>
    where
        Self: 'b;

    fn child_ids(&self, node_id: NodeId) -> Self::ChildIter<'_> {
        ChildIter(self.node(node_id).children.iter())
    }

    fn child_count(&self, node_id: NodeId) -> usize {
        self.node(node_id).children.len()
    }

    fn get_child_id(&self, node_id: NodeId, idx: usize) -> NodeId {
        NodeId::from(self.node(node_id).children[idx])
    }
}

impl TraverseTree for LayoutTree<'_, '_> {}

impl LayoutPartialTree for LayoutTree<'_, '_> {
    type CoreContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type CustomIdent = String;

    fn get_core_container_style(&self, node_id: NodeId) -> Self::CoreContainerStyle<'_> {
        self.style(node_id)
    }

    fn set_unrounded_layout(&mut self, node_id: NodeId, layout: &taffy::Layout) {
        self.state_mut(node_id).unrounded = *layout;
    }

    fn compute_child_layout(&mut self, node_id: NodeId, inputs: LayoutInput) -> LayoutOutput {
        compute_cached_layout(self, node_id, inputs, |tree, node_id, inputs| {
            let mut output = tree.compute_node(node_id, inputs);

            if inputs.run_mode == RunMode::PerformLayout {
                compute_oof_layout(tree, node_id, &mut output);
            }

            output
        })
    }
}

impl LayoutContainingBlock for LayoutTree<'_, '_> {
    type OofItemStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    fn get_oof_item_style(&self, node_id: NodeId) -> Self::OofItemStyle<'_> {
        self.style(node_id)
    }

    fn clear_hoisted_children(&mut self, node_id: NodeId) {
        self.state_mut(node_id).absolute.clear();
    }

    fn add_hoisted_children(&mut self, node_id: NodeId, hoisted: &[NodeId]) {
        self.state_mut(node_id).absolute.extend_from_slice(hoisted);
    }

    #[cfg(feature = "grid")]
    fn get_detailed_layout_info(&self, node_id: NodeId) -> &DetailedLayoutInfo<String> {
        &self.state(node_id).tracks
    }
}

impl CacheTree for LayoutTree<'_, '_> {
    fn cache_get(&self, node_id: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        self.state(node_id).cache.get(input)
    }

    fn cache_store(&mut self, node_id: NodeId, input: &LayoutInput, output: LayoutOutput) {
        self.state_mut(node_id).cache.store(input, output);
    }

    fn cache_clear(&mut self, node_id: NodeId) {
        self.state_mut(node_id).cache.clear();
    }
}

impl taffy::LayoutBlockContainer for LayoutTree<'_, '_> {
    type BlockContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type BlockItemStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    fn get_block_container_style(&self, node_id: NodeId) -> Self::BlockContainerStyle<'_> {
        self.style(node_id)
    }

    fn get_block_child_style(&self, child_node_id: NodeId) -> Self::BlockItemStyle<'_> {
        self.style(child_node_id)
    }
}

impl taffy::LayoutFlexboxContainer for LayoutTree<'_, '_> {
    type FlexboxContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type FlexboxItemStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    fn get_flexbox_container_style(&self, node_id: NodeId) -> Self::FlexboxContainerStyle<'_> {
        self.style(node_id)
    }

    fn get_flexbox_child_style(&self, child_node_id: NodeId) -> Self::FlexboxItemStyle<'_> {
        self.style(child_node_id)
    }
}

#[cfg(feature = "grid")]
impl taffy::LayoutGridContainer for LayoutTree<'_, '_> {
    type GridContainerStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    type GridItemStyle<'b>
        = &'b taffy::Style
    where
        Self: 'b;

    fn get_grid_container_style(&self, node_id: NodeId) -> Self::GridContainerStyle<'_> {
        self.style(node_id)
    }

    fn get_grid_child_style(&self, child_node_id: NodeId) -> Self::GridItemStyle<'_> {
        self.style(child_node_id)
    }

    fn set_detailed_grid_info(&mut self, node_id: NodeId, info: DetailedGridInfo<String>) {
        self.state_mut(node_id).tracks = DetailedLayoutInfo::Grid(Box::new(info));
    }
}

impl RoundTree for LayoutTree<'_, '_> {
    fn get_unrounded_layout(&self, node_id: NodeId) -> taffy::Layout {
        self.state(node_id).unrounded
    }

    fn set_final_layout(&mut self, node_id: NodeId, layout: &taffy::Layout) {
        self.state_mut(node_id).rounded = *layout;
    }

    fn is_out_of_flow(&self, node_id: NodeId) -> bool {
        let style = self.style(node_id);
        style.position.is_out_of_flow() && style.display != taffy::Display::None
    }

    fn hoisted_child_count(&self, node_id: NodeId) -> usize {
        self.state(node_id).absolute.len()
    }

    fn get_hoisted_child_id(&self, node_id: NodeId, idx: usize) -> NodeId {
        self.state(node_id).absolute[idx]
    }
}
