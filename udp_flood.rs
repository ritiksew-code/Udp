use std::net::UdpSocket;
use std::time::{Duration, Instant};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Usage: {} <IP> <PORT> <DURATION_IN_SECONDS>", args[0]);
        std::process::exit(1);
    }

    let target_ip = &args[1];
    let target_port: u16 = args[2].parse().expect("Invalid port number");
    let duration_secs: u64 = args[3].parse().expect("Invalid duration");

    let socket = UdpSocket::bind("0.0.0.0:0").expect("Failed to bind socket");
    let addr = format!("{}:{}", target_ip, target_port);

    let packet = [0u8; 1024]; // 1024 bytes packet

    let end_time = Instant::now() + Duration::new(duration_secs, 0);
    let mut sent_packets = 0;

    while Instant::now() < end_time {
        match socket.send_to(&packet, &addr) {
            Ok(_) => sent_packets += 1,
            Err(e) => eprintln!("Failed to send packet: {}", e),
        }
    }

    println!("Sent {} UDP packets to {}", sent_packets, addr);
}
