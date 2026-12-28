//! Local statistical Internet Weather forecasts.

use chrono::{DateTime, Datelike, Duration, Timelike, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zodyark_core::{ConnectionCondition, NetworkSnapshot, ScoreConfig, condition_for_score};
use zodyark_diagnostics::DiagnosisType;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[ts(rename_all = "snake_case")]
pub enum ForecastReadiness {
    Learning,
    EarlyForecast,
    PatternForecast,
    EstablishedForecast,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct MetricRange {
    pub low: Option<f64>,
    pub high: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS, PartialEq)]
pub struct ExpectedMetricRanges {
    pub score: MetricRange,
    pub latency_ms: MetricRange,
    pub jitter_ms: MetricRange,
    pub packet_loss_percent: MetricRange,
    pub download_mbps: MetricRange,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct ForecastWindow {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub expected_score: Option<f64>,
    pub expected_condition: ConnectionCondition,
    pub poor_connection_probability: f64,
    pub confidence: f64,
    pub likely_causes: Vec<DiagnosisType>,
    pub expected_ranges: ExpectedMetricRanges,
    pub comparable_period_count: u32,
    pub label: String,
    pub algorithm_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS, PartialEq)]
pub struct Forecast {
    pub generated_at: DateTime<Utc>,
    pub readiness: ForecastReadiness,
    pub relevant_days: u32,
    pub windows: Vec<ForecastWindow>,
    pub best_window_start: Option<DateTime<Utc>>,
    pub disclosure: String,
}

#[must_use]
pub fn readiness(history: &[NetworkSnapshot], now: DateTime<Utc>) -> ForecastReadiness {
    let Some(earliest) = history.iter().map(|item| item.observed_at).min() else {
        return ForecastReadiness::Learning;
    };
    let age = now.signed_duration_since(earliest);
    let relevant_days = distinct_days(history);
    if age < Duration::hours(24) {
        ForecastReadiness::Learning
    } else if relevant_days < 7 {
        ForecastReadiness::EarlyForecast
    } else if relevant_days < 14 {
        ForecastReadiness::PatternForecast
    } else {
        ForecastReadiness::EstablishedForecast
    }
}

fn distinct_days(history: &[NetworkSnapshot]) -> u32 {
    let mut days = history
        .iter()
        .map(|item| item.observed_at.date_naive())
        .collect::<Vec<_>>();
    days.sort_unstable();
    days.dedup();
    u32::try_from(days.len()).unwrap_or(u32::MAX)
}

fn percentile_range(mut values: Vec<f64>) -> MetricRange {
    if values.is_empty() {
        return MetricRange::default();
    }
    values.sort_by(f64::total_cmp);
    let last = values.len() - 1;
    let low_index = last / 4;
    let high_index = last * 3 / 4;
    MetricRange {
        low: values.get(low_index).copied(),
        high: values.get(high_index).copied(),
    }
}

fn weather_label(condition: ConnectionCondition, probability: f64) -> &'static str {
    match condition {
        ConnectionCondition::Offline => "Offline",
        ConnectionCondition::Critical => "Stormy",
        ConnectionCondition::Poor => "Congested",
        ConnectionCondition::Fair if probability >= 0.4 => "Unsettled",
        ConnectionCondition::Excellent => "Clear",
        ConnectionCondition::Good | ConnectionCondition::Fair => "Stable",
        ConnectionCondition::Unknown => "Learning this network",
    }
}

/// Generates half-hour windows from same-profile history. The recurrence component is fully local.
#[must_use]
pub fn generate_forecast(
    history: &[NetworkSnapshot],
    current: Option<&NetworkSnapshot>,
    now: DateTime<Utc>,
    window_count: usize,
) -> Forecast {
    let ready = readiness(history, now);
    let days = distinct_days(history);
    let base = now
        .with_minute(if now.minute() < 30 { 0 } else { 30 })
        .and_then(|value| value.with_second(0))
        .and_then(|value| value.with_nanosecond(0))
        .unwrap_or(now);
    let mut windows = Vec::with_capacity(window_count);
    // Current conditions alone are not a historical forecast.
    let available = if ready == ForecastReadiness::Learning {
        0
    } else {
        window_count
    };
    for index in 0..available {
        let starts_at = base + Duration::minutes(i64::try_from(index).unwrap_or(0) * 30);
        let comparable: Vec<&NetworkSnapshot> = history
            .iter()
            .filter(|sample| {
                let minute = sample.observed_at.hour() * 60 + sample.observed_at.minute();
                let target_minute = starts_at.hour() * 60 + starts_at.minute();
                minute.abs_diff(target_minute) <= 30
                    && (sample.observed_at.weekday() == starts_at.weekday()
                        || (sample.observed_at.weekday().number_from_monday() <= 5)
                            == (starts_at.weekday().number_from_monday() <= 5))
            })
            .collect();
        if comparable.len() < 3 {
            continue;
        }
        let historical_score = if comparable.is_empty() {
            None
        } else {
            let scores: Vec<f64> = comparable
                .iter()
                .filter_map(|item| item.health_score)
                .collect();
            (!scores.is_empty()).then(|| scores.iter().sum::<f64>() / scores.len() as f64)
        };
        let poor_count = comparable
            .iter()
            .filter(|item| {
                matches!(
                    item.condition,
                    ConnectionCondition::Poor
                        | ConnectionCondition::Critical
                        | ConnectionCondition::Offline
                )
            })
            .count();
        let recurrence = if comparable.is_empty() {
            None
        } else {
            Some(poor_count as f64 / comparable.len() as f64)
        };
        let current_risk = current.map(|item| {
            if matches!(
                item.condition,
                ConnectionCondition::Poor
                    | ConnectionCondition::Critical
                    | ConnectionCondition::Offline
            ) {
                1.0
            } else {
                0.0
            }
        });
        let probability = match (recurrence, current_risk) {
            (Some(historical), Some(current_value)) => historical * 0.82 + current_value * 0.18,
            (Some(historical), None) => historical,
            (None, Some(current_value)) => current_value * 0.5,
            (None, None) => 0.0,
        }
        .clamp(0.0, 1.0);
        let expected_score = match (historical_score, current.and_then(|item| item.health_score)) {
            (Some(historical), Some(current_score)) => {
                Some(historical * 0.82 + current_score * 0.18)
            }
            (Some(historical), None) => Some(historical),
            (None, Some(current_score)) => Some(current_score),
            (None, None) => None,
        };
        let condition = expected_score.map_or(ConnectionCondition::Unknown, |score| {
            condition_for_score(score, ScoreConfig::default())
        });
        let comparable_count = u32::try_from(comparable.len()).unwrap_or(u32::MAX);
        let horizon_decay =
            (1.0 - index as f64 / (window_count.max(1) as f64 * 1.5)).clamp(0.35, 1.0);
        let readiness_factor = match ready {
            ForecastReadiness::Learning => 0.2,
            ForecastReadiness::EarlyForecast => 0.42,
            ForecastReadiness::PatternForecast => 0.68,
            ForecastReadiness::EstablishedForecast => 0.9,
        };
        let sample_factor = (f64::from(comparable_count) / 12.0).min(1.0);
        let confidence = (readiness_factor * 0.45 + sample_factor * 0.55) * horizon_decay;
        windows.push(ForecastWindow {
            starts_at,
            ends_at: starts_at + Duration::minutes(30),
            expected_score,
            expected_condition: condition,
            poor_connection_probability: probability,
            confidence: confidence.clamp(0.0, 1.0),
            likely_causes: Vec::new(),
            expected_ranges: ExpectedMetricRanges {
                score: percentile_range(
                    comparable
                        .iter()
                        .filter_map(|item| item.health_score)
                        .collect(),
                ),
                latency_ms: percentile_range(
                    comparable
                        .iter()
                        .filter_map(|item| item.latency_ms)
                        .collect(),
                ),
                jitter_ms: percentile_range(
                    comparable
                        .iter()
                        .filter_map(|item| item.jitter_ms)
                        .collect(),
                ),
                packet_loss_percent: percentile_range(
                    comparable
                        .iter()
                        .filter_map(|item| item.packet_loss_percent)
                        .collect(),
                ),
                download_mbps: percentile_range(
                    comparable
                        .iter()
                        .filter_map(|item| item.download_mbps)
                        .collect(),
                ),
            },
            comparable_period_count: comparable_count,
            label: weather_label(condition, probability).into(),
            algorithm_version: "internet-weather-v1".into(),
        });
    }
    let best_window_start = windows
        .iter()
        .filter_map(|window| window.expected_score.map(|score| (window.starts_at, score)))
        .max_by(|left, right| left.1.total_cmp(&right.1))
        .map(|(time, _)| time);
    Forecast {
        generated_at: now,
        readiness: ready,
        relevant_days: days,
        windows,
        best_window_start,
        disclosure: match ready {
            ForecastReadiness::Learning => "Zodyark is learning this network. Forecasts become available after 24 hours.".into(),
            ForecastReadiness::EarlyForecast => "Early estimate from recent time-of-day history; confidence remains low.".into(),
            _ => "Local forecast from comparable periods on this network; unexpected failures remain possible.".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn empty_history_is_learning() {
        let now = Utc::now();
        let value = generate_forecast(&[], None, now, 6);
        assert_eq!(value.readiness, ForecastReadiness::Learning);
        assert_eq!(value.windows.len(), 0);
        assert!(
            value
                .windows
                .iter()
                .all(|window| window.expected_score.is_none())
        );
    }

    proptest! {
        #[test]
        fn confidence_stays_bounded(window_count in 1usize..48) {
            let forecast = generate_forecast(&[], None, Utc::now(), window_count);
            prop_assert!(forecast.windows.iter().all(|window| (0.0..=1.0).contains(&window.confidence)));
            prop_assert!(forecast.windows.iter().all(|window| (0.0..=1.0).contains(&window.poor_connection_probability)));
        }
    }
}
