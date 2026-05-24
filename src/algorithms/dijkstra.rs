use petgraph::algo::dijkstra;
use petgraph::graph::{Graph, NodeIndex};
use std::collections::HashMap;

pub fn shortest_path(
    graph: &Graph<String, f64>,
    start: NodeIndex,
) -> HashMap<NodeIndex, f64> {
    dijkstra(graph, start, None, |e| *e.weight())
}