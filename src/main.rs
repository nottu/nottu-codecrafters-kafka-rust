use codecrafters_kafka::{self, message::Message, Connection};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").await?;

    loop {
        let (stream, _addr) = listener.accept().await?;
        println!("accepted new connection");

        let con = Connection::new(stream);
        let request = con.read_request().await?;
        let response = Message::response(&request);
        con.write(&response).await?;
    }
}
