//! Conversion from extension UI operations to the host renderer tree.

use egui::emath::vec2;
use notwig_ext_api::{UiLayout, UiOp};
use notwig_renderer::{Axis, Padding, Renderer, Scene, UiNode};

/// Errors produced while converting a host UI op log into a renderer tree.
#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum UiTreeError {
    #[error("UI op closes a scope that was not opened")]
    UnexpectedEnd,
    #[error("UI op log has unclosed scopes")]
    UnclosedScope,
    #[error("scroll scope contains no child")]
    EmptyScroll,
}

struct Frame {
    layout: UiLayout,
    gap: f32,
    padding: Padding,
    children: Vec<UiNode>,
}

/// Converts a validated host UI op log into a renderer tree.
pub fn tree_from_ops(ops: &[UiOp]) -> Result<UiNode, UiTreeError> {
    let mut root = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();

    for op in ops {
        match op {
            UiOp::Begin {
                layout,
                gap,
                padding,
            } => stack.push(Frame {
                layout: *layout,
                gap: *gap,
                padding: Padding::new(padding[0], padding[1], padding[2], padding[3]),
                children: Vec::new(),
            }),
            UiOp::End => {
                let Some(frame) = stack.pop() else {
                    return Err(UiTreeError::UnexpectedEnd);
                };
                let node = finish_frame(frame)?;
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

/// Builds a renderer scene directly from a host op log.
pub fn scene_from_ops(
    renderer: &Renderer,
    ops: &[UiOp],
    available: egui::emath::Vec2,
) -> Result<Scene, UiTreeError> {
    Ok(renderer.layout(&tree_from_ops(ops)?, available))
}

fn leaf(stack: &mut [Frame], root: &mut Vec<UiNode>, node: UiNode) {
    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else {
        root.push(node);
    }
}

fn finish_frame(frame: Frame) -> Result<UiNode, UiTreeError> {
    match frame.layout {
        UiLayout::Column => Ok(UiNode::column(frame.children)
            .with_gap(frame.gap)
            .with_padding(frame.padding)),
        UiLayout::Row => Ok(UiNode::row(frame.children)
            .with_gap(frame.gap)
            .with_padding(frame.padding)),
        UiLayout::Stack => Ok(UiNode::stack(frame.children).with_padding(frame.padding)),
        UiLayout::ScrollVertical => {
            let child = scroll_child(frame.children)?;
            Ok(UiNode::scroll(Axis::Vertical, child))
        }
        UiLayout::ScrollHorizontal => {
            let child = scroll_child(frame.children)?;
            Ok(UiNode::scroll(Axis::Horizontal, child))
        }
    }
}

fn scroll_child(mut children: Vec<UiNode>) -> Result<UiNode, UiTreeError> {
    match children.len() {
        0 => Err(UiTreeError::EmptyScroll),
        1 => Ok(children.remove(0)),
        _ => Ok(UiNode::column(children)),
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
