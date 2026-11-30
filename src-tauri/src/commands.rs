use shared::{PingRequest, PingResponse};

#[tauri::command]
pub fn ping(request: PingRequest) -> PingResponse {
    let PingRequest { message } = request;
    PingResponse {
        reply: format!("pong : {message}"),
        backend_version: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_echoes_message_with_backend_version() {
        let response = ping(PingRequest {
            message: "bonjour".to_owned(),
        });

        assert_eq!(response.reply, "pong : bonjour");
        assert_eq!(response.backend_version, env!("CARGO_PKG_VERSION"));
    }
}
