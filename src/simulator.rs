use crate::imtypes;
use crate::imtypes::IMTypeVec;
use crate::models::Model;

#[derive(Debug, Default, Clone)]
pub struct Connector;
#[derive(Debug, Default, Clone)]
pub struct Message;
#[derive(Debug, Default, Clone)]
pub struct Services;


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
}
