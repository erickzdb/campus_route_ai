mod models;
mod algorithms;
mod services;
mod utils;

use services::route_service::RouteService;

fn main() {
    let mut service = RouteService::new();

    service.run();
}