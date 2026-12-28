import { Signal } from "../../components/Signal";
import * as Switch from "@radix-ui/react-switch";
import {
  ArrowLeft,
  ArrowRight,
  Bot,
  Check,
  Gauge,
  HardDrive,
  LockKeyhole,
  Router,
  Sparkles,
} from "lucide-react";
import { useState } from "react";
import type { AppSettings, MonitoringProfile } from "../../types-generated/contracts";
import { Brand } from "../../components/Brand";

interface OnboardingProps {
  initialSettings: AppSettings;
  saving: boolean;
  onComplete: (settings: AppSettings, destination?: "router" | "assistant") => void;
}

const profileDetails: Record<
  MonitoringProfile,
  { title: string; traffic: string; detail: string }
> = {
  data_saver: {
    title: "Data Saver",
    traffic: "Under about 250 KB/hour",
    detail: "Checks the essentials with longer intervals and faster offline backoff.",
  },
  balanced: {
    title: "Balanced",
    traffic: "Under about 1 MB/hour",
    detail: "Recommended for steady all-day monitoring without automatic speed tests.",
  },
  detailed: {
    title: "Detailed",
    traffic: "Higher probe frequency",
    detail: "Faster changes and richer history. Throughput tests still require your action.",
  },
};

function SettingSwitch({
  checked,
  onCheckedChange,
  title,
  description,
}: {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  title: string;
  description: string;
}) {
  return (
    <div className="switch-row">
      <div className="switch-copy">
        <strong>{title}</strong>
        <span>{description}</span>
      </div>
      <Switch.Root
        className="switch"
        checked={checked}
        onCheckedChange={onCheckedChange}
        aria-label={title}
      >
        <Switch.Thumb className="switch-thumb" />
      </Switch.Root>
    </div>
  );
}

export function Onboarding({ initialSettings, saving, onComplete }: OnboardingProps) {
  const [step, setStep] = useState(0);
  const [settings, setSettings] = useState(initialSettings);
  const steps = ["Welcome", "Privacy", "Monitoring", "Background", "Enhancements"];
  const next = () => setStep((value) => Math.min(steps.length - 1, value + 1));
  const previous = () => setStep((value) => Math.max(0, value - 1));
  const finish = (destination?: "router" | "assistant") =>
    onComplete({ ...settings, onboarding_complete: true }, destination);

  return (
    <main className="onboarding-shell">
      <section className="onboarding-card" aria-labelledby="onboarding-title">
        <div className="onboarding-top">
          <Signal />
          <Brand />
          <span>Local setup</span>
        </div>
        <div className="step-track" aria-label={`Step ${step + 1} of ${steps.length}`}>
          {steps.map((label, index) => (
            <div
              className={`step-marker ${index <= step ? "active" : ""}`}
              key={label}
              aria-current={index === step ? "step" : undefined}
            >
              <span>{index < step ? <Check size={11} /> : index + 1}</span>
              <em>{label}</em>
            </div>
          ))}
        </div>

        <div className="onboarding-content">
          {step === 0 && (
            <div className="onboarding-panel welcome-panel">
              <div className="onboarding-symbol">
                <Sparkles size={26} />
              </div>
              <p className="eyebrow">Meet Zodyark</p>
              <h1 id="onboarding-title">Know what your internet is doing.</h1>
              <p>
                Zodyark runs locally, watches connection quality in the background, and turns
                network evidence into practical answers.
              </p>
              <div className="truth-line">
                <span>No account required</span>
                <span>Optional router and AI connections</span>
              </div>
            </div>
          )}
          {step === 1 && (
            <div className="onboarding-panel">
              <div className="onboarding-symbol">
                <LockKeyhole size={25} />
              </div>
              <p className="eyebrow">Privacy by default</p>
              <h1 id="onboarding-title">Your connection history stays here.</h1>
              <p>
                There is no Zodyark account or cloud. Measurements stay on this computer unless you
                explicitly send a prepared summary to an AI provider you configure.
              </p>
              <ul className="privacy-list">
                <li>
                  <Check size={15} />
                  No account or required service
                </li>
                <li>
                  <Check size={15} />
                  No browsing or DNS-query history
                </li>
                <li>
                  <Check size={15} />
                  No packet contents or traffic interception
                </li>
                <li>
                  <Check size={15} />
                  No analytics SDK or advertising identifier
                </li>
              </ul>
            </div>
          )}
          {step === 2 && (
            <div className="onboarding-panel wide">
              <div className="onboarding-symbol">
                <Gauge size={25} />
              </div>
              <p className="eyebrow">Monitoring profile</p>
              <h1 id="onboarding-title">Choose how closely Zodyark watches.</h1>
              <p>
                You can change this any time. Automatic bulk speed tests are off in every profile.
              </p>
              <div className="profile-options">
                {(Object.keys(profileDetails) as MonitoringProfile[]).map((profile) => {
                  const item = profileDetails[profile];
                  return (
                    <label
                      className={`profile-option ${settings.monitoring_profile === profile ? "selected" : ""}`}
                      key={profile}
                    >
                      <input
                        type="radio"
                        name="profile"
                        value={profile}
                        checked={settings.monitoring_profile === profile}
                        onChange={() =>
                          setSettings((current) => ({ ...current, monitoring_profile: profile }))
                        }
                      />
                      <span className="radio-mark" />
                      <strong>
                        {item.title}
                        {profile === "balanced" && <em>Recommended</em>}
                      </strong>
                      <small>{item.traffic}</small>
                      <p>{item.detail}</p>
                    </label>
                  );
                })}
              </div>
            </div>
          )}
          {step === 3 && (
            <div className="onboarding-panel">
              <div className="onboarding-symbol">
                <HardDrive size={25} />
              </div>
              <p className="eyebrow">Background behavior</p>
              <h1 id="onboarding-title">Let Zodyark notice the pattern.</h1>
              <p>
                Longer history makes recurring slowdowns easier to recognize. You stay in control of
                startup and notifications.
              </p>
              <div className="onboarding-settings">
                <SettingSwitch
                  title="Start Zodyark when I sign in"
                  description="Begin monitoring after desktop sign-in."
                  checked={settings.start_at_login}
                  onCheckedChange={(value) =>
                    setSettings((current) => ({ ...current, start_at_login: value }))
                  }
                />
                <SettingSwitch
                  title="Show outage notifications"
                  description="Notify after the connection remains offline."
                  checked={settings.outage_notifications}
                  onCheckedChange={(value) =>
                    setSettings((current) => ({ ...current, outage_notifications: value }))
                  }
                />
                <SettingSwitch
                  title="Show forecast warnings"
                  description="Only warn when a local forecast has supporting evidence."
                  checked={settings.forecast_warnings}
                  onCheckedChange={(value) =>
                    setSettings((current) => ({ ...current, forecast_warnings: value }))
                  }
                />
                <SettingSwitch
                  title="Keep running when the window closes"
                  description="Monitoring continues from the tray until you choose Quit."
                  checked={settings.keep_running_on_close}
                  onCheckedChange={(value) =>
                    setSettings((current) => ({ ...current, keep_running_on_close: value }))
                  }
                />
              </div>
            </div>
          )}
          {step === 4 && (
            <div className="onboarding-panel wide">
              <div className="onboarding-symbol">
                <Sparkles size={25} />
              </div>
              <p className="eyebrow">Optional enhancements</p>
              <h1 id="onboarding-title">The core app is ready.</h1>
              <p>
                Router access and AI are optional. Zodyark remains useful without either, and you
                can configure them later.
              </p>
              <div className="enhancement-grid">
                <button onClick={() => finish("router")} disabled={saving}>
                  <Router size={22} />
                  <strong>Add a router</strong>
                  <span>
                    See capability-gated local router details when a verified adapter is available.
                  </span>
                  <ArrowRight size={16} />
                </button>
                <button onClick={() => finish("assistant")} disabled={saving}>
                  <Bot size={22} />
                  <strong>Configure an AI model</strong>
                  <span>Use your own local or external provider for optional explanations.</span>
                  <ArrowRight size={16} />
                </button>
              </div>
            </div>
          )}
        </div>
        <div className="onboarding-actions">
          <button className="button ghost" onClick={previous} disabled={step === 0 || saving}>
            <ArrowLeft size={15} />
            Back
          </button>
          <span>
            {step + 1} of {steps.length}
          </span>
          {step < steps.length - 1 ? (
            <button className="button primary" onClick={next}>
              Continue
              <ArrowRight size={15} />
            </button>
          ) : (
            <button
              className="button primary finish-button"
              onClick={() => finish()}
              disabled={saving}
            >
              {saving ? "Saving…" : "Start monitoring"}
            </button>
          )}
        </div>
      </section>
    </main>
  );
}
