import { local, providers } from "./providers";
import { summarize } from "../../lib/analysis";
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
  const [selected, selectProfile] = useState<string | null>(() =>
    localStorage.getItem("defaultProfile"),
  );
  function setSelected(id: string | null) {
    selectProfile(id);
    if (id) localStorage.setItem("defaultProfile", id);
    else localStorage.removeItem("defaultProfile");
  }
  const [provider, setProvider] = useState(providers[0]!);
  const [hours, setHours] = useState(0);
  const history = useQuery({
    queryKey: ["assistant-history", hours],
    enabled: hours > 0,
    queryFn: () =>
      desktop.history(
        new Date(Date.now() - hours * 3600000).toISOString(),
        new Date().toISOString(),
        1800,
      ),
  });
  const discovery = useMutation({ mutationFn: desktop.discoverModels });
  const models = (discovery.data?.[provider.id] ?? []).filter((m) => typeof m.id === "string");
  const remove = useMutation({
    mutationFn: desktop.deleteAiProfile,
    onSuccess: () => {
      setSelected(null);
      void client.invalidateQueries({ queryKey: ["ai-profiles"] });
      void client.invalidateQueries({ queryKey: ["bootstrap"] });
    },
  });
  const context = useMemo<AiContext>(
    () => ({
      question,
      deterministic_summary: `${state.diagnosis.title}. ${state.diagnosis.explanation}`,
      evidence: [
        `Observed UTC: ${state.snapshot.observed_at}`,
        ...(hours && history.data
          ? [
              `Last ${hours} hours, sampled at ${new Date(history.dataUpdatedAt).toISOString()}, gaps may exist`,
              ...summarize(history.data).map((pair) => pair.join(": ")),
            ]
          : []),
        `Condition: ${state.snapshot.condition}`,
        `Score: ${state.snapshot.health_score ?? "unavailable"}`,
        `Latency: ${state.snapshot.latency_ms ?? "unavailable"} ms`,
        `Jitter: ${state.snapshot.jitter_ms ?? "unavailable"} ms`,
        `Failed probe share: ${state.snapshot.packet_loss_percent ?? "unavailable"}%`,
      ],
      uncertainty: state.diagnosis.limitation,
    }),
    [question, state, hours, history.data, history.dataUpdatedAt],
  );
  const activeProfile =
    profiles.data?.find((profile) => profile.id === selected) ?? profiles.data?.[0];
  const preview = useMutation({
    mutationFn: () =>
      activeProfile
        ? desktop
            .previewAi(activeProfile, context)
            .then((packet) => ({ ...packet, context, id: activeProfile.id, hours }))
        : Promise.reject(new Error("Choose a provider profile.")),
  });
  const reviewed =
    preview.data?.id === activeProfile?.id &&
    preview.data?.context.question === question &&
    preview.data?.hours === hours
      ? preview.data
      : undefined;
  const [partial, setPartial] = useState("");
  const ask = useMutation({
    mutationFn: () =>
      reviewed
        ? desktop.askAi(reviewed.id, reviewed.context, (delta) =>
            setPartial((text) => text + delta),
          )
        : Promise.reject(new Error("Choose a provider profile.")),
  });
  const test = useMutation({
    mutationFn: (id: string) =>
      desktop.askAi(id, {
        question: "Reply with OK to confirm connectivity.",
        deterministic_summary: "Connection test only",
        evidence: [],
        uncertainty: "No network observations supplied.",
      }),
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
  const canStream = !["custom_http", "gemini_generate_content"].includes(form.watch("api_style"));
  const model = form.watch("model");
  const endpoint = form.watch("endpoint_url");
  const info = models.find((m) => m.id === model);
  const saveProfile = useMutation({
    gcTime: 0,
    mutationFn: (value: Omit<ProviderForm, "api_key">) => {
      const secret = form.getValues("api_key")?.trim();
      const id = crypto.randomUUID();
      const profile: AiProfile = {
        id,
        display_name: value.display_name,
        api_style: value.api_style,
        endpoint_url: value.endpoint_url.replace("{model}", encodeURIComponent(value.model)),
        model: value.model,
        api_key_reference: secret ? `ai:${id}:api-key` : null,
        custom_headers: [],
        request_timeout_seconds: value.request_timeout_seconds,
        maximum_output_tokens: value.maximum_output_tokens,
        temperature: value.temperature,
        streaming: canStream && value.streaming,
        enabled: true,
        custom_response_pointer: value.api_style === "custom_http" ? "/answer" : null,
      };
      return desktop.saveAiProfile(profile, secret);
    },
    onSettled: () => form.setValue("api_key", ""),
    onSuccess: (profile) => {
      form.reset();
      setProvider(providers[0]!);
      discovery.reset();
      preview.reset();
      ask.reset();
      void client.invalidateQueries({ queryKey: ["bootstrap"] });
      test.reset();
      setSelected(profile.id);
      setConfiguring(false);
      void client.invalidateQueries({ queryKey: ["ai-profiles"] });
    },
  });

  if (profiles.isPending)
    return (
      <div className="page" role="status">
        Loading providers…
      </div>
    );
  if (profiles.isError)
    return <InlineError error={profiles.error} retry={() => void profiles.refetch()} />;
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
      {(remove.isError || saveProfile.isError || preview.isError || ask.isError) && (
        <InlineError error={remove.error ?? saveProfile.error ?? preview.error ?? ask.error} />
      )}
      {configuring ? (
        <section className="surface provider-form">
          <div className="surface-heading">
            <div>
              <h2>Provider connection</h2>
              <p>
                Verify the destination before adding a key. Catalog entries do not guarantee access.
              </p>
            </div>
            <KeyRound size={17} />
          </div>
          <form
            onSubmit={form.handleSubmit((value) => {
              delete value.api_key;
              saveProfile.mutate(value);
            })}
          >
            <div className="provider-tools">
              <label className="field">
                Provider
                <select
                  className="select"
                  value={provider.name}
                  onChange={(e) => {
                    const next = providers.find((p) => p.name === e.target.value);
                    if (!next) return;
                    setProvider(next);
                    discovery.reset();
                    form.reset({
                      ...form.getValues(),
                      api_key: "",
                      display_name: next.name,
                      endpoint_url: next.endpoint,
                      api_style: next.style,
                      model: "",
                    });
                  }}
                >
                  {providers.map((p) => (
                    <option key={p.name}>{p.name}</option>
                  ))}
                </select>
              </label>
              {provider.id !== "custom" && (
                <button
                  type="button"
                  className="button"
                  disabled={discovery.isPending || (provider.id === "local" && !local(endpoint))}
                  onClick={() =>
                    discovery.mutate(
                      provider.id === "local"
                        ? new URL(
                            provider.style === "ollama" ? "/api/tags" : "/v1/models",
                            endpoint,
                          ).href
                        : "https://models.dev/api.json",
                    )
                  }
                >
                  {discovery.isPending
                    ? "Loading…"
                    : provider.id === "local"
                      ? "List local models"
                      : "Browse models.dev"}
                </button>
              )}
              <span role="status">
                {local(endpoint) ? "Loopback endpoint" : "External endpoint"}{" "}
                {discovery.isSuccess && `· ${models.length} models`}
              </span>
            </div>
            {discovery.isError && <InlineError error={discovery.error} />}
            {models.length > 0 && (
              <label className="field">
                Available identifiers
                <select
                  className="select"
                  value={model}
                  onChange={(e) => form.setValue("model", e.target.value)}
                >
                  <option value="">Choose or enter manually</option>
                  {models.map((m) => (
                    <option key={m.id}>{m.id}</option>
                  ))}
                </select>
              </label>
            )}
            {info && (
              <p className="page-subtitle">
                {info.context && `Context · ${info.context.toLocaleString()} tokens `}
                {info.reasoning && " · Reasoning "}
                {typeof info.input === "number" &&
                  typeof info.output === "number" &&
                  ` · USD per million tokens · ${info.input} in / ${info.output} out`}
              </p>
            )}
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
            {Object.keys(form.formState.errors).length > 0 && (
              <p role="alert">
                Check {Object.keys(form.formState.errors).join(", ").replaceAll("_", " ")} before
                saving.
              </p>
            )}
            {canStream && (
              <label className="provider-tools">
                <input type="checkbox" {...form.register("streaming")} />
                Stream response text as it arrives
              </label>
            )}
            <div className="provider-security">
              <LockKeyhole size={17} />
              <p>
                <strong>Secret handling</strong>The API key is sent directly to the configured
                endpoint by Rust and stored in the native OS credential store. A ChatGPT
                subscription does not include API usage.
              </p>
            </div>
            <div className="form-actions">
              <button
                className="button ghost"
                type="button"
                onClick={() => {
                  form.reset();
                  setProvider(providers[0]!);
                  discovery.reset();
                  setConfiguring(false);
                }}
              >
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
                disabled={test.isPending || ask.isPending || remove.isPending}
                title="Your selection becomes the default profile"
                aria-label="Active profile"
                value={activeProfile?.id}
                onChange={(event) => {
                  preview.reset();
                  ask.reset();
                  test.reset();
                  setSelected(event.target.value);
                }}
              >
                {profiles.data?.map((profile) => (
                  <option value={profile.id} key={profile.id}>
                    {profile.display_name}
                  </option>
                ))}
              </select>
            </div>
            <div className="compose-body">
              {activeProfile && (
                <div className="provider-tools">
                  <span>
                    {local(activeProfile.endpoint_url) ? "Loopback" : "Remote"} ·{" "}
                    {URL.canParse(activeProfile.endpoint_url)
                      ? new URL(activeProfile.endpoint_url).origin
                      : "Invalid endpoint"}
                  </span>
                  <button
                    className="button"
                    disabled={test.isPending || ask.isPending || remove.isPending}
                    onClick={() => test.mutate(activeProfile.id)}
                  >
                    {test.isPending ? "Testing…" : "Test inference · may incur cost"}
                  </button>
                  <button
                    className="button danger"
                    disabled={test.isPending || ask.isPending || remove.isPending}
                    onClick={() => {
                      if (window.confirm("Delete this profile and its stored key?")) {
                        preview.reset();
                        ask.reset();
                        remove.mutate(activeProfile.id);
                      }
                    }}
                  >
                    Delete profile
                  </button>
                </div>
              )}
              {test.isSuccess && test.variables === activeProfile?.id && (
                <p role="status">Model responded to the test. No measurements sent.</p>
              )}
              {test.isError && <InlineError error={test.error} />}
              <label className="field">
                Include evidence
                <select
                  className="select"
                  value={hours}
                  onChange={(e) => {
                    preview.reset();
                    setHours(Number(e.target.value));
                  }}
                >
                  <option value={0}>Current assessment only</option>
                  <option value={24}>Include 24-hour summary</option>
                  <option value={168}>Include 7-day summary</option>
                </select>
              </label>
              {history.isError && <InlineError error={history.error} />}
              <label className="field">
                <span>Question</span>
                <textarea
                  className="textarea"
                  value={question}
                  onChange={(event) => {
                    preview.reset();
                    setQuestion(event.target.value);
                  }}
                />
              </label>
              <div className="evidence-packet">
                <strong>Prepared local evidence</strong>
                {(reviewed?.context ?? context).evidence.map((item) => (
                  <span key={item}>{item}</span>
                ))}
              </div>
              {reviewed && (
                <div className="payload-preview">
                  <div>
                    <Eye size={15} />
                    <strong>Payload preview</strong>
                    <span>{reviewed.endpoint_origin}</span>
                  </div>
                  <pre>{JSON.stringify(reviewed.body, null, 2)}</pre>
                  <p>{reviewed.disclosure}</p>
                </div>
              )}
              <div className="assistant-actions">
                {(test.isPending || ask.isPending) && (
                  <button className="button" onClick={() => void desktop.cancelAi()}>
                    Cancel
                  </button>
                )}
                <button
                  className="button"
                  disabled={
                    preview.isPending ||
                    !question.trim() ||
                    ask.isPending ||
                    (!!hours && !history.data)
                  }
                  onClick={() => preview.mutate()}
                >
                  <Eye size={15} />
                  Preview payload
                </button>
                <button
                  className="button primary"
                  disabled={!reviewed || test.isPending || ask.isPending || remove.isPending}
                  onClick={() => {
                    setPartial("");
                    ask.mutate();
                  }}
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
            {ask.isPending ? (
              <div className="answer-copy">
                <span role="status">
                  {partial ? "Receiving interpretation…" : "Waiting for provider…"}
                </span>
                <p>{partial}</p>
              </div>
            ) : ask.data ? (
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
