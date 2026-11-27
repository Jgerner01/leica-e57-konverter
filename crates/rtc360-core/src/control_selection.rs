//! Zweck: Distanzähnliche Kontrollpunkte ohne überlappende 5x5-Fenster auswählen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use crate::residuals::ResidualPoint;
use serde::Serialize;

pub(crate) const CONTROL_ERROR_LIMIT_M: f64 = 0.001;
const MAX_DISTANCE_FRACTION: f64 = 0.2;
const WINDOW_SIZE: usize = 5;

#[derive(Serialize)]
pub struct ControlMatch {
    pub extreme: ResidualPoint,
    pub control: Option<ResidualPoint>,
    pub relative_distance_difference: Option<f64>,
    pub same_slice: bool,
}

fn distance(point: &ResidualPoint) -> f64 {
    point
        .reference_xyz_m
        .iter()
        .map(|v| v * v)
        .sum::<f64>()
        .sqrt()
}

fn overlaps(a: &ResidualPoint, b: &ResidualPoint) -> bool {
    a.raw_global_row.abs_diff(b.raw_global_row) < WINDOW_SIZE
        && a.raw_column.abs_diff(b.raw_column) < WINDOW_SIZE
}

pub(crate) fn select_controls(
    extremes: &[ResidualPoint],
    candidates: &[ResidualPoint],
) -> Vec<ControlMatch> {
    let mut chosen: Vec<ResidualPoint> = Vec::new();
    extremes
        .iter()
        .map(|extreme| {
            let range = distance(extreme);
            let best = candidates
                .iter()
                .filter_map(|candidate| {
                    if candidate.signed_range_error_m.abs() >= CONTROL_ERROR_LIMIT_M
                        || candidate.hemisphere != extreme.hemisphere
                        || extremes
                            .iter()
                            .chain(&chosen)
                            .any(|p| overlaps(p, candidate))
                    {
                        return None;
                    }
                    let difference = (distance(candidate) - range).abs() / range;
                    (difference.is_finite() && difference <= MAX_DISTANCE_FRACTION)
                        .then_some((candidate, difference))
                })
                .min_by(|(a, da), (b, db)| {
                    (a.slice_index != extreme.slice_index)
                        .cmp(&(b.slice_index != extreme.slice_index))
                        .then_with(|| da.total_cmp(db))
                        .then_with(|| {
                            (a.raw_global_row, a.raw_column).cmp(&(b.raw_global_row, b.raw_column))
                        })
                });
            let control = best.map(|(p, _)| p.clone());
            let same_slice = control
                .as_ref()
                .is_some_and(|p| p.slice_index == extreme.slice_index);
            if let Some(point) = &control {
                chosen.push(point.clone());
            }
            ControlMatch {
                extreme: extreme.clone(),
                control,
                relative_distance_difference: best.map(|(_, d)| d),
                same_slice,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn point(row: usize, range: f64) -> ResidualPoint {
        ResidualPoint {
            hemisphere: 0,
            slice_index: 0,
            raw_global_row: row,
            raw_column: 10,
            reference_xyz_m: [range, 0.0, 0.0],
            predicted_xyz_m: [range, 0.0, 0.0],
            signed_range_error_m: 0.0,
            xyz_error_m: 0.0,
        }
    }
    #[test]
    fn controls_respect_distance_error_and_window_exclusion() {
        let extreme = point(10, 10.0);
        let mut bad_error = point(30, 10.0);
        bad_error.signed_range_error_m = CONTROL_ERROR_LIMIT_M;
        let candidates = [point(12, 10.0), point(20, 13.0), bad_error, point(40, 10.1)];
        let result = select_controls(&[extreme], &candidates);
        assert_eq!(result[0].control.as_ref().unwrap().raw_global_row, 40);
    }
    #[test]
    fn matching_keeps_hemisphere_and_prefers_same_slice() {
        let extreme = point(10, 10.0);
        let mut other_hemisphere = point(30, 10.0);
        other_hemisphere.hemisphere = 1;
        let mut other_slice = point(40, 10.0);
        other_slice.slice_index = 1;
        let result = select_controls(
            &[extreme],
            &[other_hemisphere, other_slice, point(50, 10.1)],
        );
        assert_eq!(result[0].control.as_ref().unwrap().raw_global_row, 50);
        assert!(result[0].same_slice);
    }
    #[test]
    fn controls_are_not_reused_and_missing_match_remains_visible() {
        let result = select_controls(&[point(10, 10.0), point(100, 10.0)], &[point(50, 10.0)]);
        assert!(result[0].control.is_some());
        assert!(result[1].control.is_none());
    }
}
