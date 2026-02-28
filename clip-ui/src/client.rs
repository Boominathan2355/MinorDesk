use anyhow::{Context, Result};
use tokio::net::UnixStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use shared::{Request, Response};
use directories::ProjectDirs;

pub struct Client;

impl Client {
    pub async fn send_request(request: Request) -> Result<Response> {
        let proj_dirs = ProjectDirs::from("com", "clip", "Clip")
            .context("Could not determine project directories")?;
        let runtime_dir = proj_dirs.runtime_dir()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| std::env::temp_dir());
        
        let socket_path = runtime_dir.join("clip.sock");
        let mut stream = UnixStream::connect(socket_path).await?;
        
        let request_data = serde_json::to_vec(&request)?;
        stream.write_all(&request_data).await?;
        
        // Shutdown writing to signal end of request
        stream.shutdown().await?;

        let mut response_data = Vec::new();
        stream.read_to_end(&mut response_data).await?;
        
        let response: Response = serde_json::from_slice(&response_data)?;
        Ok(response)
    }
}
