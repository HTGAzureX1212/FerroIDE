//! JSON-RPC messages and LSP's `Content-Length` framing.

use std::io::{self, BufRead, Write};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A message on the wire, in either direction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Message {
    /// A call expecting a response.
    Request(Request),
    /// The answer to a [`Request`].
    Response(Response),
    /// A one-way message.
    Notification(Notification),
}

/// A request message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: i64,
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

/// A response message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub id: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ResponseError>,
}

/// The error half of a response.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseError {
    pub code: i64,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// A notification message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Notification {
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl Message {
    /// Build a request.
    pub fn request(id: i64, method: impl Into<String>, params: Option<Value>) -> Self {
        Self::Request(Request {
            id,
            method: method.into(),
            params,
        })
    }

    /// Build a notification.
    pub fn notification(method: impl Into<String>, params: Option<Value>) -> Self {
        Self::Notification(Notification {
            method: method.into(),
            params,
        })
    }
}

/// Serialize a message with its `Content-Length` header.
pub fn encode(message: &Message) -> io::Result<Vec<u8>> {
    let body = serde_json::to_vec(message)?;
    let header = format!("Content-Length: {}\r\n\r\n", body.len());

    let mut bytes = Vec::with_capacity(header.len() + body.len());
    bytes.extend_from_slice(header.as_bytes());
    bytes.extend_from_slice(&body);
    Ok(bytes)
}

/// Read one framed message.
///
/// Returns `Ok(None)` at a clean end of stream.
pub fn decode(reader: &mut impl BufRead) -> io::Result<Option<Message>> {
    let mut content_length: Option<usize> = None;

    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            break;
        }

        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("Content-Length")
        {
            content_length = value.trim().parse().ok();
        }
        // Other headers (Content-Type) are ignored.
    }

    let length = content_length.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length header")
    })?;

    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let message = serde_json::from_slice(&body).map_err(io::Error::other)?;
    Ok(Some(message))
}

/// Write one framed message.
pub fn write(writer: &mut impl Write, message: &Message) -> io::Result<()> {
    writer.write_all(&encode(message)?)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use serde_json::json;

    use super::*;

    #[test]
    fn round_trips_every_message_kind() {
        let messages = [
            Message::request(1, "initialize", Some(json!({"rootUri": "file:///tmp"}))),
            Message::notification("initialized", Some(json!({}))),
            Message::Response(Response {
                id: json!(1),
                result: Some(json!({"capabilities": {}})),
                error: None,
            }),
            Message::Response(Response {
                id: json!(2),
                result: None,
                error: Some(ResponseError {
                    code: -32601,
                    message: "unknown method".into(),
                    data: None,
                }),
            }),
        ];

        for message in messages {
            let bytes = encode(&message).expect("encode");
            let decoded = decode(&mut Cursor::new(bytes))
                .expect("decode")
                .expect("one message");
            assert_eq!(decoded, message);
        }
    }

    #[test]
    fn reads_messages_back_to_back() {
        let mut stream = Vec::new();
        write(&mut stream, &Message::notification("first", None)).expect("write");
        write(&mut stream, &Message::notification("second", None)).expect("write");

        let mut reader = Cursor::new(stream);
        let first = decode(&mut reader).expect("read").expect("message");
        let second = decode(&mut reader).expect("read").expect("message");
        assert!(matches!(first, Message::Notification(n) if n.method == "first"));
        assert!(matches!(second, Message::Notification(n) if n.method == "second"));
        assert!(decode(&mut reader).expect("eof").is_none());
    }

    #[test]
    fn tolerates_extra_headers_and_header_case() {
        let body = br#"{"method":"x"}"#;
        let raw = format!(
            "content-length: {}\r\nContent-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n{}",
            body.len(),
            String::from_utf8_lossy(body)
        );

        let message = decode(&mut Cursor::new(raw.into_bytes()))
            .expect("decode")
            .expect("message");
        assert!(matches!(message, Message::Notification(n) if n.method == "x"));
    }

    #[test]
    fn missing_content_length_is_an_error() {
        let error = decode(&mut Cursor::new(b"Content-Type: x\r\n\r\n".to_vec()))
            .expect_err("header is required");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    }
}
