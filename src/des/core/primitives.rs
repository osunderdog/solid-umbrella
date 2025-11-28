use std::cell::RefCell;
use std::rc::Rc;
use std::fmt::Display;
use crate::des::core::time::STime;

// From imtypes.rs
///Type representing a counted reference to a type.
pub type IMType<T> = Rc<RefCell<T>>;

///turn something into a counted reference.
pub fn imtype<T>(x:T) -> IMType<T> {
    Rc::new(RefCell::new(x))
}

///Type representing a counted reference to vec of types
pub type IMTypeVec<T> = IMType<Vec<T>>;

pub fn imtypevec<T>(x:Vec<T>) -> IMTypeVec<T> {
    Rc::new(RefCell::new(x))
}

// From simtypes.rs

#[derive(Debug, Clone, Default)]
pub struct ModelRecord {
    pub time: STime,
    pub action: String,
    pub subject: String
}
impl ModelRecord {
    pub fn new(time: STime, action: String, subject: String) -> Self {
        Self {time, action, subject}
    }
}

impl Display for ModelRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.4}:{}:{}", self.time, self.action, self.subject)
    }
}

#[derive(Debug, Default, Clone)]
pub struct InternalModelMessage {
    pub port_name: String,
    pub content: String
}

impl InternalModelMessage {
    pub fn new(port_name: String, content: String) -> Self {
        Self {port_name, content}
    }
}
