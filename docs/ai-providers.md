# AI provider configuration

AI is optional and never required for diagnosis. Configure a provider from Assistant, inspect the payload preview, and submit only when you want an additional explanation.

- OpenAI: HTTPS endpoint, model, API key stored in the OS vault.
- Anthropic: HTTPS endpoint, model, API key stored in the OS vault.
- Gemini: HTTPS endpoint, model, API key stored in the OS vault.
- Ollama: defaults to a loopback HTTP endpoint and requires no key unless the local server is configured otherwise.
- LM Studio: defaults to a loopback OpenAI-compatible endpoint.
- Custom: OpenAI-compatible JSON endpoint; HTTPS externally, HTTP only on loopback.

Requests have timeouts, response-size limits, cancellation tokens, normalized response parsing, and structured errors. Zodyark does not verify provider privacy promises; consult the provider's policy before sending network history.
