# Router adapter policy

Router integration is an optional enhancement; core monitoring never depends on it.

An adapter implements the capability interface and declares only what it can actually read, such as WAN state, radio metrics, or connected-client counts. Before a named model or firmware can be advertised:

1. Capture sanitized responses from real hardware on every supported firmware family.
2. Add parser fixtures for normal, missing-field, permission-denied, and changed-schema cases.
3. Verify the endpoint is private, loopback, or link-local and reject redirects to public addresses.
4. Record the model, firmware, fixture provenance, capability list, and verification date.
5. Keep credentials in the native secret store and redact cookies, authorization headers, and sensitive query parameters.

The 1.0 release intentionally ships no named hardware adapter. The UI presents this as “not configured / no verified adapter,” not as broken router support.

## Bundled UPnP IGD adapter

The `upnp-igd` adapter is standards-based, not hardware-specific: it discovers an Internet Gateway Device over link-local SSDP and reads `WANCommonInterfaceConfig` byte counters (`GetTotalBytesSent/Received`) with no credentials. It ships disabled by default and labeled Experimental because it has not yet been verified against sanitized real-device captures per the protocol above. Every discovered or user-supplied endpoint must resolve to a private, loopback, or link-local address before contact.

## Vendor adapters (for example, carrier CPEs such as the Airtel ODU)

Per-device traffic attribution on carrier gateways requires a vendor-specific adapter (local admin API or SNMP). Following the policy above, such an adapter is only completed after sanitized captures from the actual device are supplied — see `fixtures/routers/airtel-odu/README.md` for the capture checklist. Until then, household totals from the UPnP adapter already include every device behind the gateway, aggregated at the uplink.
