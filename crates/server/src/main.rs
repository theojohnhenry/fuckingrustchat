use protocol::Message;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

enum ConnectionState {
    AwaitingJoin,
    Joined { name: String },
}

///main should:
///start the async runtime
///bind a listening socket
///accept incoming connections
///spawn a handler per connection
///main should not:
///parse messages
///track join state
///enforce protocol rules
#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:9000").await.unwrap();
    println!("listening on 127.0.0.1:9000");
    loop {
        let (socket, addr) = listener.accept().await.unwrap();
        println!("accepted connection from {addr}");

        tokio::spawn(handle_connection(socket));
    }
}
async fn handle_connection(socket: TcpStream) {
    // create state as awaiting
    // read one line from socket
    // decode into T<message>
    // match it:
    //     -awaiting join + join = accept
    //     -awaiting join + chat = log + return
    // end handler (and log?)
    println!("handler started");
    let (read_half, mut write_half) = socket.into_split();
    let mut reader = BufReader::new(read_half);

    let mut state = ConnectionState::AwaitingJoin;

    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).await.unwrap();
        println!("read {n} bytes");

        // listener reads 0 if tcp connection disconected
        if n == 0 {
            println!("client dc'ed");
            return;
        };

        //decodes read line into Message format
        let msg = match Message::decode_line(&line) {
            Ok(m) => m,
            Err(_) => {
                println!("decode error; disconnecting");
                return;
            }
        };

        //matches state msg combinations and performs action accordingly
        match (state, msg) {
            (ConnectionState::AwaitingJoin, Message::Join { name }) => {
                println!("joined as {name}");
                write_half
                    .write_all(b"connect successfull\n")
                    .await
                    .unwrap();
                state = ConnectionState::Joined { name };
            }
            (ConnectionState::AwaitingJoin, Message::Chat { .. }) => {
                println!("protocol error: CHAT b4 JOIN, disconnecting");
                write_half
                    .write_all(b"ERR must be JOIN first\n")
                    .await
                    .unwrap();
                return;
            }
            (ConnectionState::Joined { .. }, Message::Join { .. }) => {
                println!("protocol error: JOIN after JOIN, disconnecting bye bye mfkr");
                write_half
                    .write_all(b"ERROr mfka cant join twice\n")
                    .await
                    .unwrap();
                return;
            }
            (ConnectionState::Joined { name }, Message::Chat { text }) => {
                println!("[{name}]: {text}");
                state = ConnectionState::Joined { name }; // lite iffy. borde kunna använda en ref här
            }
        }
    }
}
