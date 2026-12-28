import * as Dialog from "@radix-ui/react-dialog";
import { Search, PanelLeftClose, PanelLeftOpen } from "lucide-react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  Bot,
  ChartNoAxesCombined,
  CloudSun,
  FileText,
  Gauge,
  LayoutDashboard,
  Router,
  Settings,
  Stethoscope,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { lazy, Suspense, useEffect, useState } from "react";
import { Brand } from "../components/Brand";
import { InlineError } from "../components/InlineError";
import { desktop } from "../lib/desktop";
import { useUiStore, type PageId } from "../stores/ui-store";
import type { BootstrapState, Forecast, NetworkSnapshot } from "../types-generated/contracts";
import { DiagnosisPage } from "../features/diagnosis/DiagnosisPage";
import { WeatherPage } from "../features/forecast/WeatherPage";
import { Onboarding } from "../features/onboarding/Onboarding";
import { OverviewPage } from "../features/overview/OverviewPage";
import { RouterPage } from "../features/routers/RouterPage";
import { SettingsPage } from "../features/settings/SettingsPage";
import { CompactPanel } from "../windows/compact/CompactPanel";

const TimelinePage = lazy(() =>
  import("../features/timeline/TimelinePage").then((module) => ({ default: module.TimelinePage })),
);
const UsagePage = lazy(() =>
  import("../features/usage/UsagePage").then((module) => ({ default: module.UsagePage })),
);
const ReportsPage = lazy(() =>
  import("../features/reports/ReportsPage").then((module) => ({ default: module.ReportsPage })),
);
const AssistantPage = lazy(() =>
  import("../features/assistant/AssistantPage").then((module) => ({
    default: module.AssistantPage,
  })),
);

const navigation: { id: PageId; label: string; icon: LucideIcon }[] = [
  { id: "overview", label: "Overview", icon: LayoutDashboard },
  { id: "weather", label: "Internet Weather", icon: CloudSun },
  { id: "timeline", label: "Timeline", icon: ChartNoAxesCombined },
  { id: "usage", label: "Data usage", icon: Gauge },
  { id: "diagnosis", label: "Diagnosis", icon: Stethoscope },
  { id: "router", label: "Router", icon: Router },
  { id: "reports", label: "Reports", icon: FileText },
  { id: "assistant", label: "Assistant", icon: Bot },
  { id: "settings", label: "Settings", icon: Settings },
];

function applyTheme(theme: BootstrapState["settings"]["theme"]) {
  document.documentElement.dataset.theme = theme === "system" ? "" : theme;
}

function FullApp({ state, refresh }: { state: BootstrapState; refresh: () => void }) {
  const page = useUiStore((store) => store.page);
  const setPage = useUiStore((store) => store.setPage);
  const [collapsed, setCollapsed] = useState(() => {
    try {
      return localStorage.getItem("sidebarCollapsed") === "1";
    } catch {
      return false;
    }
  });
  function toggleSidebar() {
    setCollapsed(!collapsed);
    try {
      localStorage.setItem("sidebarCollapsed", collapsed ? "0" : "1");
    } catch {
      /* Session-only if storage is restricted. */
    }
  }
  const sidebarLabel = collapsed ? "Expand sidebar" : "Collapse sidebar";
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const results = navigation.filter((item) =>
    item.label.toLowerCase().includes(search.trim().toLowerCase()),
  );
  function go(id: PageId) {
    setPage(id);
    setOpen(false);
    setSearch("");
  }
  useEffect(() => {
    function shortcut(event: KeyboardEvent) {
      if ((event.metaKey || event.ctrlKey) && event.key === "\\") {
        event.preventDefault();
        toggleSidebar();
      }
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        setOpen(true);
      }
    }
    window.addEventListener("keydown", shortcut);
    return () => window.removeEventListener("keydown", shortcut);
  }, [collapsed]);
  const to = new Date();
  const from = new Date(to.getTime() - 30 * 60_000);
  const recent = useQuery({
    enabled: page === "overview",
    gcTime: 0,
    placeholderData: (previous) => previous,
    queryKey: ["recent-history", state.snapshot.observed_at],
    queryFn: () => desktop.history(from.toISOString(), to.toISOString(), 120),
  });
  useEffect(() => {
    applyTheme(state.settings.theme);
  }, [state.settings.theme]);
  useEffect(() => {
    let unsubscribe: () => void = () => undefined;
    void desktop
      .onNavigate((destination) => {
        if (navigation.some((item) => item.id === destination)) setPage(destination as PageId);
      })
      .then((value) => {
        unsubscribe = value;
      });
    return () => unsubscribe();
  }, [setPage]);
  const content = {
    overview: (
      <OverviewPage
        state={state}
        recentSnapshots={recent.data ?? []}
        onNavigate={setPage}
        onRefresh={refresh}
      />
    ),
    weather: <WeatherPage forecast={state.forecast} />,
    timeline: <TimelinePage />,
    usage: <UsagePage />,
    diagnosis: <DiagnosisPage diagnosis={state.diagnosis} activities={state.activities} />,
    router: <RouterPage />,
    reports: <ReportsPage />,
    assistant: <AssistantPage state={state} />,
    settings: (
      <SettingsPage initial={state.settings} version={state.app_version} onSaved={refresh} />
    ),
  }[page];
  return (
    <div className={collapsed ? "app-shell collapsed" : "app-shell"}>
      <aside className="sidebar">
        <div className="rail-heading">
          <Brand compact={collapsed} />
          <button
            onClick={toggleSidebar}
            aria-label={sidebarLabel}
            title={sidebarLabel + " (Ctrl / ⌘ + \\)"}
            aria-expanded={!collapsed}
          >
            {collapsed ? <PanelLeftOpen size={17} /> : <PanelLeftClose size={17} />}
          </button>
        </div>
        <Dialog.Root open={open} onOpenChange={setOpen}>
          <Dialog.Trigger
            className="jump"
            aria-label="Search views"
            title="Search views (Ctrl / ⌘ + K)"
          >
            <Search size={14} /> <span>Search</span> <kbd>Ctrl K</kbd>
          </Dialog.Trigger>
          <Dialog.Portal>
            <Dialog.Overlay className="shade" />
            <Dialog.Content className="palette" aria-describedby={undefined}>
              <Dialog.Title>Go to a view</Dialog.Title>
              <input
                className="input"
                aria-label="Find a view"
                placeholder="Search views…"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && results[0]) go(results[0].id);
                }}
              />
              {results.map(({ id, label, icon: Icon }) => (
                <button className="nav-button" key={id} onClick={() => go(id)}>
                  <Icon size={16} />
                  {label}
                </button>
              ))}
              {!results.length && <p role="status">No matching views</p>}
            </Dialog.Content>
          </Dialog.Portal>
        </Dialog.Root>
        <nav className="nav" aria-label="Main navigation">
          {navigation.map(({ id, label, icon: Icon }) => (
            <button
              aria-label={label}
              title={collapsed ? label : undefined}
              aria-current={page === id ? "page" : undefined}
              className={`nav-button ${page === id ? "active" : ""}`}
              onClick={() => setPage(id)}
              key={id}
            >
              <Icon aria-hidden="true" size={16} />
              <span>{label}</span>
              {id === "assistant" && !state.ai_configured && (
                <small className="nav-note">Off</small>
              )}
            </button>
          ))}
        </nav>
      </aside>
      <main key={page} className="main-region">
        <Suspense fallback={<div className="page section-loading">Opening local view…</div>}>
          {content}
        </Suspense>
      </main>
    </div>
  );
}

export function ZodyarkApp() {
  const client = useQueryClient();
  const setPage = useUiStore((store) => store.setPage);
  const bootstrap = useQuery({ queryKey: ["bootstrap"], queryFn: desktop.bootstrap });
  const complete = useMutation({
    mutationFn: ({
      settings,
      destination,
    }: {
      settings: BootstrapState["settings"];
      destination?: "router" | "assistant";
    }) => desktop.updateSettings(settings).then(() => destination),
    onSuccess: (destination) => {
      if (destination) setPage(destination);
      void bootstrap.refetch();
    },
  });
  useEffect(() => {
    let disposed = false;
    const status = desktop.onStatus((monitoring_status) =>
      client.setQueryData<BootstrapState>(["bootstrap"], (current) =>
        current ? { ...current, monitoring_status } : current,
      ),
    );
    const assessment = desktop.onAssessment(([diagnosis, activities]) =>
      client.setQueryData<BootstrapState>(["bootstrap"], (current) =>
        current ? { ...current, diagnosis, activities } : current,
      ),
    );
    let stopSnapshot: () => void = () => undefined;
    let stopForecast: () => void = () => undefined;
    void desktop
      .onSnapshot((snapshot: NetworkSnapshot) => {
        client.setQueryData<BootstrapState>(["bootstrap"], (current) =>
          current ? { ...current, snapshot } : current,
        );
      })
      .then((stop) => {
        if (disposed) stop();
        else stopSnapshot = stop;
      });
    void desktop
      .onForecast((forecast: Forecast) => {
        client.setQueryData<BootstrapState>(["bootstrap"], (current) =>
          current ? { ...current, forecast } : current,
        );
      })
      .then((stop) => {
        if (disposed) stop();
        else stopForecast = stop;
      });
    return () => {
      disposed = true;
      void status.then((stop) => stop());
      void assessment.then((stop) => stop());
      stopSnapshot();
      stopForecast();
    };
  }, [client]);
  if (bootstrap.isLoading)
    return (
      <div className="loading-screen">
        <div className="loading-lockup">
          <Brand />
          <span>Starting local monitoring…</span>
        </div>
      </div>
    );
  if (bootstrap.isError || !bootstrap.data)
    return (
      <div className="loading-screen">
        <InlineError
          error={bootstrap.error ?? new Error("Zodyark could not load its local state.")}
          retry={() => void bootstrap.refetch()}
        />
      </div>
    );
  const compact = new URLSearchParams(window.location.search).get("window") === "compact";
  if (compact)
    return <CompactPanel state={bootstrap.data} refresh={() => void bootstrap.refetch()} />;
  if (!bootstrap.data.settings.onboarding_complete)
    return (
      <Onboarding
        initialSettings={bootstrap.data.settings}
        saving={complete.isPending}
        onComplete={(settings, destination) => complete.mutate({ settings, destination })}
      />
    );
  return <FullApp state={bootstrap.data} refresh={() => void bootstrap.refetch()} />;
}
