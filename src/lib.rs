use std::{cell::RefCell, fmt, io::ErrorKind, time::Duration};

use bytes::BytesMut;
use tokio::{
    self,
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::sleep,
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
    pub async fn write(&self, message: &Message) -> Result<usize, ConnectionError> {
        let buf = message.as_bytes();
        let mut backoff = 100;
        loop {
            let res = match self.stream.borrow_mut().write(&buf).await {
                Ok(0) => Err(ConnectionError::Closed),
                Ok(n) => Ok(n),
                Err(e) if e.kind() == ErrorKind::Interrupted => {
                    if backoff < 6_400 {
                        sleep(Duration::from_millis(backoff)).await;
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
    pub async fn read_request(&self) -> Result<Message, ConnectionError> {
        let mut buf = BytesMut::with_capacity(1024);

        // TODO: Handle read errors properly
        let Ok(_bytes_read) = self.stream.borrow_mut().read_buf(&mut buf).await else {
            return Err(ConnectionError::ReadFailure);
        };

        let request = Message::request_from_bytes(&mut buf.freeze());
        Ok(request)
    }
}

#[derive(Debug)]
pub enum ConnectionError {
    Closed,
    WriteFailure(String),
    ReadFailure,
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectionError::Closed => write!(f, "connection closed"),
            ConnectionError::WriteFailure(msg) => write!(f, "failed to write: {}", msg),
            ConnectionError::ReadFailure => write!(f, "failed to read from connection"),
        }
    }
}

impl From<ConnectionError> for anyhow::Error {
    fn from(value: ConnectionError) -> Self {
        anyhow::anyhow!("{}", value)
    }
}
