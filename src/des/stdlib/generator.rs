use std::ops::SubAssign;
use crate::des::core::primitives::{InternalModelMessage, ModelRecord};
use crate::des::core::random::Continuous as ContinuousRandomVariable;
use crate::des::kernel::runtime::Services;
use crate::des::core::error::Result;
use crate::des::core::model::{Des, DesExt, Reportable};
use log::{info};
use crate::des::core::time::{SDuration, STime};

#[derive(Debug, Clone)]
enum Phase {
    Initializing,
    Generating
}

impl Default for Phase {
    fn default() -> Self {
        Self::Initializing
    }
}

#[derive(Debug, Clone)]
struct PortsIn {}
#[derive(Debug, Clone)]
struct PortsOut {
    job: String
}

#[derive(Debug, Clone, Default)]
struct State {
    phase: Phase,
    until_next_event: SDuration,
    last_job: usize,
    records: Vec<ModelRecord>
}

impl State {

}


#[derive(Debug, Clone)]
pub struct Generator {
    message_interdeparture_time: ContinuousRandomVariable,
    ports_in: PortsIn,
    ports_out: PortsOut,
    store_records: bool,
    state: State
}

impl Generator {
    pub fn new(message_interdeparture_time: ContinuousRandomVariable, ports_out_name: String, store_records: bool) -> Generator {
        Generator {message_interdeparture_time,
            ports_in: PortsIn {},
            ports_out: PortsOut {job: ports_out_name.to_string()},
            store_records,
            state: State::default()
        }
    }
    pub fn initialize(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>>{
        let interdeparture = SDuration::new(self.message_interdeparture_time.random_variate(services.rng())?);
        self.state.phase = Phase::Generating;
        self.state.until_next_event = interdeparture.clone();
        info!("Generator Initialized: interdeparture: {}", interdeparture);
        Ok(Vec::new())
    }

    pub fn release_job(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>> {
        let interdeparture = SDuration::new(self.message_interdeparture_time.random_variate(services.rng())?);
        self.state.phase = Phase::Generating;
        self.state.until_next_event = interdeparture.clone();
        self.state.last_job += 1;
        self.record(services.global_time(),
                    "Generation".to_string(),
                    format!("{} {}", self.ports_out.job, self.state.last_job));
        let emitted_internal_model_message = InternalModelMessage::new(self.ports_out.job.clone(),
                                                                       format!("{} {}", self.ports_out.job, self.state.last_job));
        info!("Generator Emitted Internal Message: {:?}", emitted_internal_model_message);
        Ok(vec![emitted_internal_model_message])
    }

    fn record(&mut self, time: STime, action: String, subject: String) {
        info!("{}:{}:{}", time, action, subject);
        if self.store_records {
            self.state.records.push(ModelRecord::new(time, action, subject));
        }
    }


}

impl SubAssign for SDuration {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

/// A Generator generates a new event when message_interdeparture_time arrives.
impl Des for Generator {
    /// Generator should not receive any incoming external events.  There's no port for it.
    /// So ignore
    fn events_ext(&mut self, _message: InternalModelMessage, _services: &Services) -> Result<()> {
        Ok(())
    }

    fn events_int(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>> {
        match self.state.phase {
            Phase::Initializing => self.initialize(services),
            Phase::Generating => self.release_job(services)
        }
    }
    fn time_advance(&mut self, time_delta: SDuration) {
        self.state.until_next_event -= time_delta;
    }

    fn until_next_event(&self) -> SDuration {
        self.state.until_next_event.clone()
    }

}

impl Reportable for Generator {
    fn status(&self) -> String {
        format!("Generating {}s", self.ports_out.job)
    }

    fn records(&self) -> Vec<ModelRecord> {
        self.state.records.clone()
    }
}

impl DesExt for Generator {}