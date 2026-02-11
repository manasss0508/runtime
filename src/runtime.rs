pub use executor::{Executor,Waker};
pub use reactor::*;
mod executor;
mod reactor;


pub fn init() -> Executor {
    Reactor::start();
    Executor::new()
}




