# Airtel ODU adapter — capture checklist

Status: **awaiting device captures**. No adapter code claims support for this hardware yet, per `docs/router-adapters.md`. Once these fixtures exist and pass the verification protocol, a vendor adapter can be completed against them.

The Airtel 5G ODU (outdoor unit) is a carrier CPE. Household totals already work today through the bundled UPnP IGD adapter when the gateway exposes UPnP. This folder exists for per-device attribution, which requires the gateway's local admin API or SNMP.

## What to capture (sanitized)

Capture from your own device on your own network; redact public IPs, account numbers, serials, MACs, SSIDs, and passwords before committing.

1. **Device identity**: exact model name/number, firmware version, and OEM (Huawei, ZTE, Nokia, Samsung, …) from the admin UI.
2. **UPnP description**: if UPnP is enabled, save the SSDP-discovered device XML (`LOCATION` document) as `device-description.xml`.
3. **Admin API captures** (the important part):
   - Browser DevTools → Network tab → HAR export while browsing every page of the admin UI that mentions traffic, data usage, or connected devices. Save as `admin-api.har`.
   - Note which endpoints return byte counters and whether any endpoint lists per-device statistics.
4. **SNMP probe** (if SNMP is exposed): `snmpwalk -v2c -c <community> 192.168.x.x` output with community string redacted.
5. **Firmware family notes**: login flow (token scheme, cookies), response formats (JSON/XML/HTML), and any anti-CSRF tokens observed.

## File layout

```
fixtures/routers/airtel-odu/
  README.md                  ← this checklist + provenance record
  device-description.xml     ← sanitized UPnP XML, if available
  admin-api.har              ← sanitized HAR captures
  snmpwalk.txt               ← sanitized SNMP walk, if available
  PROVENANCE.md              ← model, firmware, capture date, sanitizer notes
```

## After capture

Add parser fixtures for normal, missing-field, permission-denied, and changed-schema cases; verify all endpoints stay on private addresses; then register the adapter behind `RouterCapability::PerDeviceTraffic` with `hardware_verified` set only after review.
