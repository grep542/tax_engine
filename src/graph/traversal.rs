use crate::graph::graph_builder::{Node, TaxGraph};
use petgraph::Direction;

pub fn project_has_rd_expense(graph: &TaxGraph, project_name: &str) -> bool {
    let Some(project_index) = graph.project_nodes.get(project_name).copied() else {
        return false;
    };

    graph
        .graph
        .neighbors_directed(project_index, Direction::Outgoing)
        .any(|node_index| match &graph.graph[node_index] {
            Node::Expense { class, .. } => class.is_rd_eligible(),
            _ => false,
        })
}
