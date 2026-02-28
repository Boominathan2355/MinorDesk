use anyhow::{Context, Result};
use std::os::unix::net::UnixStream;
use std::io::{Read, Write};
use shared::{Request, Response};
use directories::ProjectDirs;

pub struct Client;

impl Client {
    pub async fn send_request(request: Request) -> Result<Response> {
        // Run blocking I/O on a separate thread to avoid blocking GTK main loop
        let (tx, rx) = tokio::sync::oneshot::channel();

        std::thread::spawn(move || {
            let result = Self::send_request_sync(request);
            let _ = tx.send(result);
        });

        rx.await?
    }

    fn send_request_sync(request: Request) -> Result<Response> {
        let proj_dirs = ProjectDirs::from("com", "clip", "Clip")
            .context("Could not determine project directories")?;
        let runtime_dir = proj_dirs.runtime_dir()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::env::temp_dir());

        let socket_path = runtime_dir.join("clip.sock");
        let mut stream = UnixStream::connect(socket_path)?;

        let request_data = serde_json::to_vec(&request)?;
        stream.write_all(&request_data)?;
        stream.shutdown(std::net::Shutdown::Write)?;

        let mut response_data = Vec::new();
        stream.read_to_end(&mut response_data)?;

        let response: Response = serde_json::from_slice(&response_data)?;
        Ok(response)
    }
}
