use std::{io::{BufRead, BufReader, Read}, net::*, thread};




fn main() {
    println!("Hello, world!");
    

    let open_server = thread::spawn(|| {
        open_server();
    });

    // let tx_server = thread::spawn(|| { });
    
    while (!open_server.is_finished()){

    }
    let _ = open_server.join();
  
 }



fn open_server(){
   let mut host = TcpListener::bind("192.168.8.159:2554");
   host = match host {
        Ok(host) => {
            println!("Started at {:?}", host.local_addr());
            Ok(host)
        },
        Err(host) => {
            println!("Error occured, : {:?}", host);
            Err(host)
        },
   };

   for stream in host.unwrap().incoming(){
    match stream{
        Ok(tcp_stream) => accept_connections(tcp_stream),
        Err(err_stream) => {
            println!("Error occured: {:?}", err_stream)
        },
    }
    

   }
}

fn accept_connections (mut stream: TcpStream) {
   let mut rx_buff = [0u16;1024];

    println!("reading stream!");
    println!("User connected from: {:?}", stream.peer_addr());
}