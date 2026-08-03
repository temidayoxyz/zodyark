import { useQuery } from "@tanstack/react-query";
import { Cable, Check, ExternalLink, LockKeyhole, RadioTower, Router } from "lucide-react";
import { EmptyState } from "../../components/EmptyState";
import { InlineError } from "../../components/InlineError";
import { desktop } from "../../lib/desktop";
import { titleCase } from "../../lib/format";

export function RouterPage() {
  const routers = useQuery({ queryKey: ["routers"], queryFn: desktop.routers });
  return (
    <div className="page router-page">
      <header className="page-header">
        <div>
          <h1 className="page-title">Router</h1>
          <p className="page-subtitle">
            Optional local enhancement. Universal monitoring does not need router access.
          </p>
        </div>
      </header>
      {routers.isError && (
        <InlineError error={routers.error} retry={() => void routers.refetch()} />
      )}
      {routers.data?.length ? (
        <div className="router-grid">
          {routers.data.map((router) => (
            <section className="surface router-card" key={router.id}>
              <div className="router-card-head">
                <div>
                  <Router size={21} />
                  <span className="live-dot" />
                </div>
                <small>{router.hardware_verified ? "Hardware verified" : "Experimental"}</small>
              </div>
              <h2>{router.display_name}</h2>
              <p>{router.endpoint}</p>
              <div className="capability-list">
                {router.capabilities.map((capability) => (
                  <span key={capability}>
                    <Check size={12} />
                    {titleCase(capability)}
                  </span>
                ))}
              </div>
              <button className="button">Test connection</button>
            </section>
          ))}
        </div>
      ) : (
        <section className="surface router-empty">
          <EmptyState icon={Router} title="Router access is optional">
            Zodyark already monitors this connection without router access. A supported adapter can
            add radio, band, cell, and router health information only when the hardware exposes it.
          </EmptyState>
          <div className="router-truths">
            <article>
              <Cable size={19} />
              <strong>Universal monitoring stays active</strong>
              <p>
                Latency, DNS, HTTPS, failure rate, diagnosis, history, and forecasts need no router
                password.
              </p>
            </article>
            <article>
              <RadioTower size={19} />
              <strong>Capabilities are explicit</strong>
              <p>
                Unsupported metrics stay hidden. Zodyark never claims every router exposes cellular
                or device details.
              </p>
            </article>
            <article>
              <LockKeyhole size={19} />
              <strong>Credentials use the OS keychain</strong>
              <p>Passwords are never stored in SQLite, logs, reports, or the frontend.</p>
            </article>
          </div>
          <div className="hardware-notice">
            <div>
              <strong>No hardware-verified adapter is bundled in this build.</strong>
              <p>
                Adding an unverified router would create a false support claim. Adapter authors can
                use sanitized fixtures and the documented capability boundary.
              </p>
            </div>
            <button
              className="button"
              onClick={() =>
                window.open(
                  "https://github.com/temidayoxyz/zodyark/blob/main/docs/router-adapters.md",
                  "_blank",
                )
              }
            >
              <ExternalLink size={14} />
              Adapter guide
            </button>
          </div>
        </section>
      )}
    </div>
  );
}
