#![allow(unused_imports)]
use std::net::TcpListener;

use codecrafters_kafka::{message::Message, *};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:9092").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("accepted new connection");
                let con = Connection::new(stream);
                let _ = con.write(Message::new());
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
