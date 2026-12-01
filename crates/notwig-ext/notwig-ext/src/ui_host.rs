//! Host-owned UI builder sessions.
//!
//! The session validates builder tokens, scope nesting, operation budgets, and
//! child-call boundaries. It stores a flat operation log; rendering and layout
//! are owned by `notwig-renderer`.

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
}

impl UiSession {
    #[must_use]
    pub fn new(builder: u64, generation: u32) -> Self {
        Self {
            builder,
            generation,
            ops: Vec::new(),
            stack: Vec::new(),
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

    /// Applies one operation while enforcing a child-call scope floor.
    pub fn apply(&mut self, handle: UiHandle, floor: usize, op: UiOp) -> Result<(), UiHostError> {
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
                if self.stack.len() <= floor {
                    return Err(UiHostError::Scope);
                }
                self.stack.pop();
                self.ops.push(op);
            }
            _ => self.ops.push(op),
        }
        Ok(())
    }

    /// Returns the current scope floor for a child extension draw.
    #[must_use]
    pub fn child_floor(&self) -> usize {
        self.stack.len()
    }

    /// Verifies that a child draw restored the scope it started with.
    pub fn finish_child(&self, floor: usize) -> Result<(), UiHostError> {
        if self.stack.len() == floor {
            Ok(())
        } else {
            Err(UiHostError::Unbalanced)
        }
    }

    /// Creates a rollback point for a child draw.
    #[must_use]
    pub fn checkpoint(&self) -> UiCheckpoint {
        UiCheckpoint {
            ops_len: self.ops.len(),
            stack_len: self.stack.len(),
        }
    }

    /// Restores a checkpoint after a failed child draw.
    pub fn rollback(&mut self, checkpoint: UiCheckpoint) {
        self.ops.truncate(checkpoint.ops_len);
        self.stack.truncate(checkpoint.stack_len);
    }

    /// Completes the root session and returns its operation log.
    pub fn finish(self) -> Result<Vec<UiOp>, UiHostError> {
        if self.stack.is_empty() {
            Ok(self.ops)
        } else {
            Err(UiHostError::Unbalanced)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiCheckpoint {
    ops_len: usize,
    stack_len: usize,
}
