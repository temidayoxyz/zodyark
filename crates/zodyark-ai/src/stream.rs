//! Incremental SSE and Ollama NDJSON decoding. Never treat EOF as completion.
use super::{AiError, ApiStyle};
use serde_json::Value;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Decoder {
    buffer: Vec<u8>,
    text: String,
    complete: bool,
}

fn invalid() -> AiError {
    AiError::MalformedResponse("Invalid or interrupted model stream".into())
}

impl Decoder {
    fn feed(&mut self, bytes: &[u8], style: ApiStyle) -> Result<(), AiError> {
        self.buffer.extend_from_slice(bytes);
        let mut consumed = 0;
        for line in self.buffer.split_inclusive(|b| *b == b'\n') {
            if !line.ends_with(b"\n") {
                break;
            }
            consumed += line.len();
            let line = std::str::from_utf8(line).map_err(|_| invalid())?.trim();
            if line.is_empty() || self.complete {
                continue;
            }
            let data = if style == ApiStyle::Ollama {
                line
            } else if let Some(value) = line.strip_prefix("data:") {
                value.trim()
            } else {
                continue;
            };
            if data == "[DONE]" {
                self.complete = true;
                continue;
            }
            let v: Value = serde_json::from_str(data).map_err(|_| invalid())?;
            if v.get("error").is_some() {
                return Err(invalid());
            }
            let kind = v["type"].as_str().unwrap_or_default();
            let delta = match style {
                ApiStyle::Ollama => {
                    self.complete = v["done"] == true;
                    v["response"].as_str()
                }
                ApiStyle::OpenAiResponses => {
                    self.complete = kind == "response.completed";
                    if matches!(kind, "response.failed" | "response.incomplete" | "error") {
                        return Err(invalid());
                    }
                    (kind == "response.output_text.delta")
                        .then(|| v["delta"].as_str())
                        .flatten()
                }
                ApiStyle::AnthropicMessages => {
                    self.complete = kind == "message_stop";
                    v["delta"]["text"].as_str()
                }
                ApiStyle::OpenAiChatCompletions | ApiStyle::LmStudio => {
                    v["choices"][0]["delta"]["content"].as_str()
                }
                _ => return Err(invalid()),
            };
            if let Some(text) = delta {
                self.text.push_str(text);
            }
        }
        self.buffer.drain(..consumed);
        Ok(())
    }
}

pub(super) async fn read(
    mut response: reqwest::Response,
    style: ApiStyle,
    mut publish: impl FnMut(&str),
) -> Result<String, AiError> {
    let mut decoder = Decoder::default();
    let mut remaining = 2_097_152_usize;
    let mut sent = 0;
    let mut last = Instant::now();
    while let Some(chunk) = response.chunk().await.map_err(|e| {
        if e.is_timeout() {
            AiError::Timeout
        } else {
            invalid()
        }
    })? {
        remaining = remaining.checked_sub(chunk.len()).ok_or_else(invalid)?;
        decoder.feed(&chunk, style)?;
        if decoder.text.len() > sent && (sent == 0 || last.elapsed() >= Duration::from_millis(40)) {
            publish(&decoder.text[sent..]);
            sent = decoder.text.len();
            last = Instant::now();
        }
        if decoder.complete {
            break;
        }
    }
    decoder.feed(b"\n", style)?;
    if !decoder.complete || decoder.text.trim().is_empty() {
        return Err(invalid());
    }
    if sent < decoder.text.len() {
        publish(&decoder.text[sent..]);
    }
    Ok(decoder.text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_frames_and_unicode() -> Result<(), AiError> {
        for (style, data) in [
            (ApiStyle::Ollama, "{\"response\":\"✓\",\"done\":true}\n"),
            (
                ApiStyle::OpenAiChatCompletions,
                "data: {\"choices\":[{\"delta\":{\"content\":\"✓\"}}]}\r\n\r\ndata: [DONE]\n",
            ),
            (
                ApiStyle::AnthropicMessages,
                "event: content_block_delta\ndata: {\"delta\":{\"text\":\"✓\"}}\ndata: {\"type\":\"message_stop\"}\n",
            ),
            (
                ApiStyle::OpenAiResponses,
                "data: {\"type\":\"response.output_text.delta\",\"delta\":\"✓\"}\ndata: {\"type\":\"response.completed\"}\n",
            ),
        ] {
            for width in 1..=data.len() {
                let mut d = Decoder::default();
                for bytes in data.as_bytes().chunks(width) {
                    d.feed(bytes, style)?;
                }
                assert!(d.complete);
                assert_eq!(d.text, "✓");
            }
        }
        Ok(())
    }
}
