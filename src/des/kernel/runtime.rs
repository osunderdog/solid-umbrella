use crate::des::core::primitives::{imtype, IMType};
use crate::des::core::random::DynRng;
use crate::des::core::time::{SDuration, STime};
#[derive(Debug, Default, Clone)]
pub struct Services{
    global_time: IMType<STime>,
    global_rng: DynRng
}

impl Services {
    pub fn new(rng: DynRng) -> Self {
        Self {
            global_time: imtype(STime::default()),
            global_rng: rng
        }
    }
    pub fn rng(&self) -> &DynRng {&self.global_rng}
    pub fn global_time(&self) -> STime {self.global_time.borrow().clone()}
    pub fn set_global_time(&self, time: STime) {self.global_time.replace(time);}
    pub fn advance_global_time(&self, duration: SDuration) {self.set_global_time(self.global_time() + duration);}


}

