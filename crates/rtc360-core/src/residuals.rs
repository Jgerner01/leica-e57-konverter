//! Zweck: Referenzabweichungen nach Entfernung und Richtung aufschlüsseln.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use serde::Serialize;
use std::collections::BTreeMap;

const DISTANCE_EDGES: [f64; 7] = [0.0, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0];
const ELEVATION_EDGES: [f64; 6] = [-90.0, -60.0, -30.0, 0.0, 30.0, 60.0];
const AZIMUTH_EDGES: [f64; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];
const FULL_TURN_DEG: f64 = 360.0;
const MAX_OUTLIERS: usize = 20;
const RANGE_ERROR_EDGES_M: [f64; 7] = [0.0, 0.001, 0.002, 0.005, 0.01, 0.05, 0.1];

#[derive(Default)]
struct Sum {
    count: usize,
    range_sum: f64,
    range_sq: f64,
    radial_sq: f64,
    tangential_sq: f64,
    xyz_sq: f64,
    angular_sq: f64,
    residual_sum: [f64; 3],
    maximum: f64,
}

#[derive(Serialize)]
pub struct ResidualBin {
    pub hemisphere: usize,
    pub dimension: &'static str,
    pub lower_inclusive: f64,
    pub upper_exclusive: Option<f64>,
    pub count: usize,
    pub signed_range_mean_m: f64,
    pub range_rms_m: f64,
    pub radial_rms_m: f64,
    pub tangential_rms_m: f64,
    pub xyz_rms_m: f64,
    pub direction_rms_deg: f64,
    pub mean_xyz_residual_m: [f64; 3],
    pub xyz_max_m: f64,
}

#[derive(Serialize, serde::Deserialize, Clone)]
pub struct ResidualPoint {
    pub hemisphere: usize,
    pub slice_index: usize,
    pub raw_global_row: usize,
    pub raw_column: usize,
    pub reference_xyz_m: [f64; 3],
    pub predicted_xyz_m: [f64; 3],
    pub signed_range_error_m: f64,
    pub xyz_error_m: f64,
}

#[derive(Default, Serialize)]
pub struct ResidualReport {
    pub compared: usize,
    pub rejected_nonfinite_or_zero_range: usize,
    pub bins: Vec<ResidualBin>,
    pub largest_errors: Vec<ResidualPoint>,
    pub largest_range_errors: Vec<ResidualPoint>,
    pub range_error_distribution: Vec<RangeErrorBin>,
    pub control_points: Vec<ResidualPoint>,
    pub control_matches: Vec<crate::control_selection::ControlMatch>,
    pub control_selection_method: &'static str,
}

#[derive(Serialize)]
pub struct RangeErrorBin {
    pub absolute_error_lower_inclusive_m: f64,
    pub absolute_error_upper_exclusive_m: Option<f64>,
    pub count: usize,
    pub range_rms_m: f64,
    pub squared_error_fraction: f64,
}

#[derive(Default)]
pub(crate) struct Diagnostics {
    sums: BTreeMap<(usize, usize, usize), Sum>,
    report: ResidualReport,
    range_sums: BTreeMap<usize, (usize, f64)>,
    control_candidates: Vec<ResidualPoint>,
}

fn bin_index(value: f64, edges: &[f64]) -> usize {
    edges
        .partition_point(|edge| *edge <= value)
        .saturating_sub(1)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

impl Diagnostics {
    pub(crate) fn observe(&mut self, mut point: ResidualPoint) {
        let reference = point.reference_xyz_m;
        let predicted = point.predicted_xyz_m;
        let distance = dot(reference, reference).sqrt();
        let predicted_distance = dot(predicted, predicted).sqrt();
        if reference
            .into_iter()
            .chain(predicted)
            .any(|x| !x.is_finite())
            || distance <= 0.0
            || predicted_distance <= 0.0
        {
            self.report.rejected_nonfinite_or_zero_range += 1;
            return;
        }
        let delta = std::array::from_fn(|i| predicted[i] - reference[i]);
        let xyz_sq = dot(delta, delta);
        let radial = dot(delta, reference) / distance;
        let tangent_sq = (xyz_sq - radial * radial).max(0.0);
        let cross = [
            reference[1] * predicted[2] - reference[2] * predicted[1],
            reference[2] * predicted[0] - reference[0] * predicted[2],
            reference[0] * predicted[1] - reference[1] * predicted[0],
        ];
        let direction_deg = dot(cross, cross)
            .sqrt()
            .atan2(dot(reference, predicted))
            .to_degrees();
        let range_error = predicted_distance - distance;
        // Winkel der scannerlokalen E57-Koordinate; keine E57-Pose angewandt.
        let elevation = (reference[2] / distance)
            .clamp(-1.0, 1.0)
            .asin()
            .to_degrees();
        let azimuth = reference[0]
            .atan2(reference[1])
            .to_degrees()
            .rem_euclid(FULL_TURN_DEG);
        for (dimension, (value, edges)) in [
            (distance, DISTANCE_EDGES.as_slice()),
            (elevation, ELEVATION_EDGES.as_slice()),
            (azimuth, AZIMUTH_EDGES.as_slice()),
        ]
        .into_iter()
        .enumerate()
        {
            let sum = self
                .sums
                .entry((point.hemisphere, dimension, bin_index(value, edges)))
                .or_default();
            sum.count += 1;
            sum.range_sum += range_error;
            sum.range_sq += range_error.powi(2);
            sum.radial_sq += radial.powi(2);
            sum.tangential_sq += tangent_sq;
            sum.xyz_sq += xyz_sq;
            sum.angular_sq += direction_deg.powi(2);
            for (s, d) in sum.residual_sum.iter_mut().zip(delta) {
                *s += d;
            }
            sum.maximum = sum.maximum.max(xyz_sq.sqrt());
        }
        self.report.compared += 1;
        point.signed_range_error_m = range_error;
        point.xyz_error_m = xyz_sq.sqrt();
        if range_error.abs() < crate::control_selection::CONTROL_ERROR_LIMIT_M {
            self.control_candidates.push(point.clone());
        }
        let range_bin = self
            .range_sums
            .entry(bin_index(range_error.abs(), &RANGE_ERROR_EDGES_M))
            .or_default();
        range_bin.0 += 1;
        range_bin.1 += range_error * range_error;
        if self.report.largest_range_errors.len() < MAX_OUTLIERS
            || self
                .report
                .largest_range_errors
                .last()
                .is_some_and(|p| range_error.abs() > p.signed_range_error_m.abs())
        {
            self.report.largest_range_errors.push(point.clone());
            self.report.largest_range_errors.sort_by(|a, b| {
                b.signed_range_error_m
                    .abs()
                    .total_cmp(&a.signed_range_error_m.abs())
            });
            self.report.largest_range_errors.truncate(MAX_OUTLIERS);
        }
        if self.report.largest_errors.len() < MAX_OUTLIERS
            || self
                .report
                .largest_errors
                .last()
                .is_some_and(|p| point.xyz_error_m > p.xyz_error_m)
        {
            self.report.largest_errors.push(point);
            self.report
                .largest_errors
                .sort_by(|a, b| b.xyz_error_m.total_cmp(&a.xyz_error_m));
            self.report.largest_errors.truncate(MAX_OUTLIERS);
        }
    }

    pub(crate) fn finish(mut self) -> ResidualReport {
        self.report.control_matches = crate::control_selection::select_controls(
            &self.report.largest_range_errors,
            &self.control_candidates,
        );
        self.report.control_points = self
            .report
            .control_matches
            .iter()
            .filter_map(|m| m.control.clone())
            .collect();
        self.report.control_selection_method = "Je Distanzextrem ein Kontrollpunkt aus derselben Stichprobe: Mittelpunktfehler <1 mm, gleiche Hemisphäre, Referenzdistanz maximal 20% verschieden. Kein 5x5-Fenster überlappt Extrem- oder bereits gewählte Kontrollfenster. Gleicher Slice bevorzugt, danach kleinste relative Distanzdifferenz, danach Rasterindex. Greedy in Reihenfolge der Extremfehler; fehlende Zuordnung bleibt null. Keine Auswahl nach Nachbarfehlern.";
        let total_squared_error: f64 = self.range_sums.values().map(|(_, squared)| squared).sum();
        for (index, (count, squared)) in self.range_sums {
            self.report.range_error_distribution.push(RangeErrorBin {
                absolute_error_lower_inclusive_m: RANGE_ERROR_EDGES_M[index],
                absolute_error_upper_exclusive_m: RANGE_ERROR_EDGES_M.get(index + 1).copied(),
                count,
                range_rms_m: (squared / count as f64).sqrt(),
                squared_error_fraction: if total_squared_error > 0.0 {
                    squared / total_squared_error
                } else {
                    0.0
                },
            });
        }
        for ((hemisphere, dimension, index), sum) in self.sums {
            let (name, edges) = match dimension {
                0 => ("reference_distance_m", DISTANCE_EDGES.as_slice()),
                1 => ("reference_elevation_deg", ELEVATION_EDGES.as_slice()),
                _ => ("reference_azimuth_from_y_deg", AZIMUTH_EDGES.as_slice()),
            };
            let count = sum.count as f64;
            self.report.bins.push(ResidualBin {
                hemisphere,
                dimension: name,
                lower_inclusive: edges[index],
                upper_exclusive: edges.get(index + 1).copied(),
                count: sum.count,
                signed_range_mean_m: sum.range_sum / count,
                range_rms_m: (sum.range_sq / count).sqrt(),
                radial_rms_m: (sum.radial_sq / count).sqrt(),
                tangential_rms_m: (sum.tangential_sq / count).sqrt(),
                xyz_rms_m: (sum.xyz_sq / count).sqrt(),
                direction_rms_deg: (sum.angular_sq / count).sqrt(),
                mean_xyz_residual_m: sum.residual_sum.map(|s| s / count),
                xyz_max_m: sum.maximum,
            });
        }
        self.report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn point(predicted: [f64; 3]) -> ResidualPoint {
        ResidualPoint {
            hemisphere: 0,
            slice_index: 0,
            raw_global_row: 0,
            raw_column: 0,
            reference_xyz_m: [0.0, 10.0, 0.0],
            predicted_xyz_m: predicted,
            signed_range_error_m: 0.0,
            xyz_error_m: 0.0,
        }
    }
    #[test]
    fn separates_radial_and_tangential_errors_and_counts_once() {
        let mut diagnostics = Diagnostics::default();
        diagnostics.observe(point([0.0, 11.0, 0.0]));
        diagnostics.observe(point([1.0, 10.0, 0.0]));
        let report = diagnostics.finish();
        assert_eq!(report.compared, 2);
        assert_eq!(report.bins.len(), 3);
        let bin = &report.bins[0];
        assert!((bin.radial_rms_m - 0.5_f64.sqrt()).abs() < 1e-12);
        assert!((bin.tangential_rms_m - 0.5_f64.sqrt()).abs() < 1e-12);
        assert_eq!(bin.xyz_rms_m, 1.0);
        assert_eq!(bin.lower_inclusive, 10.0);
    }
    #[test]
    fn bounds_outliers_and_rejects_undefined_directions() {
        let mut diagnostics = Diagnostics::default();
        for index in 0..30 {
            diagnostics.observe(point([0.0, 11.0 + index as f64, 0.0]));
        }
        diagnostics.observe(point([f64::NAN, 0.0, 0.0]));
        diagnostics.observe(point([0.0; 3]));
        let report = diagnostics.finish();
        assert_eq!(report.largest_errors.len(), MAX_OUTLIERS);
        assert_eq!(report.largest_range_errors.len(), MAX_OUTLIERS);
        assert_eq!(report.largest_errors[0].xyz_error_m, 30.0);
        assert_eq!(report.rejected_nonfinite_or_zero_range, 2);
        assert_eq!(bin_index(5.0, &DISTANCE_EDGES), 3);
    }
    #[test]
    fn range_ranking_is_independent_of_direction_and_energy_is_accounted_once() {
        let mut diagnostics = Diagnostics::default();
        diagnostics.observe(point([10.0, 0.0, 0.0]));
        diagnostics.observe(point([0.0, 9.8, 0.0]));
        diagnostics.observe(point([0.0, 10.003, 0.0]));
        let report = diagnostics.finish();
        assert_eq!(report.largest_errors[0].signed_range_error_m, 0.0);
        assert!((report.largest_range_errors[0].signed_range_error_m + 0.2).abs() < 1e-12);
        assert_eq!(
            report
                .range_error_distribution
                .iter()
                .map(|b| b.count)
                .sum::<usize>(),
            3
        );
        assert!(
            (report
                .range_error_distribution
                .iter()
                .map(|b| b.squared_error_fraction)
                .sum::<f64>()
                - 1.0)
                .abs()
                < 1e-12
        );
        assert_eq!(bin_index(0.005, &RANGE_ERROR_EDGES_M), 3);
    }
}
