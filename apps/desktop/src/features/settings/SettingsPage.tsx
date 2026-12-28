import * as Switch from "@radix-ui/react-switch";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Bell, Gauge, MonitorCog, Palette, Shield, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";
import { InlineError } from "../../components/InlineError";
import { desktop } from "../../lib/desktop";
import type { AppSettings, ThemePreference } from "../../types-generated/contracts";

function Toggle({
  label,
  description,
  checked,
  onChange,
}: {
  label: string;
  description: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <div className="switch-row">
      <div className="switch-copy">
        <strong>{label}</strong>
        <span>{description}</span>
      </div>
      <Switch.Root
        className="switch"
        checked={checked}
        onCheckedChange={onChange}
        aria-label={label}
      >
        <Switch.Thumb className="switch-thumb" />
      </Switch.Root>
    </div>
  );
}

export function SettingsPage({
  initial,
  version,
  onSaved,
}: {
  initial: AppSettings;
  version: string;
  onSaved: () => void;
}) {
  const [section, setSection] = useState("Monitoring");
  const [settings, setSettings] = useState(initial);
  useEffect(() => setSettings(initial), [initial]);
  const saveSettings = useMutation({
    mutationFn: () => desktop.updateSettings(settings),
    onSuccess: onSaved,
  });
  const client = useQueryClient();
  const clear = useMutation({
    mutationFn: desktop.clearHistory,
    onSuccess: () => {
      client.removeQueries({ type: "inactive" });
      onSaved();
    },
  });
  const setTheme = (theme: ThemePreference) => {
    setSettings((current) => ({ ...current, theme }));
    document.documentElement.dataset.theme = theme === "system" ? "" : theme;
  };
  return (
    <div className="page settings-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Settings</h1>
          <p className="page-subtitle">Privacy-preserving defaults with explicit controls.</p>
        </div>
        <button
          className="button primary"
          onClick={() => saveSettings.mutate()}
          disabled={saveSettings.isPending}
        >
          {saveSettings.isPending ? "Saving…" : "Save changes"}
        </button>
      </header>
      {(saveSettings.isError || clear.isError) && (
        <InlineError error={saveSettings.error ?? clear.error} />
      )}
      {saveSettings.isSuccess && (
        <div className="save-confirmation" role="status">
          Settings saved
        </div>
      )}
      <div className="settings-layout">
        <nav className="settings-nav" aria-label="Settings sections">
          {Object.entries({
            Monitoring: MonitorCog,
            Notifications: Bell,
            "Appearance and storage": Palette,
            "Data usage": Gauge,
            Privacy: Shield,
          }).map(([name, Icon]) => (
            <button
              key={name}
              aria-current={section === name ? "location" : undefined}
              className={section === name ? "active" : ""}
              onClick={() => {
                setSection(name);
                document.getElementById(name)?.focus();
              }}
            >
              <Icon size={15} />
              {name}
            </button>
          ))}
        </nav>
        <div className="settings-content">
          <section id="Monitoring" tabIndex={-1} className="surface settings-section">
            <div className="surface-heading">
              <div>
                <h2>Monitoring</h2>
                <p>Probe frequency and background behavior</p>
              </div>
            </div>
            <div className="settings-inner">
              <label className="field">
                <span>Monitoring profile</span>
                <select
                  className="select"
                  value={settings.monitoring_profile}
                  onChange={(event) =>
                    setSettings((current) => ({
                      ...current,
                      monitoring_profile: event.target.value as AppSettings["monitoring_profile"],
                    }))
                  }
                >
                  <option value="data_saver">Data Saver · 60-second interval</option>
                  <option value="balanced">Balanced · 15-second interval</option>
                  <option value="detailed">Detailed · 5-second interval</option>
                </select>
              </label>
              <Toggle
                label="Start when I sign in"
                description="Use the operating system’s supported start-at-login mechanism."
                checked={settings.start_at_login}
                onChange={(value) =>
                  setSettings((current) => ({ ...current, start_at_login: value }))
                }
              />
              <Toggle
                label="Keep running when the window closes"
                description="Exit only from the tray Quit action or system shutdown."
                checked={settings.keep_running_on_close}
                onChange={(value) =>
                  setSettings((current) => ({ ...current, keep_running_on_close: value }))
                }
              />
            </div>
          </section>
          <section id="Notifications" tabIndex={-1} className="surface settings-section">
            <div className="surface-heading">
              <div>
                <h2>Notifications</h2>
                <p>Quiet, sustained-condition alerts</p>
              </div>
            </div>
            <div className="settings-inner">
              <Toggle
                label="Outage and recovery notifications"
                description="Notify for sustained outages and meaningful recovery, not score flicker."
                checked={settings.outage_notifications}
                onChange={(value) =>
                  setSettings((current) => ({ ...current, outage_notifications: value }))
                }
              />
              <Toggle
                label="Internet Weather warnings"
                description="Warn only when a supported poor-connection forecast is approaching."
                checked={settings.forecast_warnings}
                onChange={(value) =>
                  setSettings((current) => ({ ...current, forecast_warnings: value }))
                }
              />
            </div>
          </section>
          <section id="Appearance and storage" tabIndex={-1} className="surface settings-section">
            <div className="surface-heading">
              <div>
                <h2>Appearance and storage</h2>
                <p>Local presentation and retention</p>
              </div>
            </div>
            <div className="settings-inner form-grid two">
              <label className="field">
                <span>Theme</span>
                <select
                  className="select"
                  value={settings.theme}
                  onChange={(event) => setTheme(event.target.value as ThemePreference)}
                >
                  <option value="system">Use system setting</option>
                  <option value="light">Light</option>
                  <option value="dark">Dark</option>
                </select>
              </label>
              <label className="field">
                <span>Keep detailed history</span>
                <select
                  className="select"
                  value={settings.retention_days}
                  onChange={(event) =>
                    setSettings((current) => ({
                      ...current,
                      retention_days: Number(event.target.value),
                    }))
                  }
                >
                  <option value={7}>7 days</option>
                  <option value={30}>30 days</option>
                  <option value={90}>90 days</option>
                  <option value={365}>1 year</option>
                </select>
              </label>
            </div>
          </section>
          <section id="Data usage" tabIndex={-1} className="surface settings-section">
            <div className="surface-heading">
              <div>
                <h2>Data usage</h2>
                <p>Local byte accounting and optional whole-network measurement</p>
              </div>
            </div>
            <div className="settings-inner form-grid two">
              <div className="switch-column">
                <Toggle
                  label="Measure data usage"
                  description="Count bytes transferred by this computer's network adapters. Stored locally as hourly totals."
                  checked={settings.usage_tracking_enabled}
                  onChange={(value) =>
                    setSettings((current) => ({ ...current, usage_tracking_enabled: value }))
                  }
                />
                <Toggle
                  label="Measure whole-network usage"
                  description="Experimental: poll the router's UPnP byte counters so phones and other devices are included in household totals."
                  checked={settings.router_usage_polling_enabled}
                  onChange={(value) =>
                    setSettings((current) => ({
                      ...current,
                      router_usage_polling_enabled: value,
                    }))
                  }
                />
              </div>
              <label className="field">
                <span>Keep usage history</span>
                <select
                  className="select"
                  value={settings.usage_retention_days}
                  onChange={(event) =>
                    setSettings((current) => ({
                      ...current,
                      usage_retention_days: Number(event.target.value),
                    }))
                  }
                >
                  <option value={90}>90 days</option>
                  <option value={400}>13 months · yearly views</option>
                  <option value={730}>2 years</option>
                </select>
              </label>
              <label className="field">
                <span>Monthly data cap (GiB, optional)</span>
                <input
                  className="input"
                  type="number"
                  min={1}
                  max={1000000}
                  placeholder="No cap"
                  value={settings.monthly_data_cap_gib ?? ""}
                  onChange={(event) =>
                    setSettings((current) => ({
                      ...current,
                      monthly_data_cap_gib:
                        event.target.value === "" ? null : Number(event.target.value),
                    }))
                  }
                />
              </label>
            </div>
          </section>
          <section id="Privacy" tabIndex={-1} className="surface danger-section">
            <div>
              <Trash2 size={18} />
              <span>
                <strong>Delete connection history</strong>
                <p>
                  Removes snapshots, diagnoses, forecast outcomes, sessions, events, and measured
                  data usage from the local database. Settings and credentials remain.
                </p>
              </span>
            </div>
            <button
              className="button danger"
              onClick={() =>
                window.confirm("Delete all local connection history? This cannot be undone.") &&
                clear.mutate()
              }
              disabled={clear.isPending}
            >
              {clear.isPending ? "Deleting…" : "Delete history"}
            </button>
          </section>
          {clear.isSuccess && (
            <p role="status">Local history deleted. Active monitoring continues.</p>
          )}
          <footer className="about-footer">
            <strong>Zodyark {version}</strong>
            <span>Know what your internet is doing.</span>
          </footer>
        </div>
      </div>
    </div>
  );
}
