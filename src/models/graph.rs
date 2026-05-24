use petgraph::graph::{Graph, NodeIndex};
use std::collections::HashMap;

pub struct CampusGraph {
    pub graph: Graph<String, f64>,
    pub locations: HashMap<String, NodeIndex>,
}

impl CampusGraph {
    pub fn new() -> Self {
        Self {
            graph: Graph::new(),
            locations: HashMap::new(),
        }
    }

    pub fn add_location(&mut self, name: &str) {
        if self.locations.contains_key(name) {
            println!("Local já existe.");
            return;
        }

        let node = self.graph.add_node(name.to_string());

        self.locations.insert(name.to_string(), node);

        println!("Local adicionado.");
    }

    pub fn connect_locations(
        &mut self,
        from: &str,
        to: &str,
        distance: f64,
    ) {
        let from_node = self.locations.get(from);
        let to_node = self.locations.get(to);

        match (from_node, to_node) {
            (Some(&from_index), Some(&to_index)) => {
                self.graph.add_edge(from_index, to_index, distance);

                println!("Conexão criada com sucesso!");
            }

            _ => {
                println!("Um dos locais não existe.");
            }
        }
    }

    pub fn list_locations(&self) {
        println!("\n=== LOCAIS CADASTRADOS ===");

        for name in self.locations.keys() {
            println!("- {}", name);
        }
    }

    pub fn get_node(&self, name: &str) -> Option<NodeIndex> {
        self.locations.get(name).copied()
    }
}