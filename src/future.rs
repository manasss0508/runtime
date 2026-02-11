use crate::runtime::{Waker};

//custom future trait
pub trait Future {
    type Output;
    fn poll(&mut self, waker: &Waker) -> PollState<Self::Output>;
}


// enum to return state of future after poll
pub enum PollState<T> {
    Ready(T),
    Pending,
}

//joinall
fn join_all<F:Future>(futures: Vec<F>) -> JoinAll<F> {
    let mut futures = futures.into_iter().map(|x| (false,x)).collect();
    JoinAll {
        futures,
        finished_count:0
    }
}
struct JoinAll<F: Future> {
    futures: Vec<(bool,F)>,
    finished_count: usize
}

impl<F:Future> Future for JoinAll<F> {
    type Output = String;
    fn poll(&mut self, waker: &Waker) -> PollState<Self::Output> {
        for (finished,future) in self.futures.iter_mut() {
            if *finished {
                continue;
            }

            match future.poll(waker) {
                PollState::Ready(_) => {
                    *finished = true;
                    self.finished_count += 1
                }
                PollState::Pending => {
                    continue
                }
            }

        }
        if self.finished_count == self.futures.len() {
            return PollState::Ready("".to_string())
        }else {
            return PollState::Pending
        }
    }
}



