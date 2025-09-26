use std::{
    cell::RefCell,
    io::{self, Write},
    net::TcpStream,
    thread::sleep,
    time::Duration,
};

use crate::message::Message;

pub mod message;

pub struct Connection {
    stream: RefCell<TcpStream>,
}

impl Connection {
    pub fn new(stream: TcpStream) -> Self {
        Self {
            stream: RefCell::new(stream),
        }
    }
    pub fn write(&self, message: Message) -> Result<usize, ConnectionError> {
        let buf = message.serialize();
        let mut backoff = 100;
        loop {
            let res = match self.stream.borrow_mut().write(&buf) {
                Ok(0) => Err(ConnectionError::Closed),
                Ok(n) => Ok(n),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                    if backoff < 6_400 {
                        sleep(Duration::from_millis(backoff));
                        backoff *= 2;
                        continue;
                    }
                    Err(ConnectionError::WriteFailure(format!(
                        "Failed to write with retries, timeout."
                    )))
                }
                Err(e) => Err(ConnectionError::WriteFailure(format!(
                    "Failed to write with error: {e}"
                ))),
            };
            return res;
        }
    }
}

pub enum ConnectionError {
    Closed,
    WriteFailure(String),
}
