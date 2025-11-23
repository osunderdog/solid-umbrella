use log::info;
use crate::imtypes;
use crate::imtypes::IMTypeVec;
use crate::message::Message;
use crate::models::{Connector, Des, Model};
use crate::services::Services;
use crate::error::Result;


#[derive(Clone, Default, Debug)]
pub struct Simulation {
    models: IMTypeVec<Model>,
    connectors: IMTypeVec<Connector>,
    messages: IMTypeVec<Message>,
    services: Services,
}

impl Simulation {
    // Take ownership of the models, etc.
    pub fn new(models: Vec<Model>, connectors: Vec<Connector>, messages: Vec<Message>, services: Services) -> Self {
        Self {
            models: imtypes::imtypevec(models),
            connectors: imtypes::imtypevec(connectors),
            messages: imtypes::imtypevec(messages),
            services
        }
    }

    pub fn step(&self) -> Result<Vec<Message>> {
        // process external messages
        let _ = self.models.borrow().iter()
            .map(|m| {self.messages.borrow().iter()
                .map(|message| {m.events_ext(message.clone(), self.services.clone())}).collect()})
        .collect::<Vec<Result<()>>>();

        let int_result: Vec<Result<Vec<Message>>> = self.models
            .borrow()
            .iter()
            .map(|m| {
                m.events_int(self.services.clone())
            }).collect();

        int_result
            .into_iter() // Convert the Vec into an iterator of Results
            .collect::<Result<Vec<Vec<Message>>>>() // Collect into a Result<Vec<Vec<Message>>, E>
            .map(|vec_of_vecs| vec_of_vecs.into_iter().flatten().collect())
        //
        // let foo = int_result.into_iter().flatten().collect();
        // // process internal messages
        // foo
    }
}
