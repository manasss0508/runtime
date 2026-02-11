pub use executor::{spwan,Executor,Waker};
pub use reactor::*;
mod executor;
mod reactor;


pub fn init() -> Executor {
    Reactor::start();
    Executor::new()
}




