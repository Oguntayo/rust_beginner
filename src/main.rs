use std::net::TcpListener;

fn main(){
    let listener =TcpListener::bind("127.0.0.1:3000").expect("Failed to bind to this address");

    println!("Listening on {}", listener.local_addr().unwrap());

    for stream in listener.incoming(){
        match stream {
            Ok(_) => {
                println!("New connection established!");
            }
            Err(e) => {
                println!("Error: {}",e);
            }
        }
    }
}