use std::net::TcpStream;

fn main() {
    println!("RustRecon - Network Reconnaissance Tool");

    let target = "192.168.1.1:80";

    match TcpStream::connect(target) {
        Ok(_) => println!("Connection successful!"),
        Err(error) => println!("Connection failed: {}", error),
    }
}
