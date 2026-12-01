//! Conversion from extension UI operations to the host renderer tree.

use egui::emath::vec2;
use notwig_ext_api::{UiLayout, UiOp, UiPadding};
use notwig_renderer::{Axis, Padding, UiNode};

/// Errors produced while converting a host UI op log into a renderer tree.
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum UiTreeError {
    #[error("UI op closes a scope that was not opened")]
    UnexpectedEnd,
    #[error("UI op log has unclosed scopes")]
    UnclosedScope,
}

struct Frame {
    layout: UiLayout,
    children: Vec<UiNode>,
}

/// Converts a validated host UI op log into a renderer tree.
pub fn tree_from_ops(ops: &[UiOp]) -> Result<UiNode, UiTreeError> {
    let mut root = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();

    for op in ops {
        match op {
            UiOp::Begin { layout } => stack.push(Frame {
                layout: *layout,
                children: Vec::new(),
            }),
            UiOp::End => {
                let Some(frame) = stack.pop() else {
                    return Err(UiTreeError::UnexpectedEnd);
                };
                let node = finish_frame(frame);
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    root.push(node);
                }
            }
            UiOp::Label { text } => leaf(&mut stack, &mut root, UiNode::label(text)),
            UiOp::Separator => leaf(&mut stack, &mut root, UiNode::separator()),
            UiOp::Spacer { size } => leaf(
                &mut stack,
                &mut root,
                UiNode::spacer(vec2(size[0], size[1])),
            ),
            UiOp::Button { id, label, enabled } => {
                let mut node = UiNode::button_with_id(id, label);
                if !enabled {
                    node = set_button_enabled(node, false);
                }
                leaf(&mut stack, &mut root, node);
            }
            UiOp::GuestEgui { key, size } => leaf(
                &mut stack,
                &mut root,
                UiNode::guest_egui(key, vec2(size[0], size[1])),
            ),
        }
    }

    if !stack.is_empty() {
        return Err(UiTreeError::UnclosedScope);
    }
    Ok(root_node(root))
}

fn leaf(stack: &mut [Frame], root: &mut Vec<UiNode>, node: UiNode) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else {
        root.push(node);
    }
}

fn finish_frame(frame: Frame) -> UiNode {
    match frame.layout {
        UiLayout::Column { gap, padding } => UiNode::column(frame.children)
            .with_gap(gap)
            .with_padding(renderer_padding(padding)),
        UiLayout::Row { gap, padding } => UiNode::row(frame.children)
            .with_gap(gap)
            .with_padding(renderer_padding(padding)),
        UiLayout::Stack { padding } => {
            UiNode::stack(frame.children).with_padding(renderer_padding(padding))
        }
        UiLayout::ScrollVertical => UiNode::scroll(Axis::Vertical, scroll_child(frame.children)),
        UiLayout::ScrollHorizontal => {
            UiNode::scroll(Axis::Horizontal, scroll_child(frame.children))
        }
    }
}

fn renderer_padding(padding: UiPadding) -> Padding {
    Padding::new(padding.left, padding.right, padding.top, padding.bottom)
}

fn scroll_child(mut children: Vec<UiNode>) -> UiNode {
    match children.len() {
        0 => UiNode::spacer(egui::emath::Vec2::ZERO),
        1 => children.remove(0),
        _ => UiNode::column(children),
    }
}

fn root_node(mut nodes: Vec<UiNode>) -> UiNode {
    match nodes.len() {
        0 => UiNode::spacer(egui::emath::Vec2::ZERO),
        1 => nodes.remove(0),
        _ => UiNode::column(nodes),
    }
}

fn set_button_enabled(mut node: UiNode, enabled: bool) -> UiNode {
    if let notwig_renderer::UiKind::Button {
        enabled: current, ..
    } = &mut node.kind
    {
        *current = enabled;
    }
    node
}
