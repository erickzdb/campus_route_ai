use colored::*;
use crate::algorithms::dijkstra::shortest_path;
use crate::models::graph::CampusGraph;
use crate::utils::input::read_input;

pub struct RouteService {
    graph: CampusGraph,
}

impl RouteService {
    pub fn new() -> Self {
        Self {
            graph: CampusGraph::new(),
        }
    }

    pub fn run(&mut self) {
        loop {
            println!("\n{}", "=== CAMPUS ROUTE AI ===".blue());

            println!("1 - Adicionar local");
            println!("2 - Conectar locais");
            println!("3 - Listar locais");
            println!("4 - Calcular menor rota");
            println!("5 - Sair");

            let option = read_input();

            match option.as_str() {
                "1" => self.add_location(),

                "2" => self.connect_locations(),

                "3" => self.graph.list_locations(),

                "4" => self.calculate_route(),

                "5" => {
                    println!("{}", "Encerrando sistema...".red());
                    break;
                }

                _ => println!("{}", "Opção inválida!".red()),
            }
        }
    }

    fn add_location(&mut self) {
        println!("Digite o nome do local:");

        let name = read_input();

        self.graph.add_location(&name);
    }

    fn connect_locations(&mut self) {
        println!("Local de origem:");
        let from = read_input();

        println!("Local de destino:");
        let to = read_input();

        println!("Distância:");
        let distance_input = read_input();

        let distance: f64 = match distance_input.parse() {
            Ok(value) => value,
            Err(_) => {
                println!("{}", "Distância inválida!".red());
                return;
            }
        };

        self.graph
            .connect_locations(&from, &to, distance);
    }

    fn calculate_route(&self) {
        println!("Local inicial:");
        let start = read_input();

        let start_node = match self.graph.get_node(&start) {
            Some(node) => node,
            None => {
                println!("{}", "Local não encontrado.".red());
                return;
            }
        };

        let paths = shortest_path(&self.graph.graph, start_node);

        println!("\n{}", "=== MENORES DISTÂNCIAS ===".green());

        for (node, distance) in paths {
            let name = &self.graph.graph[node];

            println!("{} -> {:.2} metros", name, distance);
        }
    }
}