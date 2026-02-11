use crate::{
    runtime::{Waker,reactor},
    future::{Future,PollState},
};
use std::io::{ErrorKind,Read,Write};
use mio::{Interest,Token};


// function to construct GET request
fn get_request(path: &str) -> String {
    return format!("GET {path} HTTP/1.1\r\n\
Host: localhost\r\n\
Connection: close\r\n\
\r\n"
    )
}


// this is empty struct, to keep together all http related methods
pub struct Http;

impl Http {
    pub fn get(path: &'static str) -> impl Future<Output=String> {
        HttpGetFuture::new(path)
    }
}

// creating struct that implement future for http get request
// this struct will represnt a task that can paused and resume
// this struct will be future but only of Http
// this struct will manager, path , tcpstream and buffer for request
struct HttpGetFuture {
    stream : Option<mio::net::TcpStream>,
    buffer : Vec<u8>,
    path: String,
    id : usize
}

impl HttpGetFuture {
    //set inital state
    fn new(path: &'static str) -> Self {
        let id = reactor().next_id();
        Self {
            stream: Option::None,
            buffer: vec![],
            path: path.to_owned(),
            id
        }
    }

    // send GET request to server
    fn write_request(&mut self) {
        let stream = std::net::TcpStream::connect("127.0.0.1:8080").unwrap();
        stream.set_nonblocking(true).unwrap();
        let mut stream = mio::net::TcpStream::from_std(stream);
        stream.write_all(get_request(&self.path).as_bytes()).unwrap();
        self.stream = Option::Some(stream)
    }
}


impl Future for HttpGetFuture {
    type Output = String;

    fn poll(&mut self, waker: &Waker) -> PollState<Self::Output> {
        if self.stream.is_none() {
            println!("FRIST POLL - OPERATION START");
            self.write_request();
            let stream = self.stream.as_mut().unwrap();
            reactor().register(stream, Interest::READABLE, self.id);
            reactor().set_waker(waker, self.id)
        }

        let mut buf = vec![0_u8;4096];

        loop {
            match self.stream.as_mut().unwrap().read(&mut buf) {
                Result::Ok(n) => if n==0 {
                    // end has reached, reading is completed
                    let s = String::from_utf8_lossy(&self.buffer);
                    let str = s.to_string();
                    reactor().deregister(self.stream.as_mut().unwrap(),self.id);
                   break  PollState::Ready(str);

                }
                Result::Ok(n) => {
                    // has filled n no of bytes in buffer
                    self.buffer.append(&mut buf);
                    continue;
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    break PollState::Pending;
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {
                    continue;
                }
                Err(e) => panic!("{e:?}"),
            }
        }

    }
}


