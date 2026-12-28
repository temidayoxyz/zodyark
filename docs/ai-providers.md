# Assistant connections in 2.0

A profile pairs one endpoint and model with a protocol, timeout, temperature and output limit. Create another profile to switch models. Select it to make it the default. The webview saves the selected UUID. The native vault stores the key. Deleting a profile requests removal of its key before removing the database row.

| Protocol | Presets | Authentication |
|---|---|---|
| Responses | OpenAI | Bearer |
| Messages | Anthropic | x-api-key and anthropic-version |
| generateContent | Google Gemini | x-goog-api-key |
| Generate | Ollama | Normally none |
| Chat Completions | LM Studio, LocalAI, llama.cpp, OpenRouter, Groq, DeepSeek, xAI, Mistral, Together AI, Fireworks AI, Cerebras, Hugging Face and custom compatible servers | Bearer if provided |
| Custom HTTP | Custom JSON endpoint | Optional bearer, response text at /answer |

Use a full POST URL. Keep Gemini's `{model}` placeholder until saving. No query parameters, URL credentials or redirects are allowed. Use HTTPS except on localhost, 127.0.0.1 or IPv6 loopback. A loopback proxy could still forward requests elsewhere.

**Browse models.dev** retrieves the public [catalog](https://models.dev/api.json) maintained at [anomalyco/models.dev](https://github.com/anomalyco/models.dev). It sends no key or local observations. Context windows, reasoning flags and listed currency rates are informational. They cannot verify account access or calculate a bill. Select text generation models compatible with the chosen protocol and parameters. Local discovery reads [Ollama tags](https://docs.ollama.com/api/tags) or the server's [OpenAI-style list](https://platform.openai.com/docs/api-reference/models/list) without authentication. Enter IDs manually for protected lists.

**Test inference** sends a fixed connectivity prompt to the saved endpoint. It can incur charges. A successful response verifies one request. The normal Send action requires a preview. A new question, range or provider requires another preview. Evidence stays fixed across live updates. Cancellation stops waiting and reading locally. It cannot recall data or guarantee the provider stops billing.

Requests are single-turn JSON with a two MiB response limit. For new Ollama, Messages, Responses and Chat Completions profiles, enable streaming if the endpoint supports it. The app reads newline-delimited JSON or server-sent events and treats a missing completion marker as an interrupted answer. Gemini generateContent and custom HTTP remain buffered. Cancellation stops the local request. Provider billing can continue. Multi-turn memory, token metering and automatic remediation are unavailable. Rust enforces one active inference. Providers may reject unsupported temperature or token fields. On rate limits wait before retrying. On missing access check the model and key. Do not paste credentials into the endpoint, model ID, name or question.
