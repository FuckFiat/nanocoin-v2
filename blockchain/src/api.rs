use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};
use serde_json;

pub struct ApiServer {
    port: u16,
}

impl ApiServer {
    pub fn new(port: u16) -> Self {
        ApiServer { port }
    }
    
    pub fn start(&self) {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", self.port)).unwrap();
        println!("🌐 API Server listening on port {}", self.port);
        
        for stream in listener.incoming() {
            match stream {
                Ok(mut stream) => {
                    self.handle_request(&mut stream);
                }
                Err(e) => {
                    eprintln!("Connection failed: {}", e);
                }
            }
        }
    }
    
    fn handle_request(&self, stream: &mut TcpStream) {
        let mut buffer = [0; 1024];
        if let Ok(n) = stream.read(&mut buffer) {
            let request = String::from_utf8_lossy(&buffer[..n]);
            
            let response = if request.contains("GET /status") {
                r#"{"version":"2.0.0","status":"running","height":0}"#
            } else if request.contains("GET /blocks") {
                r#"[]"#
            } else {
                r#"{"error":"Not found"}"#
            };
            
            let http_response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                response.len(),
                response
            );
            
            let _ = stream.write_all(http_response.as_bytes());
        }
    }
}
