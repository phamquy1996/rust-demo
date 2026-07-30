use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    if let Ok(_) = stream.read(&mut buffer) {
        let request = String::from_utf8_lossy(&buffer[..]);
        
        let (status_line, content_type, response_body) = if request.starts_with("GET /api/hello") {
            (
                "HTTP/1.1 200 OK",
                "application/json",
                r#"{"status":"success","message":"Chào mừng PhamDucQuy đến với Rust Backend!","engine":"Rust 1.97","port":8087}"#.to_string(),
            )
        } else if request.starts_with("GET /api/health") {
            (
                "HTTP/1.1 200 OK",
                "application/json",
                r#"{"status":"UP","engine":"Rust 1.97"}"#.to_string(),
            )
        } else {
            let html = r#"
            <!DOCTYPE html>
            <html lang="vi">
            <head>
                <meta charset="UTF-8">
                <meta name="viewport" content="width=device-width, initial-scale=1.0">
                <title>Rust Web Server (Port 8087)</title>
                <style>
                    body {
                        font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
                        background: linear-gradient(135deg, #0f172a 0%, #451a03 100%);
                        color: #f8fafc;
                        min-height: 100vh;
                        display: flex;
                        align-items: center;
                        justify-content: center;
                        margin: 0;
                    }
                    .card {
                        background: rgba(69, 26, 3, 0.7);
                        backdrop-filter: blur(12px);
                        border: 1px solid rgba(255, 255, 255, 0.1);
                        border-radius: 16px;
                        padding: 40px;
                        max-width: 520px;
                        text-align: center;
                        box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5);
                    }
                    .badge {
                        background: #f97316;
                        color: #ffffff;
                        font-weight: bold;
                        padding: 6px 16px;
                        border-radius: 20px;
                        font-size: 14px;
                        display: inline-block;
                        margin-bottom: 20px;
                    }
                    h1 { font-size: 28px; margin-bottom: 12px; }
                    p { color: #cbd5e1; font-size: 16px; line-height: 1.6; }
                    .btn {
                        display: inline-block;
                        margin-top: 20px;
                        padding: 12px 24px;
                        background: #f97316;
                        color: #ffffff;
                        font-weight: 700;
                        border-radius: 8px;
                        text-decoration: none;
                        transition: transform 0.2s;
                    }
                    .btn:hover { transform: translateY(-2px); }
                </style>
            </head>
            <body>
                <div class="card">
                    <div class="badge">🦀 Rust High-Performance Server</div>
                    <h1>Ứng dụng Rust đang chạy trên cổng 8087! 🚀</h1>
                    <p>Server Rust an toàn bộ nhớ & siêu tốc độ đang lắng nghe tại cổng 8087.</p>
                    <a href="/api/hello?name=PhamDucQuy" class="btn">Thử nghiệm API JSON</a>
                </div>
            </body>
            </html>
            "#;
            ("HTTP/1.1 200 OK", "text/html; charset=utf-8", html.to_string())
        };

        let response = format!(
            "{}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status_line,
            content_type,
            response_body.len(),
            response_body
        );

        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    }
}

fn main() {
    let addr = "127.0.0.1:8087";
    let listener = TcpListener::bind(addr).expect("Không thể khởi tạo TcpListener");
    println!("🚀 Rust Server đang khởi chạy tại http://{}", addr);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(|| {
                    handle_client(stream);
                });
            }
            Err(e) => {
                eprintln!("❌ Lỗi kết nối: {}", e);
            }
        }
    }
}
