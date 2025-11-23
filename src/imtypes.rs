use std::cell::RefCell;
use std::rc::Rc;

///Type representing a counted reference to a type.
type IMType<T> = Rc<RefCell<T>>;

///turn something into a counted reference.
pub fn imtype<T>(x:T) -> IMType<T> {
    Rc::new(RefCell::new(x))
}

///Type representing a counted reference to vec of types
pub type IMTypeVec<T> = IMType<Vec<T>>;

pub fn imtypevec<T>(x:Vec<T>) -> IMTypeVec<T> {
    Rc::new(RefCell::new(x))
}