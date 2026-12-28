import type { AiProfile } from "../../types-generated/contracts";

type Provider = { name: string; id: string; endpoint: string; style: AiProfile["api_style"] };
function compatible(name: string, id: string, base: string): Provider {
  return { name, id, endpoint: base + "/chat/completions", style: "open_ai_chat_completions" };
}
export const providers: Provider[] = [
  { name: "Ollama", id: "local", endpoint: "http://localhost:11434/api/generate", style: "ollama" },
  { ...compatible("LM Studio", "local", "http://localhost:1234/v1"), style: "lm_studio" },
  compatible("LocalAI", "local", "http://localhost:8080/v1"),
  compatible("llama.cpp", "local", "http://localhost:8080/v1"),
  {
    name: "OpenAI",
    id: "openai",
    endpoint: "https://api.openai.com/v1/responses",
    style: "open_ai_responses",
  },
  {
    name: "Anthropic",
    id: "anthropic",
    endpoint: "https://api.anthropic.com/v1/messages",
    style: "anthropic_messages",
  },
  {
    name: "Google Gemini",
    id: "google",
    endpoint: "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent",
    style: "gemini_generate_content",
  },
  compatible("OpenRouter", "openrouter", "https://openrouter.ai/api/v1"),
  compatible("Groq", "groq", "https://api.groq.com/openai/v1"),
  compatible("DeepSeek", "deepseek", "https://api.deepseek.com"),
  compatible("xAI", "xai", "https://api.x.ai/v1"),
  compatible("Mistral", "mistral", "https://api.mistral.ai/v1"),
  compatible("Together AI", "togetherai", "https://api.together.xyz/v1"),
  compatible("Fireworks AI", "fireworks-ai", "https://api.fireworks.ai/inference/v1"),
  compatible("Cerebras", "cerebras", "https://api.cerebras.ai/v1"),
  compatible("Hugging Face", "huggingface", "https://router.huggingface.co/v1"),
  compatible("Custom", "custom", ""),
];
export function local(url: string) {
  try {
    return ["localhost", "127.0.0.1", "[::1]"].includes(new URL(url).hostname);
  } catch {
    return false;
  }
}
export interface Model {
  id: string;
  context?: number;
  reasoning?: boolean;
  input?: number;
  output?: number;
}
