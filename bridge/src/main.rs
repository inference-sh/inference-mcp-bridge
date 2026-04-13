use std::env;
use std::io::{self, BufRead, Write};

fn main() {
    let api_key = env::var("INFERENCE_API_KEY").unwrap_or_default();
    if api_key.is_empty() {
        eprintln!("Error: INFERENCE_API_KEY environment variable is required.");
        eprintln!("Get your API key at https://app.inference.sh/settings/keys");
        std::process::exit(1);
    }

    let api_url =
        env::var("INFERENCE_API_URL").unwrap_or_else(|_| "https://api.inference.sh".to_string());
    let url = format!("{}/mcp/", api_url.trim_end_matches('/'));

    let stdin = io::stdin();
    let stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };

        if line.trim().is_empty() {
            continue;
        }

        let resp = ureq::post(&url)
            .set("Content-Type", "application/json")
            .set("Accept", "application/json, text/event-stream")
            .set("Authorization", &format!("Bearer {}", api_key))
            .send_string(&line);

        match resp {
            Ok(response) => {
                let content_type = response
                    .header("content-type")
                    .unwrap_or("")
                    .to_string();
                let body = response.into_string().unwrap_or_default();

                if content_type.contains("text/event-stream") {
                    for sse_line in body.lines() {
                        if let Some(data) = sse_line.strip_prefix("data: ") {
                            let mut out = stdout.lock();
                            let _ = writeln!(out, "{}", data);
                            let _ = out.flush();
                        }
                    }
                } else {
                    let mut out = stdout.lock();
                    let _ = writeln!(out, "{}", body);
                    let _ = out.flush();
                }
            }
            Err(e) => {
                eprintln!("Bridge error: {}", e);
            }
        }
    }
}
