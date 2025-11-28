use desrust::des::core::primitives::imtype;
// use desrust::des::core::primitives::InternalModelMessage;
use desrust::des::kernel::engine::Simulation;
use desrust::des::kernel::runtime::Services;
use desrust::des::core::model::{Model, Connector};
use desrust::des::stdlib::generator::{Generator};
use desrust::des::stdlib::storage::{Storage};
use desrust::des::stdlib::processor::{Processor};
use env_logger;

fn main() {
    //intialize logging.
    env_logger::init();

    let generator01 = Model::new("Generator01".to_string(),
                                 imtype(Generator::new(
        desrust::des::core::random::Continuous::Normal { mean: 3.0, std_dev: 1.0 },
        "job".to_string(),
        false
    )));
    let generator02 = Model::new("Generator02".to_string(),
                                 imtype(Generator::new(
        desrust::des::core::random::Continuous::Normal { mean: 1.0, std_dev: 0.5 },
            "job".to_string(),
            false
    )));
    
    let processor = Model::new("Processor01".to_string(), imtype(Processor::new(
        desrust::des::core::random::Continuous::Normal { mean: 2.0, std_dev: 0.5 },
        "process".to_string(),
        "processed".to_string(),
        10,
        true
    )));

    let storage = Model::new("Storage01".to_string(), imtype(Storage::new("put".to_string(), "get".to_string(), "store".to_string(), true)));
    
    let models: Vec<Model> = vec![generator01, generator02, processor, storage];
    
    let connectors = vec![
        Connector::new("con01".to_string(), "Generator01".to_string(), "Processor01".to_string(), "job".to_string(), "process".to_string()),
        Connector::new("con02".to_string(), "Generator02".to_string(), "Processor01".to_string(), "job".to_string(), "process".to_string()),
        Connector::new("con03".to_string(), "Processor01".to_string(), "Storage01".to_string(), "processed".to_string(), "put".to_string())
    ];
    
    let services = Services::default();
    let sim = Simulation::new(models, connectors, vec![], services);
    for _ in 0 .. 100 {
        println!("Sim:{:?}", sim);
        let messages = sim.step();
        println!("{:?}", messages);
    }

    println!("--- Processor Records ---");
    match sim.get_records("Processor01") {
        Ok(records) => {
            let _ = records.iter().map(|r| println!("{}", r)).collect::<Vec<_>>();
        },
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }

    println!("--- Storage Records ---");
    match sim.get_records("Storage01") {
        Ok(records) => {
            let _ = records.iter().map(|r| println!("{}", r)).collect::<Vec<_>>();
        },
        Err(e) => {
            println!("Error: {:?}", e);
        }
    }
}
