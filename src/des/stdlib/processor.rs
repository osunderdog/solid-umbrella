use std::collections::VecDeque;
use crate::des::core::primitives::{InternalModelMessage, ModelRecord};
use crate::des::core::random::Continuous as ContinuousRandomVariable;
use crate::des::kernel::runtime::Services;
use crate::des::core::error::{Result};
use crate::des::core::model::{Des, DesExt, Reportable};
use log::{info, warn};
use crate::des::core::time::{SDuration, STime};

#[derive(Debug, Clone, PartialEq)]
enum Phase {
    Passive,
    Busy,
}

impl Default for Phase {
    fn default() -> Self {
        Self::Passive
    }
}

#[derive(Debug, Clone)]
struct PortsIn {
    job: String,
}

#[derive(Debug, Clone)]
struct PortsOut {
    processed: String,
}

#[derive(Debug, Clone, Default)]
pub struct State {
    phase: Phase,
    until_next_event: SDuration,
    queue: VecDeque<String>,
    current_job: Option<String>,
    records: Vec<ModelRecord>,
}

#[derive(Debug, Clone)]
pub struct Processor {
    service_time: ContinuousRandomVariable,
    max_queue_size: usize,
    ports_in: PortsIn,
    ports_out: PortsOut,
    store_records: bool,
    pub state: State,
}

impl Processor {
    pub fn new(
        service_time: ContinuousRandomVariable,
        input_port: String,
        output_port: String,
        max_queue_size: usize,
        store_records: bool,
    ) -> Self {
        Self {
            service_time,
            max_queue_size,
            ports_in: PortsIn { job: input_port },
            ports_out: PortsOut { processed: output_port },
            store_records,
            state: State {
                phase: Phase::Passive,
                until_next_event: SDuration::INFINITY,
                queue: VecDeque::new(),
                current_job: None,
                records: Vec::new(),
            },
        }
    }

    fn process_job(&mut self, job: String, services: &Services) -> Result<()> {
        self.state.phase = Phase::Busy;
        self.state.current_job = Some(job.clone());
        let duration = SDuration::new(self.service_time.random_variate(services.rng())?);
        self.state.until_next_event = duration;
        
        self.record(
            services.global_time(),
            "StartProcessing".to_string(),
            job,
        );
        Ok(())
    }

    fn job_arrival(&mut self, message: InternalModelMessage, services: &Services) -> Result<()> {
        self.record(
            services.global_time(),
            "Arrival".to_string(),
            message.content.clone(),
        );

        match self.state.phase {
            Phase::Passive => {
                self.process_job(message.content, services)?;
            }
            Phase::Busy => {
                if self.state.queue.len() < self.max_queue_size {
                    self.state.queue.push_back(message.content.clone());
                    self.record(
                        services.global_time(),
                        "Queue".to_string(),
                        format!("Queued: {} (Size: {})", message.content, self.state.queue.len()),
                    );
                } else {
                    warn!("Processor queue full. Dropping job: {}", message.content);
                    self.record(
                        services.global_time(),
                        "Drop".to_string(),
                        message.content,
                    );
                }
            }
        }
        Ok(())
    }

    fn finish_processing(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>> {
        let finished_job = self.state.current_job.take().unwrap_or_else(|| "Unknown".to_string());
        
        self.record(
            services.global_time(),
            "FinishProcessing".to_string(),
            finished_job.clone(),
        );

        let output_message = InternalModelMessage::new(
            self.ports_out.processed.clone(),
            finished_job,
        );

        if let Some(next_job) = self.state.queue.pop_front() {
            self.process_job(next_job, services)?;
        } else {
            self.state.phase = Phase::Passive;
            self.state.until_next_event = SDuration::INFINITY;
        }

        Ok(vec![output_message])
    }

    fn record(&mut self, time: STime, action: String, subject: String) {
        info!("{}:{}:{}", time, action, subject);
        if self.store_records {
            self.state.records.push(ModelRecord::new(time, action, subject));
        }
    }
}

impl Des for Processor {
    fn events_ext(&mut self, message: InternalModelMessage, services: &Services) -> Result<()> {
        if message.port_name == self.ports_in.job {
            self.job_arrival(message, services)
        } else {
            Ok(()) // Ignore messages to unknown ports
        }
    }

    fn events_int(&mut self, services: &Services) -> Result<Vec<InternalModelMessage>> {
        match self.state.phase {
            Phase::Busy => self.finish_processing(services),
            Phase::Passive => Ok(vec![]), // Should not happen if time logic is correct
        }
    }

    fn time_advance(&mut self, time_delta: SDuration) {
        self.state.until_next_event -= time_delta;
    }

    fn until_next_event(&self) -> SDuration {
        self.state.until_next_event.clone()
    }
}

impl Reportable for Processor {
    fn status(&self) -> String {
        match self.state.phase {
            Phase::Passive => "Passive".to_string(),
            Phase::Busy => format!(
                "Busy processing: {} (Queue: {})", 
                self.state.current_job.as_deref().unwrap_or("None"), 
                self.state.queue.len()
            ),
        }
    }

    fn records(&self) -> Vec<ModelRecord> {
        self.state.records.clone()
    }
}

impl DesExt for Processor {}
