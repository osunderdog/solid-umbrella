use std::fmt::Debug;
use crate::des::core::time::SDuration;
use crate::des::kernel::runtime::Services;
use crate::des::core::primitives::{InternalModelMessage, ModelRecord, IMType};
use crate::des::core::error::Result;

type ModelDesType = IMType<dyn DesExt>;
pub struct Model {
    id: String,
    inner: ModelDesType
}


pub trait Des {
    fn events_ext(&mut self, message: InternalModelMessage, services:&Services) -> Result<()>;
    fn events_int(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>>;
    fn time_advance(&mut self, time_delta: SDuration);
    fn until_next_event(&self) -> SDuration;
}
impl Des for Model {
    fn events_ext(&mut self, message: InternalModelMessage, services: &Services) -> Result<()> {
        self.inner.borrow_mut().events_ext(message, services)
    }

    fn events_int(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>> {
        self.inner.borrow_mut().events_int(services)
    }

    fn time_advance(&mut self, time_delta: SDuration) {
        self.inner.borrow_mut().time_advance(time_delta)
    }

    fn until_next_event(&self) -> SDuration {
        self.inner.borrow_mut().until_next_event().clone()
    }
}

pub trait Reportable {
    fn status(&self) -> String;
    fn records(&self) -> Vec<ModelRecord>;
}

pub trait DesExt: Des + Reportable {}


impl Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Model: {}", self.id)
    }
}

impl Model {
    pub fn new(id: String, inner: ModelDesType) -> Self {Self {id, inner}}
    pub fn id(&self) -> &String {&self.id}
}

impl Reportable for Model {
    fn status(&self) -> String {
        self.inner.borrow().status()
    }

    fn records(&self) -> Vec<ModelRecord> {
        self.inner.borrow().records()
    }
}


#[derive(Debug, Default, Clone)]
pub struct Connector {
    id: String,
    source_id: String,
    target_id: String,
    source_port: String,
    target_port: String,
}

impl Connector {
    pub fn new(id: String, source_id: String, target_id: String, source_port: String, target_port: String) -> Self {
        Self {id, source_id, target_id, source_port, target_port}
    }
    pub fn id(&self) -> &String {&self.id}
    pub fn source_id(&self) -> &String {&self.source_id}
    pub fn target_id(&self) -> &String {&self.target_id}
    pub fn source_port(&self) -> &String {&self.source_port}
    pub fn target_port(&self) -> &String {&self.target_port}

    pub fn source(&self) -> (&String, &String) {
        (&self.source_id, &self.source_port)
    }
    pub fn target(&self) -> (&String, &String) {
        (&self.target_id, &self.target_port)
    }

}

