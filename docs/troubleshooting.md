# Troubleshooting

## The condition is unknown

Allow one monitoring interval and confirm an active route exists. VPNs, captive portals, local firewalls, and restrictive DNS policies can prevent individual checks. Zodyark uses a quorum so one blocked vendor endpoint does not automatically mean the internet is offline.

## Throughput shows “not measured”

This is intentional in 1.0. Routine monitoring uses small payloads. The manual quality test measures reachability, DNS, latency, jitter, and failed-request rate but will not perform an undocumented bulk transfer.

## Internet Weather is learning

Forecasting needs local history. The first useful estimate appears after at least a day; confidence and comparable-period counts improve over subsequent weeks.

## Notifications do not appear

Confirm notifications are enabled in Zodyark and in the operating system. Outage alerts require sustained evidence for 30 seconds, poor-quality alerts require five minutes, and forecast warnings require both probability and confidence thresholds.

## The window disappeared

By default, closing the main window keeps monitoring in the tray. Click the tray icon for the compact panel or use “Open Zodyark.” Turn off “Keep running when closed” in Settings to make Close quit.

## AI requests fail

Use the payload preview, confirm the endpoint/model, check the local provider is running, and re-enter the key. External custom endpoints must use HTTPS. No key is stored in the application database.
