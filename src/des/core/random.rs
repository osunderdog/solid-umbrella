use crate::des::core::error::{Result};
use std::{cell::RefCell, rc::Rc};
use rand::distr::Distribution;
use rand::rngs::ThreadRng;
use rand_distr::Normal;

pub type DynRng = Rc<RefCell<ThreadRng>>;

#[derive(Debug, Clone)]
pub enum Continuous {
    Normal { mean: f64, std_dev: f64}
}

impl Default for Continuous {
    fn default() -> Self {
        Self::Normal { mean: 3.0, std_dev: 1.0 }
    }
}

impl Continuous {
    pub fn random_variate(&self, rng: &DynRng) -> Result<f64>
    {
        let mut rng = rng.borrow_mut();
        match self {
            Continuous::Normal { mean, std_dev } => {
                let value = Normal::new(*mean, *std_dev).unwrap().sample(&mut rng);
                Ok(value)
            }
        }
    }
}


#[cfg(test)]
mod tests {
    // Import items from the outer scope (the parent module)
    use super::*;

    #[test]
    fn test_continuous_random_variate() {
        let rng = Rc::new(RefCell::new(rand::rng()));
        let continuous = Continuous::Normal { mean: 3.0, std_dev: 1.0 };
        let result = continuous.random_variate(&rng);
        assert!(result.is_ok());
    }
}