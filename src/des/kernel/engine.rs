use log::{info};
use crate::des::core::primitives::{imtypevec, IMTypeVec, InternalModelMessage, ModelRecord};
use crate::des::kernel::runtime::Services;
use crate::des::core::error::{Result, SimulationError};
// use crate::des::core::error::SimulationError::{InvalidMessage};
use crate::des::core::model::{Connector, Des, Model, Reportable};
use crate::des::core::time::{SDuration, STime};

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
            models: imtypevec(models),
            connectors: imtypevec(connectors),
            messages: imtypevec(messages),
            services,
        }
    }

    pub fn get_records(&self, model_id: &str) -> Result<Vec<ModelRecord>> {
        Ok(self
            .models
            .borrow()
            .iter()
            .find(|model| model.id() == model_id)
            .ok_or(SimulationError::ModelNotFound)?
            .records())
    }

    // Search through all the connectors and find any that match the source model id and source port.
    // There may be more than one.
    pub fn find_target_connectors_matching_source(&self, id: &str, port: &str) -> Vec<(String, String)> {
        self.connectors.borrow().iter()
            .filter_map(|connector| {
                if connector.source() == (&id.to_string(), &port.to_string()) {
                    Some((connector.target_id().clone(), connector.target_port().clone()))
                } else {
                    None
                }
            })
            .collect()
    }

    ///Given a model and an outgoing internal message, find the next model and next port for the internal message.
    pub fn next_model_messages(&self, source_model_id: &str, message: &InternalModelMessage) -> Vec<Message> {
        self.find_target_connectors_matching_source(source_model_id, message.port_name.as_str())
            .into_iter()
            .map(|(target_model, target_port)| {
                Message::new(source_model_id.to_string(), message.port_name.clone(), target_model, target_port, self.services.global_time(), message.content.clone())
            }).collect()
    }

    pub fn process_external_messages(&self) -> Result<()> {
        for m in self.models.borrow_mut().iter_mut() {
            let internal_messages: Vec<InternalModelMessage> = self.messages.borrow().iter()
                .filter_map(|message| {
                    if message.target_id == *m.id() {
                        Some(InternalModelMessage::new(message.target_port.clone(), message.content.clone()))
                    } else {
                        None
                    }
                }).collect();
            for message in internal_messages {
                m.events_ext(message.clone(), &self.services)?;
            }
        }
        Ok(())
    }

    pub fn advance_time(&self) -> SDuration {
        let until_next_event: SDuration = if self.messages.borrow().is_empty() {
            self.models.borrow().iter().fold(SDuration::INFINITY, |min, model| {
                SDuration::min(min, model.until_next_event())
            })
        } else {
            SDuration::NOW
        };
        
        self.models.borrow_mut().iter_mut().for_each(|model| {
            model.time_advance(until_next_event);
        });
        info!("Sim Global Time: {}", self.services.global_time());
        self.services.advance_global_time(until_next_event);
        until_next_event
    }

    pub fn process_internal_events(&self) -> Result<Vec<Message>> {
        let results: Result<Vec<Vec<Message>>> = self.models
            .borrow_mut()
            .iter_mut()
            .filter(|model| model.until_next_event() == SDuration::NOW) //Only need to work on things that are now due
            .map(|source_model| {
                info!("Model: {}", source_model.id());
                //Given the model, trigger any internal events.  Internal events my produce outbound messages or may error.
                let emitted_internal_messages = source_model.events_int(&self.services)?;
                
                let new_messages = emitted_internal_messages
                    .iter()
                    .map(|emitted_internal_message|
                        self.next_model_messages(source_model.id(), &emitted_internal_message))
                    .flatten()
                    .collect::<Vec<Message>>();

                Ok(new_messages)
            })
            .collect();

        let new_messages = results?.into_iter().flatten().collect();
        
        info!("Outbound messages: {:?}", new_messages);
        Ok(new_messages)
    }

    pub fn step(&self) -> Result<Vec<Message>> {
        self.process_external_messages()?;
        self.advance_time();
        let new_messages = self.process_internal_events()?;
        self.messages.replace(new_messages.clone());
        Ok(new_messages)
    }
}

type MessageContent = String;

#[derive(Debug, Default, Clone)]
pub struct Message {
    source_id: String,
    source_port: String,
    target_id: String,
    target_port: String,
    time: STime,
    content: MessageContent,
}

impl Message {
    fn source(&self) -> (&str, &str) {
        (&self.source_id, &self.source_port)
    }
    fn target(&self) -> (&str, &str) {
        (&self.target_id, &self.target_port)
    }
    fn time(&self) -> &STime { &self.time }
    fn content(&self) -> &MessageContent { &self.content }

    pub fn new(source_id: String, source_port: String, target_id: String, target_port: String, time: STime, content: MessageContent) -> Self {
        Self { source_id, source_port, target_id, target_port, time, content }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::des::core::primitives::{InternalModelMessage, ModelRecord};
    use crate::des::core::model::{DesExt, Des, Reportable};
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Debug, Default)]
    struct MockModel {
        received_messages: Vec<InternalModelMessage>,
        internal_messages_to_emit: Vec<InternalModelMessage>,
        next_event_time: SDuration,
    }

    impl Des for MockModel {
        fn events_ext(&mut self, message: InternalModelMessage, _services: &Services) -> Result<()> {
            self.received_messages.push(message);
            Ok(())
        }

        fn events_int(&mut self, _services: &Services) -> Result<Vec<InternalModelMessage>> {
            Ok(self.internal_messages_to_emit.drain(..).collect())
        }

        fn time_advance(&mut self, _time_delta: SDuration) {}

        fn until_next_event(&self) -> SDuration {
            self.next_event_time
        }
    }

    impl Reportable for MockModel {
        fn status(&self) -> String { "Mock".to_string() }
        fn records(&self) -> Vec<ModelRecord> { vec![] }
    }
    impl DesExt for MockModel {}

    #[test]
    fn test_process_external_messages() {
        let mock_model_inner = Rc::new(RefCell::new(MockModel::default()));
        let model = Model::new("mock_model".to_string(), mock_model_inner.clone());
        
        let services = Services::new(Rc::new(RefCell::new(rand::rng())));
        
        let message = Message::new(
            "source".to_string(), "out".to_string(),
            "mock_model".to_string(), "in".to_string(),
            STime::default(), "content".to_string()
        );
        
        let messages = vec![message];
        
        let sim = Simulation::new(vec![model], vec![], messages, services);
        
        let result = sim.process_external_messages();
        assert!(result.is_ok());
        
        let inner = mock_model_inner.borrow();
        assert_eq!(inner.received_messages.len(), 1);
        assert_eq!(inner.received_messages[0].content, "content");
        assert_eq!(inner.received_messages[0].port_name, "in");
    }

    #[test]
    fn test_process_internal_events() {
        let mut mock_model = MockModel::default();
        mock_model.next_event_time = SDuration::NOW;
        mock_model.internal_messages_to_emit.push(InternalModelMessage::new("out_port".to_string(), "internal_content".to_string()));
        
        let mock_model_inner = Rc::new(RefCell::new(mock_model));
        let model = Model::new("source_model".to_string(), mock_model_inner.clone());
        
        let connector = Connector::new(
            "conn1".to_string(),
            "source_model".to_string(), "target_model".to_string(),
            "out_port".to_string(), "in_port".to_string()
        );
        
        let services = Services::new(Rc::new(RefCell::new(rand::rng())));
        
        let sim = Simulation::new(vec![model], vec![connector], vec![], services);
        
        let result = sim.process_internal_events();
        assert!(result.is_ok());
        
        let new_messages = result.unwrap();
        assert_eq!(new_messages.len(), 1);
        assert_eq!(new_messages[0].source_id, "source_model");
        assert_eq!(new_messages[0].target_id, "target_model");
        assert_eq!(new_messages[0].target_port, "in_port");
        assert_eq!(new_messages[0].content, "internal_content");
    }
}
