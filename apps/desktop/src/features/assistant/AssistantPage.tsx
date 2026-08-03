import { zodResolver } from "@hookform/resolvers/zod";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { Bot, Check, Eye, KeyRound, LockKeyhole, Plus, Send, ShieldAlert } from "lucide-react";
import { useMemo, useState } from "react";
import { useForm } from "react-hook-form";
import { z } from "zod";
import { EmptyState } from "../../components/EmptyState";
import { InlineError } from "../../components/InlineError";
import { desktop } from "../../lib/desktop";
import type { AiContext, AiProfile, BootstrapState } from "../../types-generated/contracts";

const schema = z.object({
  display_name: z.string().min(2, "Enter a profile name."),
  api_style: z.enum([
    "open_ai_responses",
    "open_ai_chat_completions",
    "ollama",
    "lm_studio",
    "anthropic_messages",
    "gemini_generate_content",
    "custom_http",
  ]),
  endpoint_url: z.string().url("Enter a complete endpoint URL."),
  model: z.string().min(1, "Enter the model identifier supplied by the provider."),
  api_key: z.string().optional(),
  request_timeout_seconds: z.coerce.number().int().min(1).max(600),
  maximum_output_tokens: z.coerce.number().int().min(1).max(65536),
  temperature: z.coerce.number().min(0).max(2),
  streaming: z.boolean(),
});
type ProviderInput = z.input<typeof schema>;
type ProviderForm = z.output<typeof schema>;

export function AssistantPage({ state }: { state: BootstrapState }) {
  const client = useQueryClient();
  const profiles = useQuery({ queryKey: ["ai-profiles"], queryFn: desktop.aiProfiles });
  const [configuring, setConfiguring] = useState(false);
  const [question, setQuestion] = useState("Explain what is affecting my connection right now.");
  const [selected, setSelected] = useState<string | null>(null);
  const context = useMemo<AiContext>(
    () => ({
      question,
      deterministic_summary: `${state.diagnosis.title}. ${state.diagnosis.explanation}`,
      evidence: [
        `Condition: ${state.snapshot.condition}`,
        `Score: ${state.snapshot.health_score ?? "unavailable"}`,
        `Latency: ${state.snapshot.latency_ms ?? "unavailable"} ms`,
        `Jitter: ${state.snapshot.jitter_ms ?? "unavailable"} ms`,
        `Packet loss: ${state.snapshot.packet_loss_percent ?? "unavailable"}%`,
      ],
      uncertainty: state.diagnosis.limitation,
    }),
    [question, state],
  );
  const activeProfile =
    profiles.data?.find((profile) => profile.id === selected) ?? profiles.data?.[0];
  const preview = useMutation({
    mutationFn: () =>
      activeProfile
        ? desktop.previewAi(activeProfile, context)
        : Promise.reject(new Error("Choose a provider profile.")),
  });
  const ask = useMutation({
    mutationFn: () =>
      activeProfile
        ? desktop.askAi(activeProfile.id, context)
        : Promise.reject(new Error("Choose a provider profile.")),
  });
  const form = useForm<ProviderInput, unknown, ProviderForm>({
    resolver: zodResolver(schema),
    defaultValues: {
      display_name: "Local model",
      api_style: "ollama",
      endpoint_url: "http://localhost:11434/api/generate",
      model: "",
      api_key: "",
      request_timeout_seconds: 60,
      maximum_output_tokens: 700,
      temperature: 0.2,
      streaming: false,
    },
  });
  const saveProfile = useMutation({
    mutationFn: (value: ProviderForm) => {
      const id = crypto.randomUUID();
      const profile: AiProfile = {
        id,
        display_name: value.display_name,
        api_style: value.api_style,
        endpoint_url: value.endpoint_url,
        model: value.model,
        api_key_reference: value.api_key ? `ai:${id}:api-key` : null,
        custom_headers: [],
        request_timeout_seconds: value.request_timeout_seconds,
        maximum_output_tokens: value.maximum_output_tokens,
        temperature: value.temperature,
        streaming: value.streaming,
        enabled: true,
        custom_response_pointer: value.api_style === "custom_http" ? "/answer" : null,
      };
      return desktop.saveAiProfile(profile, value.api_key);
    },
    onSuccess: (profile) => {
      setSelected(profile.id);
      setConfiguring(false);
      void client.invalidateQueries({ queryKey: ["ai-profiles"] });
    },
  });

  if (!configuring && profiles.data?.length === 0)
    return (
      <div className="page assistant-page">
        <header className="page-header">
          <div>
            <h1 className="page-title">Assistant</h1>
            <p className="page-subtitle">
              Optional explanation using a provider you choose and pay for.
            </p>
          </div>
        </header>
        <section className="surface assistant-empty">
          <EmptyState icon={Bot} title="AI is off—and Zodyark is fully useful">
            Measurements, health scores, diagnoses, activity fit, and Internet Weather remain
            deterministic and local. Configure a model only if you want an additional plain-language
            explanation.
            <button className="button primary" onClick={() => setConfiguring(true)}>
              <Plus size={15} />
              Configure a provider
            </button>
          </EmptyState>
          <div className="assistant-truths">
            <span>
              <Check size={13} />
              Disabled by default
            </span>
            <span>
              <Check size={13} />
              Payload preview before sending
            </span>
            <span>
              <Check size={13} />
              Keys stay in the OS credential store
            </span>
            <span>
              <Check size={13} />
              AI never changes measurements
            </span>
          </div>
        </section>
      </div>
    );

  return (
    <div className="page assistant-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Assistant</h1>
          <p className="page-subtitle">
            Optional provider explanation. Deterministic evidence remains authoritative.
          </p>
        </div>
        {!configuring && (
          <button className="button" onClick={() => setConfiguring(true)}>
            <Plus size={15} />
            Add provider
          </button>
        )}
      </header>
      {(profiles.isError || saveProfile.isError || preview.isError || ask.isError) && (
        <InlineError error={profiles.error ?? saveProfile.error ?? preview.error ?? ask.error} />
      )}
      {configuring ? (
        <section className="surface provider-form">
          <div className="surface-heading">
            <div>
              <h2>Provider connection</h2>
              <p>No model name or endpoint is assumed</p>
            </div>
            <KeyRound size={17} />
          </div>
          <form onSubmit={form.handleSubmit((value) => saveProfile.mutate(value))}>
            <div className="form-grid two">
              <label className="field">
                <span>Profile name</span>
                <input className="input" {...form.register("display_name")} />
                <em className="field-error">{form.formState.errors.display_name?.message}</em>
              </label>
              <label className="field">
                <span>API style</span>
                <select className="select" {...form.register("api_style")}>
                  <option value="open_ai_responses">OpenAI-compatible Responses</option>
                  <option value="open_ai_chat_completions">
                    OpenAI-compatible Chat Completions
                  </option>
                  <option value="ollama">Ollama / local compatible</option>
                  <option value="lm_studio">LM Studio</option>
                  <option value="anthropic_messages">Anthropic Messages</option>
                  <option value="gemini_generate_content">Gemini generate-content</option>
                  <option value="custom_http">Advanced custom HTTP</option>
                </select>
              </label>
              <label className="field">
                <span>Endpoint URL</span>
                <input className="input" {...form.register("endpoint_url")} />
                <em className="field-error">{form.formState.errors.endpoint_url?.message}</em>
              </label>
              <label className="field">
                <span>Model identifier</span>
                <input
                  className="input"
                  placeholder="Supplied by your provider"
                  {...form.register("model")}
                />
                <em className="field-error">{form.formState.errors.model?.message}</em>
              </label>
              <label className="field">
                <span>
                  API key <small>(not needed for local models)</small>
                </span>
                <input
                  className="input"
                  type="password"
                  autoComplete="new-password"
                  {...form.register("api_key")}
                />
              </label>
              <label className="field">
                <span>Timeout</span>
                <input
                  className="input"
                  type="number"
                  {...form.register("request_timeout_seconds")}
                />
              </label>
              <label className="field">
                <span>Maximum output tokens</span>
                <input
                  className="input"
                  type="number"
                  {...form.register("maximum_output_tokens")}
                />
              </label>
              <label className="field">
                <span>Temperature</span>
                <input
                  className="input"
                  type="number"
                  step="0.1"
                  {...form.register("temperature")}
                />
              </label>
            </div>
            <div className="provider-security">
              <LockKeyhole size={17} />
              <p>
                <strong>Secret handling</strong>The API key is sent directly to the configured
                endpoint by Rust and stored in the native OS credential store. A ChatGPT
                subscription does not include API usage.
              </p>
            </div>
            <div className="form-actions">
              <button className="button ghost" type="button" onClick={() => setConfiguring(false)}>
                Cancel
              </button>
              <button className="button primary" type="submit" disabled={saveProfile.isPending}>
                {saveProfile.isPending ? "Saving…" : "Save provider"}
              </button>
            </div>
          </form>
        </section>
      ) : (
        <div className="assistant-workspace">
          <section className="surface assistant-compose">
            <div className="surface-heading">
              <div>
                <h2>Ask about current evidence</h2>
                <p>
                  {activeProfile?.display_name} · {activeProfile?.model}
                </p>
              </div>
              <select
                className="select compact-select"
                value={activeProfile?.id}
                onChange={(event) => setSelected(event.target.value)}
              >
                {profiles.data?.map((profile) => (
                  <option value={profile.id} key={profile.id}>
                    {profile.display_name}
                  </option>
                ))}
              </select>
            </div>
            <div className="compose-body">
              <label className="field">
                <span>Question</span>
                <textarea
                  className="textarea"
                  value={question}
                  onChange={(event) => setQuestion(event.target.value)}
                />
              </label>
              <div className="evidence-packet">
                <strong>Prepared local evidence</strong>
                {context.evidence.map((item) => (
                  <span key={item}>{item}</span>
                ))}
              </div>
              {preview.data && (
                <div className="payload-preview">
                  <div>
                    <Eye size={15} />
                    <strong>Payload preview</strong>
                    <span>{preview.data.endpoint_origin}</span>
                  </div>
                  <pre>{JSON.stringify(preview.data.body, null, 2)}</pre>
                  <p>{preview.data.disclosure}</p>
                </div>
              )}
              <div className="assistant-actions">
                <button className="button" onClick={() => preview.mutate()}>
                  <Eye size={15} />
                  Preview payload
                </button>
                <button
                  className="button primary"
                  disabled={!preview.data || ask.isPending}
                  onClick={() => ask.mutate()}
                >
                  <Send size={15} />
                  {ask.isPending ? "Waiting…" : "Send to provider"}
                </button>
              </div>
            </div>
          </section>
          <section className="surface assistant-answer">
            <div className="surface-heading">
              <div>
                <h2>Explanation</h2>
                <p>Provider text is never treated as measurement</p>
              </div>
              <ShieldAlert size={17} />
            </div>
            {ask.data ? (
              <div className="answer-copy">
                <span>
                  Generated by {ask.data.provider_name} · {ask.data.model}
                </span>
                <p>{ask.data.text}</p>
                <aside>
                  AI output may be wrong. Zodyark’s displayed metrics, diagnosis rules, and forecast
                  probabilities remain authoritative.
                </aside>
              </div>
            ) : (
              <div className="answer-empty">
                <Bot size={25} />
                <strong>No provider response yet</strong>
                <p>
                  Preview the exact payload, then choose Send. External calls never happen
                  automatically.
                </p>
              </div>
            )}
          </section>
        </div>
      )}
    </div>
  );
}
