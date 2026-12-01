//! Host-owned UI builder sessions.
//!
//! The session validates builder tokens, scope nesting, operation budgets, and
//! child-call boundaries. It stores a flat operation log; rendering and layout
//! are owned by the host renderer.

use notwig_ext_api::{UiHandle, UiOp};

const MAX_UI_OPS: usize = 16 * 1024;
const MAX_UI_DEPTH: usize = 64;

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum UiHostError {
    #[error("UI builder token is stale")]
    Stale,
    #[error("UI operation limit exceeded")]
    Budget,
    #[error("UI layout depth limit exceeded")]
    Depth,
    #[error("UI scope underflow")]
    Scope,
    #[error("UI scopes are unbalanced")]
    Unbalanced,
    #[error("invalid UI operation: {0}")]
    Invalid(String),
}

/// One host-owned UI builder session for a root surface.
#[derive(Debug)]
pub struct UiSession {
    builder: u64,
    generation: u32,
    ops: Vec<UiOp>,
    stack: Vec<notwig_ext_api::UiLayout>,
    children: Vec<UiChildFrame>,
}

impl UiSession {
    #[must_use]
    pub fn new(builder: u64, generation: u32) -> Self {
        Self {
            builder,
            generation,
            ops: Vec::new(),
            stack: Vec::new(),
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn handle(&self) -> UiHandle {
        UiHandle::new(self.builder, self.generation)
    }

    #[must_use]
    pub fn generation(&self) -> u32 {
        self.generation
    }

    #[must_use]
    pub fn ops(&self) -> &[UiOp] {
        &self.ops
    }

    #[must_use]
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    /// Marks the start of a direct child draw.
    ///
    /// While a child frame is active, operations cannot close scopes opened by
    /// the parent. Child frames nest, so a child can call another extension.
    pub fn begin_child(&mut self) {
        self.children.push(UiChildFrame {
            floor: self.stack.len(),
            checkpoint: self.checkpoint(),
        });
    }

    /// Applies one operation inside the current child frame.
    pub fn apply(&mut self, handle: UiHandle, op: UiOp) -> Result<(), UiHostError> {
        if handle.builder() != self.builder || handle.generation() != self.generation {
            return Err(UiHostError::Stale);
        }
        op.validate().map_err(UiHostError::Invalid)?;
        if self.ops.len() >= MAX_UI_OPS {
            return Err(UiHostError::Budget);
        }

        match op {
            UiOp::Begin { layout, .. } => {
                if self.stack.len() >= MAX_UI_DEPTH {
                    return Err(UiHostError::Depth);
                }
                self.stack.push(layout);
                self.ops.push(op);
            }
            UiOp::End => {
                if self.stack.len() <= self.floor() {
                    return Err(UiHostError::Scope);
                }
                self.stack.pop();
                self.ops.push(op);
            }
            _ => self.ops.push(op),
        }
        Ok(())
    }

    /// Completes a child frame and verifies that it restored the parent scope.
    ///
    /// An unbalanced child is rolled back before the error is returned.
    pub fn finish_child(&mut self) -> Result<(), UiHostError> {
        let frame = self.children.pop().ok_or(UiHostError::Scope)?;
        if self.stack.len() == frame.floor {
            Ok(())
        } else {
            self.rollback(frame.checkpoint);
            Err(UiHostError::Unbalanced)
        }
    }

    /// Completes a failed child frame and restores its checkpoint.
    pub fn abort_child(&mut self) -> Result<(), UiHostError> {
        let frame = self.children.pop().ok_or(UiHostError::Scope)?;
        self.rollback(frame.checkpoint);
        Ok(())
    }

    /// Completes the root session and returns its operation log.
    pub fn finish(self) -> Result<Vec<UiOp>, UiHostError> {
        if self.children.is_empty() && self.stack.is_empty() {
            Ok(self.ops)
        } else {
            Err(UiHostError::Unbalanced)
        }
    }

    fn floor(&self) -> usize {
        self.children.last().map_or(0, |child| child.floor)
    }

    fn checkpoint(&self) -> UiCheckpoint {
        UiCheckpoint {
            ops_len: self.ops.len(),
            stack_len: self.stack.len(),
        }
    }

    fn rollback(&mut self, checkpoint: UiCheckpoint) {
        self.ops.truncate(checkpoint.ops_len);
        self.stack.truncate(checkpoint.stack_len);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct UiChildFrame {
    floor: usize,
    checkpoint: UiCheckpoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct UiCheckpoint {
    ops_len: usize,
    stack_len: usize,
}
