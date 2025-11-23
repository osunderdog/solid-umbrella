use crate::services::{Services, DESDuration};
use crate::message::Message;
use crate::error::Result;

#[derive(Default, Debug, Clone)]
pub struct Model;


pub trait Des {
    fn events_ext(&self, message:Message, services:Services) -> Result<()>;
    fn events_int(&self, services: Services) -> Result<Vec<Message>>;
    fn time_advance(&self, time_delta: DESDuration);
}

impl Des for Model {
    fn events_ext(&self, message: Message, services: Services) -> Result<()> {
        todo!()
    }

    fn events_int(&self, services: Services) -> Result<Vec<Message>> {
        todo!()
    }

    fn time_advance(&self, time_delta: DESDuration) {
        todo!()
    }
}

impl Model {}


#[derive(Debug, Default, Clone)]
pub struct Connector;