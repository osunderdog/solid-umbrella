use desrust::simulator::{Connector, Message, Simulation, Services};
use desrust::models::{Model};

fn main() {
    let models = vec![Model::default(); 10];
    let connectors = vec![Connector::default(); 3];
    let messages = vec![Message::default(); 5];
    let services = Services::default();
    let sim = Simulation::new(models, connectors, messages, services);
    println!("{:?}", sim);
}
