//! Zweck: Richtungsfehler diagnostisch mit getrennten Anpassungs-/Prüfslices untersuchen.
//! Hardware: RTC360 / Windows-PC. Autor: Codex für Johann Gerner.
use serde::Serialize;

const MAX_PARAMETERS: usize = 6;
const PIVOT_EPSILON: f64 = 1e-12;
const ARCSECONDS_PER_DEGREE: f64 = 3600.0;
type Vector = [f64; 3];

fn dot(a: Vector, b: Vector) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}
fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: Vector) -> Vector {
    let length = dot(a, a).sqrt();
    a.map(|v| v / length)
}

struct Observation {
    training: bool,
    hemisphere: usize,
    elevation: f64,
    range: f64,
    reference: Vector,
    direction: Vector,
    across: Vector,
    along: Vector,
}

impl Observation {
    fn design(&self, profile: bool) -> [[f64; MAX_PARAMETERS]; 2] {
        if profile {
            let (s, c) = self.elevation.sin_cos();
            [[1.0, s, c, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0, s, c]]
        } else {
            // (omega × Richtung) · Tangente = omega · (Richtung × Tangente).
            [self.across, self.along].map(|t| {
                let v = cross(self.direction, t);
                [v[0], v[1], v[2], 0.0, 0.0, 0.0]
            })
        }
    }
    fn target(&self) -> [f64; 2] {
        let reference = unit(self.reference);
        [dot(reference, self.across), dot(reference, self.along)]
    }
}

#[derive(Default)]
pub(crate) struct DirectionProbe {
    observations: Vec<Observation>,
    rejected: usize,
}

#[derive(Default, Serialize)]
pub struct DirectionReport {
    pub method: &'static str,
    pub production_correction: bool,
    pub rejected: usize,
    pub models: Vec<ModelReport>,
}

#[derive(Serialize)]
pub struct ModelReport {
    pub model: &'static str,
    pub fitted_on_current_setup: bool,
    pub coefficients_rad: Option<Vec<f64>>,
    pub groups: Vec<Metrics>,
}

#[derive(Serialize)]
pub struct Metrics {
    pub partition: &'static str,
    pub hemisphere: usize,
    pub count: usize,
    pub baseline_direction_rms_arcsec: f64,
    pub fitted_direction_rms_arcsec: f64,
    pub baseline_xyz_rms_m: f64,
    pub fitted_xyz_rms_m: f64,
    pub fitted_xyz_max_m: f64,
}

// Kleine Normalgleichungen mit relativer Rangprüfung; keine Regularisierung.
fn solve(
    mut matrix: [[f64; MAX_PARAMETERS]; MAX_PARAMETERS],
    mut rhs: [f64; MAX_PARAMETERS],
    n: usize,
) -> Option<Vec<f64>> {
    let scale = matrix.iter().flatten().fold(0.0_f64, |a, b| a.max(b.abs()));
    if scale == 0.0 {
        return None;
    }
    for column in 0..n {
        let pivot = (column..n)
            .max_by(|&a, &b| matrix[a][column].abs().total_cmp(&matrix[b][column].abs()))?;
        if matrix[pivot][column].abs() <= scale * PIVOT_EPSILON {
            return None;
        }
        matrix.swap(column, pivot);
        rhs.swap(column, pivot);
        let divisor = matrix[column][column];
        for value in &mut matrix[column][column..n] {
            *value /= divisor;
        }
        rhs[column] /= divisor;
        for row in 0..n {
            if row == column {
                continue;
            }
            let factor = matrix[row][column];
            let pivot_row = matrix[column];
            for (value, pivot_value) in matrix[row][column..n].iter_mut().zip(&pivot_row[column..n])
            {
                *value -= factor * pivot_value;
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    rhs[..n]
        .iter()
        .all(|v| v.is_finite())
        .then(|| rhs[..n].to_vec())
}

impl DirectionProbe {
    pub(crate) fn observe(
        &mut self,
        slice: usize,
        hemisphere: usize,
        azimuth: f64,
        elevation: f64,
        range: f64,
        reference: Vector,
    ) {
        if !azimuth.is_finite()
            || !elevation.is_finite()
            || !range.is_finite()
            || range <= 0.0
            || reference.iter().any(|v| !v.is_finite())
            || dot(reference, reference) <= 0.0
        {
            self.rejected += 1;
            return;
        }
        let (sa, ca) = azimuth.sin_cos();
        let (se, ce) = elevation.sin_cos();
        self.observations.push(Observation {
            training: slice.is_multiple_of(2),
            hemisphere,
            elevation,
            range,
            reference,
            direction: [ce * sa, ce * ca, se],
            across: [ca, -sa, 0.0],
            along: [-se * sa, -se * ca, ce],
        });
    }

    pub(crate) fn finish(self, frozen_profile: Option<[f64; MAX_PARAMETERS]>) -> DirectionReport {
        let models: Vec<_> = [false, true, true]
            .into_iter()
            .enumerate()
            .filter(|(index, _)| *index < 2 || frozen_profile.is_some())
            .map(|(index, profile)| {
                let frozen = index == 2;
                let n = if profile { MAX_PARAMETERS } else { 3 };
                let mut matrix = [[0.0; MAX_PARAMETERS]; MAX_PARAMETERS];
                let mut rhs = [0.0; MAX_PARAMETERS];
                for observation in self.observations.iter().filter(|o| o.training && !frozen) {
                    for (row, target) in observation
                        .design(profile)
                        .into_iter()
                        .zip(observation.target())
                    {
                        for a in 0..n {
                            rhs[a] += row[a] * target;
                            for b in 0..n {
                                matrix[a][b] += row[a] * row[b];
                            }
                        }
                    }
                }
                let coefficients = if frozen {
                    frozen_profile.map(|p| p.to_vec())
                } else {
                    solve(matrix, rhs, n)
                };
                let mut groups = Vec::new();
                if let Some(parameters) = &coefficients {
                    for training in [true, false] {
                        for hemisphere in 0..2 {
                            let mut angles = [0.0; 2];
                            let mut distances = [0.0; 2];
                            let mut maximum = 0.0_f64;
                            let mut count = 0;
                            for o in self
                                .observations
                                .iter()
                                .filter(|o| o.training == training && o.hemisphere == hemisphere)
                            {
                                let correction = o.design(profile).map(|row| {
                                    row.iter().zip(parameters).map(|(a, b)| a * b).sum::<f64>()
                                });
                                let corrected = unit(std::array::from_fn(|i| {
                                    o.direction[i]
                                        + correction[0] * o.across[i]
                                        + correction[1] * o.along[i]
                                }));
                                let reference_direction = unit(o.reference);
                                for (index, direction) in
                                    [o.direction, corrected].into_iter().enumerate()
                                {
                                    let cp = cross(direction, reference_direction);
                                    let angle = dot(cp, cp)
                                        .sqrt()
                                        .atan2(dot(direction, reference_direction));
                                    angles[index] += angle * angle;
                                    let delta = std::array::from_fn(|i| {
                                        o.range * direction[i] - o.reference[i]
                                    });
                                    let squared = dot(delta, delta);
                                    distances[index] += squared;
                                    if index == 1 {
                                        maximum = maximum.max(squared.sqrt());
                                    }
                                }
                                count += 1;
                            }
                            if count > 0 {
                                let angle_rms = angles.map(|v| {
                                    (v / count as f64).sqrt().to_degrees() * ARCSECONDS_PER_DEGREE
                                });
                                let xyz_rms = distances.map(|v| (v / count as f64).sqrt());
                                groups.push(Metrics {
                                    partition: if frozen && training {
                                        "external_validation_even_slices"
                                    } else if frozen {
                                        "external_validation_odd_slices"
                                    } else if training {
                                        "training_even_slices"
                                    } else {
                                        "held_out_odd_slices"
                                    },
                                    hemisphere,
                                    count,
                                    baseline_direction_rms_arcsec: angle_rms[0],
                                    fitted_direction_rms_arcsec: angle_rms[1],
                                    baseline_xyz_rms_m: xyz_rms[0],
                                    fitted_xyz_rms_m: xyz_rms[1],
                                    fitted_xyz_max_m: maximum,
                                });
                            }
                        }
                    }
                }
                ModelReport {
                    model: if frozen {
                        "frozen_external_profile"
                    } else if profile {
                        "profile_tangents_1_sin_el_cos_el"
                    } else {
                        "small_rigid_rotation_xyz"
                    },
                    coefficients_rad: coefficients,
                    fitted_on_current_setup: !frozen,
                    groups,
                }
            })
            .collect();
        DirectionReport {
            method: "Nur Diagnose: Referenz mit transponiertem XML-Tilt zurückgedreht. Anpassung auf geraden, Prüfung auf ungeraden Slice-Indizes (ab 0), beide Hemisphären gemeinsam. Gleiche Punktgewichte; keine Ausreißerentfernung. Profilkoeffizienten: quer [1,sin(el),cos(el)], längs [1,sin(el),cos(el)]. Tangentiale Kleinstquadrate, Richtung danach normiert, Rohdistanz unverändert. Prüfslices sind kein unabhängiger Standpunkt und keine Kalibrierfreigabe.",
            production_correction: false,
            rejected: self.rejected,
            models,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_out_data_cannot_change_fit() {
        let mut probe = DirectionProbe::default();
        for slice in 0..4 {
            for index in 0..100 {
                let az = index as f64 * 0.03;
                let el = index as f64 * 0.05;
                let u = [el.cos() * az.sin(), el.cos() * az.cos(), el.sin()];
                let t = [az.cos(), -az.sin(), 0.0];
                let error = if slice % 2 == 0 { 0.001 } else { 0.003 };
                let reference = unit(std::array::from_fn(|i| u[i] + error * t[i])).map(|v| v * 4.0);
                probe.observe(slice, index % 2, az, el, 4.0, reference);
            }
        }
        let report = probe.finish(Some([0.0; MAX_PARAMETERS]));
        let profile = &report.models[1];
        let coefficients = profile.coefficients_rad.as_ref().unwrap();
        assert!((coefficients[0] - 0.001).abs() < 1e-8);
        assert!(coefficients[1..].iter().all(|v| v.abs() < 1e-10));
        assert!(profile.groups[0].fitted_xyz_rms_m < 1e-8);
        assert!(profile.groups[2].fitted_xyz_rms_m > 0.007);
        assert!(!report.production_correction);
        let frozen = &report.models[2];
        assert!(!frozen.fitted_on_current_setup);
        assert_eq!(
            frozen.coefficients_rad.as_ref().unwrap(),
            &[0.0; MAX_PARAMETERS]
        );
        assert!(
            frozen
                .groups
                .iter()
                .all(|g| (g.baseline_xyz_rms_m - g.fitted_xyz_rms_m).abs() < 1e-12)
        );
    }
    #[test]
    fn rigid_rotation_recovers_axes_and_signs() {
        let mut probe = DirectionProbe::default();
        let rotation = [0.0002, -0.0004, 0.0001];
        for slice in 0..4 {
            for index in 0..100 {
                let az = index as f64 * 0.03;
                let el = index as f64 * 0.05;
                let direction = [el.cos() * az.sin(), el.cos() * az.cos(), el.sin()];
                let change = cross(rotation, direction);
                let reference =
                    unit(std::array::from_fn(|i| direction[i] + change[i])).map(|v| v * 10.0);
                probe.observe(slice, index % 2, az, el, 10.0, reference);
            }
        }
        let report = probe.finish(None);
        let model = &report.models[0];
        for (actual, expected) in model
            .coefficients_rad
            .as_ref()
            .unwrap()
            .iter()
            .zip(rotation)
        {
            assert!((actual - expected).abs() < 1e-9);
        }
        assert!(model.groups.iter().all(|g| g.fitted_xyz_rms_m < 1e-8));
    }
    #[test]
    fn singular_and_invalid_input_are_reported() {
        assert!(
            solve(
                [[0.0; MAX_PARAMETERS]; MAX_PARAMETERS],
                [0.0; MAX_PARAMETERS],
                3
            )
            .is_none()
        );
        let mut probe = DirectionProbe::default();
        probe.observe(0, 0, 0.0, 0.0, 1.0, [0.0; 3]);
        let report = probe.finish(None);
        assert_eq!(report.rejected, 1);
        assert!(
            report
                .models
                .iter()
                .all(|m| m.coefficients_rad.is_none() && m.groups.is_empty())
        );
    }
}
