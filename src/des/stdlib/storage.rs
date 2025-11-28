use crate::des::core::error::{Result, SimulationError};
use crate::des::core::primitives::{InternalModelMessage, ModelRecord};
use crate::des::core::model::{Des, DesExt, Reportable};
use crate::des::kernel::runtime::Services;
use crate::des::core::time::{SDuration, STime};

struct PortsIn {
    put: String,
    get: String
}

enum ArrivalPort {
    Put,
    Get,
    Unknown
}

struct PortsOut {
    stored: String
}

pub struct State {
    phase: Phase,
    until_next_event: SDuration,
    job: Option<String>,
    pub records: Vec<ModelRecord>
}
impl Default for State {
    fn default() -> Self {
        Self {
            phase: Phase::Passive,
            until_next_event: SDuration::INFINITY,
            job: None,
            records: Vec::new()
        }
    }
}

enum Phase {
    Passive,
    JobFetch
}

pub struct Storage {
    ports_in: PortsIn,
    ports_out: PortsOut,
    store_records:bool,
    pub state:State
}

impl Storage {
    pub fn new(put_port: String,
               get_port: String,
               stored_port: String,
               store_records: bool) -> Self {
        Self {
            ports_in: PortsIn {
                put: put_port,
                get: get_port
            },
            ports_out: PortsOut {
                stored: stored_port
            },
            store_records,
            state: State::default()
        }
    }

    fn arrival_port(&self, message_port: &str) -> ArrivalPort {
        if message_port == self.ports_in.put {
            return ArrivalPort::Put;
        }
        if message_port == self.ports_in.get {
            return ArrivalPort::Get;
        }
        ArrivalPort::Unknown
    }

    fn get_job(&mut self) {
        self.state.phase = Phase::JobFetch;
        self.state.until_next_event = SDuration::NOW;
    }

    fn hold_job(&mut self, incoming_message: InternalModelMessage, services: &Services) {
        self.state.job = Some(incoming_message.content.clone());
        self.record(services.global_time(),
                    "Arrival".to_string(),
                    incoming_message.content.clone());
    }

    fn release_job(&mut self, services: &Services) -> Vec<InternalModelMessage> {
        self.state.phase = Phase::Passive;
        self.state.until_next_event = SDuration::INFINITY;
        self.record(services.global_time(),
                    "Departure".to_string(),
                    self.state.job.clone().unwrap_or_else(|| "None".to_string()));
        match &self.state.job {
            Some(job) => vec![InternalModelMessage::new(self.ports_out.stored.clone(),
                                                        job.clone())],
            None => vec![]
        }
    }
    fn passivate(&mut self) -> Vec<InternalModelMessage> {
        self.state.phase = Phase::Passive;
        self.state.until_next_event = SDuration::INFINITY;
        vec![]
    }

    fn record(&mut self, time: STime, action: String, subject: String) {
        if self.store_records {
            self.state.records.push(ModelRecord {
                time,
                action,
                subject
            });
        }
    }
}

impl Des for Storage {
    fn events_ext(&mut self, message: InternalModelMessage, services: &Services) -> Result<()> {
        match self.arrival_port(&message.port_name) {
            ArrivalPort::Put => Ok(self.hold_job(message, services)),
            ArrivalPort::Get => Ok(self.get_job()),
            ArrivalPort::Unknown => Err(SimulationError::InvalidMessage)
        }
    }
    fn events_int(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>> {
        match self.state.phase {
            Phase::Passive => Ok(self.passivate()),
            Phase::JobFetch => Ok(self.release_job(services))
        }
    }

    fn time_advance(&mut self, time_delta: SDuration) {
        self.state.until_next_event -= time_delta;
    }

    fn until_next_event(&self) -> SDuration {self.state.until_next_event.clone()}
}

impl Reportable for Storage {
    fn status(&self) -> String {
        match &self.state.job {
            Some(job) => format!("Storing: {}", job),
            None => "Empty".to_string()
        }
    }

    fn records(&self) -> Vec<ModelRecord> {
        self.state.records.clone()
    }
}
impl DesExt for Storage {}