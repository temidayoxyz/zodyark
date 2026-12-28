import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { desktop } from "../../lib/desktop";
import { AssistantPage } from "./AssistantPage";
import { local, providers } from "./providers";
import type { AiProfile, BootstrapState } from "../../types-generated/contracts";
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});
it("opens provider setup without browser storage", async () => {
  vi.stubGlobal("localStorage", undefined);
  vi.spyOn(desktop, "aiProfiles").mockResolvedValue([]);
  render(
    <QueryClientProvider client={new QueryClient()}>
      <AssistantPage state={await desktop.bootstrap()} />
    </QueryClientProvider>,
  );
  fireEvent.click(await screen.findByText("Configure a provider"));
  expect(await screen.findByText("List local models")).toBeVisible();
});
it("keeps remote presets on TLS and restricts local classification", () => {
  for (const p of providers.filter((p) => p.id !== "custom"))
    expect(local(p.endpoint) ? p.id : new URL(p.endpoint).protocol).toBe(
      p.id === "local" ? "local" : "https:",
    );
  expect(local("https://localhost.example.com")).toBe(false);
});
it("sends the reviewed evidence after a live update and invalidates on edit", async () => {
  const client = new QueryClient();
  const state = await desktop.bootstrap();
  const profile = {
    id: "1",
    display_name: "Example",
    model: "example",
    endpoint_url: "http://localhost:11434/api/generate",
    api_style: "ollama",
  } as AiProfile;
  vi.spyOn(desktop, "aiProfiles").mockResolvedValue([profile]);
  const preview = vi.spyOn(desktop, "previewAi").mockResolvedValue({
    api_style: "ollama",
    endpoint_origin: "http://localhost:11434",
    body: {},
    disclosure: "test",
  });
  const ask = vi.spyOn(desktop, "askAi").mockResolvedValue({
    created_at: "",
    text: "Example interpretation",
    authoritative: false,
    provider_name: "Example",
    model: "example",
  });
  const view = (data: BootstrapState) => (
    <QueryClientProvider client={client}>
      <AssistantPage state={data} />
    </QueryClientProvider>
  );
  const page = render(view(state));
  fireEvent.click(await screen.findByText("Preview payload"));
  await screen.findByText("Payload preview");
  page.rerender(view({ ...state, snapshot: { ...state.snapshot, latency_ms: 9876 } }));
  fireEvent.click(screen.getByText("Send to provider"));
  await waitFor(() =>
    expect(ask).toHaveBeenCalledWith("1", preview.mock.calls[0]?.[1], expect.any(Function)),
  );
  fireEvent.change(screen.getByRole("textbox"), { target: { value: "Different question" } });
  expect(screen.getByText("Send to provider")).toBeDisabled();
  expect(screen.queryByText("Payload preview")).toBeNull();
});

it("tests connectivity without including telemetry", async () => {
  const profile = {
    id: "test",
    display_name: "Test",
    model: "local",
    endpoint_url: "http://localhost:11434/api/generate",
  } as AiProfile;
  vi.spyOn(desktop, "aiProfiles").mockResolvedValue([profile]);
  const ask = vi.spyOn(desktop, "askAi").mockResolvedValue({
    text: "OK",
    authoritative: false,
    model: "local",
    provider_name: "Test",
    created_at: "",
  });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <AssistantPage state={await desktop.bootstrap()} />
    </QueryClientProvider>,
  );
  fireEvent.click(await screen.findByText(/Test inference/));
  await screen.findByText(/Model responded/);
  expect(ask.mock.calls[0]?.[1].evidence).toEqual([]);
});

it("shows incremental text while waiting and discards it on interruption", async () => {
  const profile = {
    id: "stream",
    display_name: "Local",
    model: "fixture",
    endpoint_url: "http://localhost:11434/api/generate",
    streaming: true,
    api_style: "ollama",
  } as AiProfile;
  vi.spyOn(desktop, "aiProfiles").mockResolvedValue([profile]);
  vi.spyOn(desktop, "previewAi").mockResolvedValue({
    api_style: "ollama",
    endpoint_origin: "http://localhost:11434",
    body: { stream: true },
    disclosure: "fixture",
  });
  let abort = () => {};
  vi.spyOn(desktop, "askAi").mockImplementation(
    (_id, _question, emit) =>
      new Promise((_resolve, reject) => {
        emit?.("First fragment");
        emit?.(" and second");
        abort = () => reject(new Error("Stream interrupted"));
      }),
  );
  vi.spyOn(desktop, "cancelAi").mockImplementation(() => {
    abort();
    return Promise.resolve();
  });
  render(
    <QueryClientProvider client={new QueryClient()}>
      <AssistantPage state={await desktop.bootstrap()} />
    </QueryClientProvider>,
  );
  fireEvent.click(await screen.findByText("Preview payload"));
  await screen.findByText("Payload preview");
  fireEvent.click(screen.getByText("Send to provider"));
  await screen.findByText("First fragment and second");
  fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
  await screen.findByText("Stream interrupted");
  expect(screen.queryByText("First fragment and second")).toBeNull();
});
