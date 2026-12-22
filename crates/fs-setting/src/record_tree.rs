//! A profile record as rows: the tree flattened in pre-order (each row names the index of the node above), and back.
//!
//! Pattern: Adapter (the Composite `Node` <-> typed rows; no blob).

// `Refusal` is the one refusal type of the contract
#![allow(clippy::result_large_err)]

use fs_kernel_interfaces::module::kinds;

use crate::ports::{Node, RecordNode, Refusal, Value};

/// `unavailable`: nothing changed.
pub(crate) fn unavailable(detail: &str) -> Refusal {
    Refusal::saying(&kinds::UNAVAILABLE, detail)
}

/// The rows of `root`. A node with `hidden` or `more` is only a part of a record, which the rows cannot keep: `unavailable`.
pub(crate) fn to_rows(root: &Node) -> Result<Vec<RecordNode>, Refusal> {
    let mut rows = Vec::new();
    push(&mut rows, root, None)?;
    Ok(rows)
}

fn push(rows: &mut Vec<RecordNode>, node: &Node, parent: Option<i64>) -> Result<(), Refusal> {
    if !node.hidden.is_empty() || !node.more.is_empty() {
        return Err(unavailable("record-partial"));
    }
    let seq = i64::try_from(rows.len()).map_err(|_| unavailable("record-too-large"))?;
    let values = node.values.iter();
    rows.push(RecordNode {
        parent,
        id: node.id.clone(),
        kind: node.kind.clone(),
        role: node.role.clone(),
        values: values.map(|v| (v.path.clone(), v.text.clone())).collect(),
    });
    for child in &node.children {
        push(rows, child, Some(seq))?;
    }
    Ok(())
}

/// The tree of `rows`; rows that are no tree are `unavailable`.
pub(crate) fn to_node(rows: Vec<RecordNode>) -> Result<Node, Refusal> {
    let damaged = || unavailable("record-damaged");
    let mut parents = Vec::with_capacity(rows.len());
    let mut nodes = Vec::with_capacity(rows.len());
    for row in rows {
        let mut node = Node::new(&row.kind, &row.id);
        node.role = row.role;
        node.values = row.values.iter().map(|(p, t)| Value::new(p, t)).collect();
        parents.push(row.parent);
        nodes.push(node);
    }
    // From the last row up: a node has all its children before it moves into its parent.
    while nodes.len() > 1 {
        let mut node = nodes.pop().ok_or_else(damaged)?;
        node.children.reverse();
        let parent = parents
            .pop()
            .flatten()
            .and_then(|p| usize::try_from(p).ok());
        let above = parent.and_then(|p| nodes.get_mut(p)).ok_or_else(damaged)?;
        above.children.push(node);
    }
    let mut root = nodes.pop().ok_or_else(damaged)?;
    root.children.reverse();
    Ok(root)
}
