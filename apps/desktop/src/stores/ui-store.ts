import { create } from "zustand";
import type { ThemePreference } from "../types-generated/contracts";

export type PageId =
  | "overview"
  | "weather"
  | "timeline"
  | "usage"
  | "diagnosis"
  | "router"
  | "reports"
  | "assistant"
  | "settings";

interface UiState {
  page: PageId;
  theme: ThemePreference;
  setPage: (page: PageId) => void;
  setTheme: (theme: ThemePreference) => void;
}

export const useUiStore = create<UiState>((set) => ({
  page: "overview",
  theme: "system",
  setPage: (page) => set({ page }),
  setTheme: (theme) => set({ theme }),
}));
