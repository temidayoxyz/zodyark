import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { ZodyarkApp } from "./app/ZodyarkApp";
import "@fontsource-variable/inter";
import "uplot/dist/uPlot.min.css";
import "./styles/global.css";
import "./styles/forest.css";

const queryClient = new QueryClient({
  defaultOptions: {
    queries: { staleTime: 10_000, retry: 1, refetchOnWindowFocus: false },
    mutations: { retry: 0 },
  },
});

const root = document.getElementById("root");
if (!root) throw new Error("Zodyark root element is missing");

createRoot(root).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <ZodyarkApp />
    </QueryClientProvider>
  </StrictMode>,
);
