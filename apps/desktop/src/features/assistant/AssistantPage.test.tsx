import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { desktop } from "../../lib/desktop";
import { AssistantPage } from "./AssistantPage";
import { local, providers } from "./providers";
import type { AiProfile, BootstrapState } from "../../types-generated/contracts";
afterEach(() => vi.restoreAllMocks());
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
  const preview = vi
    .spyOn(desktop, "previewAi")
    .mockResolvedValue({
      api_style: "ollama",
      endpoint_origin: "http://localhost:11434",
      body: {},
      disclosure: "test",
    });
  const ask = vi
    .spyOn(desktop, "askAi")
    .mockResolvedValue({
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
  await waitFor(() => expect(ask).toHaveBeenCalledWith("1", preview.mock.calls[0]?.[1]));
  fireEvent.change(screen.getByRole("textbox"), { target: { value: "Different question" } });
  expect(screen.getByText("Send to provider")).toBeDisabled();
  expect(screen.queryByText("Payload preview")).toBeNull();
});
