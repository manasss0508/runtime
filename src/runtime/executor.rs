use crate::future::{Future,PollState};
use std::{
    cell::{Cell,RefCell},
    collections::HashMap,
    sync::{Arc,Mutex},
    thread::{self,Thread}
};

//waker
#[derive(Clone)]
pub struct Waker{
    thread: Thread, // handle to thread object
    id: usize, // id of task the waker associated with
    ready_queue: Arc<Mutex<Vec<usize>>>
}


impl Waker {
    pub fn wake(& self){
        let m = self.ready_queue
            .lock()
            .map(|mut q|{q.push(self.id)})
            .unwrap();

        self.thread.unpark();
    }
}

// executor core
type Task = Box<dyn Future<Output=String>>;

thread_local! {
    static CURRENT_EXECUTOR: ExecutorCore = ExecutorCore::default();
}

#[derive(Default)]
struct ExecutorCore {
    tasks: RefCell<HashMap<usize,Task>>,
    ready_queue: Arc<Mutex<Vec<usize>>>,
    next_id: Cell<usize>
}

pub fn spawn<F>(future: F) where F: Future<Output=String> + 'static {
    CURRENT_EXECUTOR.with(|e| {
        let id = e.next_id.get(); // get id for current future
        // insert current future with id in tasks "Hashmap"
        e.tasks.borrow_mut().insert(id,Box::new(future));
        //add current future id to read_queue so it means future can be polled
        e.ready_queue
            .lock()
            .map(|mut q| {q.push(id)})
            .unwrap();
        //increment id for next future
        e.next_id.set(id + 1);
    })
}

//executor
pub struct Executor;

impl Executor {
    //create executor
    pub fn new() -> Self {
        Self{}
    }

    // pop the id from last of "ready_queue"
    fn pop_ready(&self) -> Option<usize> {
        return CURRENT_EXECUTOR.with(|q|{
            q.ready_queue.lock().map(|mut q|{
                return q.pop();
            }).unwrap()
        });
    }

    // remove future from "tasks" associated with "id"
    fn get_future(&self, id: usize) -> Option<Task> {
        CURRENT_EXECUTOR.with(|q| {
            q.tasks.borrow_mut().remove(&id)
        })
    }

    // getting waker for future associated with "id"
    fn get_waker(&self, id: usize) -> Waker {
        Waker {
            id,
            thread: thread::current(),
            ready_queue: CURRENT_EXECUTOR.with(|q| q.ready_queue.clone() )
        }
    }

    //insert new future in "tasks"
    fn insert_task(&self, id:usize, task: Task) {
        CURRENT_EXECUTOR.with(| q|{
            q.tasks.borrow_mut().insert(id,task);
        })
    }

    fn task_count(&self) -> usize {
        CURRENT_EXECUTOR.with(|q| {
            q.tasks.borrow().len()
        })
    }

    // entry point to executor
    pub fn block_on<F>(&mut self, future: F)
    where F: Future<Output=String> + 'static {
        spawn(future);

        loop {
            // poping id from ready_queue
            while let Some(id) = self.pop_ready(){

                //poping & getting future associated with id
                let mut future =  match self.get_future(id) {
                    Option::Some(f) => f,
                    Option::None => continue,
                };

                // getting waker for the future
                let waker = self.get_waker(id);

                // polling the future if pending again inserting it to tasks
                match future.poll(&waker) {
                    PollState::Ready(_) => continue,
                    PollState::Pending => self.insert_task(id,future)
                }
            }

            // number of task remaining
            let task_count  = self.task_count();
            // name of current
            let name = thread::current().name().unwrap_or_default().to_string();

            // task are greater that 0, at this point remaining task are pending
            // meaning task are blocking, so we will park this thread
            // until notified for an event
            if task_count > 0 {
                println!("{name}: {task_count} pending tasks, sleep until notified");
                thread::park();
            }else {
                println!("{name}: all tasks are finished");
                break;
            }
        }
    }
}