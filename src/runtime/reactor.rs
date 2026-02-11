use crate::runtime::Waker;
use mio::{net::TcpStream, Events, Interest, Poll, Registry, Token};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread,
};

type Wakers = Arc<Mutex<HashMap<usize, Waker>>>;
static REACTOR: OnceLock<Reactor> = OnceLock::new();

pub fn reactor() -> &'static Reactor {
    REACTOR.get().expect("Called outside and runtime context")
}

pub struct Reactor {
    wakers: Wakers,// hashmap of waker, future -> waker
    registry: Registry,//registry handle to register interest on poll
    next_id: AtomicUsize, 
}

impl Reactor {
    // register interest in poll using registery handle
    pub fn register(&self,
                    stream: &mut TcpStream,
                    interest: Interest,
                    id: usize){
        self.registry.register(stream,Token(id),interest).unwrap()
    }

    // set waker for fututer in wakers hashmap
    pub fn set_waker(&self, waker: &Waker, id: usize) {
        let _ = self.wakers
            .lock()
            .map(|mut w| {
            w.insert(id,waker.clone()).is_none()
        });
    }

    // deregister interest in poll using registery handle
    pub fn deregister(&self, stream: &mut TcpStream, id: usize) {
        let _ = self.wakers.lock().map(|mut w| w.remove(&id)).unwrap();
        self.registry.deregister(stream).unwrap()
    }

    pub fn next_id(&self) -> usize {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    pub fn start() {
        let wakers = Arc::new(Mutex::new(HashMap::new()));
        let poll = Poll::new().unwrap();
        let registry = poll.registry().try_clone().unwrap();
        let next_id = AtomicUsize::new(1);
        let reactor = Reactor{
            wakers: wakers.clone(),
            registry: registry,
            next_id,
        };
        let m = REACTOR.set(reactor).ok().expect("Reactor already Running");

        thread::spawn(move || event_loop(poll,wakers));
    }
}

fn event_loop(mut poll: Poll, wakers: Wakers) {
    let mut events = Events::with_capacity(100);
    loop {
        poll.poll(&mut events, Option::None).unwrap();
        for e in events.iter() {
            let Token(id) = e.token();

            let wakers = wakers.lock().unwrap();

            if let Option::Some(waker)= wakers.get(&id) {
                waker.wake();
            }
        }
    }
}