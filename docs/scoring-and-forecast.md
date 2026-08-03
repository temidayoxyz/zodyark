# Scoring, diagnosis, and Internet Weather

The health score is a deterministic weighted score from availability, failed-request percentage, latency, jitter, DNS latency, and HTTP latency. Offline evidence forces a zero score. Missing measurements are omitted and the remaining weights are normalized; absence is not treated as success or failure. Displayed scores use exponential smoothing, except confirmed offline state transitions immediately.

Condition labels are `excellent`, `good`, `fair`, `poor`, `critical`, `offline`, and `unknown`. Activity suitability separately evaluates calls, streaming, gaming, browsing, and large transfers because one aggregate score cannot express every use case.

Diagnosis is rule-based. Every result includes observed evidence, a separated likely-cause section, confidence, uncertainty text, and ordered recommendations. The rules distinguish no local interface, DNS failure, loss/instability, high latency, congestion/loaded latency, broad upstream failure, router unreachability, signal weakness when verified radio evidence exists, and unknown limitations.

Internet Weather groups local observations into comparable half-hour periods. It exposes expected ranges, poor-connection probability, comparable-period count, readiness, confidence, and an algorithm version. Readiness progresses from learning to early, pattern, and established forecasts based on age and distinct days. It is a statistical forecast, never a certainty.
