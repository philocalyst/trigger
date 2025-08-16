use chrono::{DateTime, Datelike, Timelike, Utc};
use std::f64::consts::PI;

// Vec3 type alias
type Vec3 = [f64; 3];

// ---------- Utility functions ----------
fn clamp(x: f64, min_val: f64, max_val: f64) -> f64 {
    if x < min_val {
        min_val
    } else if x > max_val {
        max_val
    } else {
        x
    }
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len(v: Vec3) -> f64 {
    dot(v, v).sqrt()
}

fn norm(v: Vec3) -> Vec3 {
    let l = len(v);
    if l == 0.0 {
        [0.0, 0.0, 0.0]
    } else {
        [v[0] / l, v[1] / l, v[2] / l]
    }
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(v: Vec3, s: f64) -> Vec3 {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn exp(v: Vec3) -> Vec3 {
    [v[0].exp(), v[1].exp(), v[2].exp()]
}

// ---------- Constants ----------
const RAYLEIGH_SCATTER: [f64; 3] = [5.802e-6, 13.558e-6, 33.1e-6];
const MIE_SCATTER: f64 = 3.996e-6;
const MIE_ABSORB: f64 = 4.44e-6;
const OZONE_ABSORB: [f64; 3] = [0.65e-6, 1.881e-6, 0.085e-6];

const RAYLEIGH_SCALE_HEIGHT: f64 = 8e3;
const MIE_SCALE_HEIGHT: f64 = 1.2e3;

const GROUND_RADIUS: f64 = 6_360e3;
const TOP_RADIUS: f64 = 6_460e3;
const SUN_INTENSITY: f64 = 1.0;

const SAMPLES: usize = 32;
const FOV_DEG: f64 = 75.0;

const EXPOSURE: f64 = 25.0;
const GAMMA: f64 = 2.2;
const SUNSET_BIAS_STRENGTH: f64 = 0.1;

// ---------- Post-processing ----------
fn aces(color: Vec3) -> Vec3 {
    [
        {
            let c = color[0];
            let n = c * (2.51 * c + 0.03);
            let d = c * (2.43 * c + 0.59) + 0.14;
            (n / d).clamp(0.0, 1.0)
        },
        {
            let c = color[1];
            let n = c * (2.51 * c + 0.03);
            let d = c * (2.43 * c + 0.59) + 0.14;
            (n / d).clamp(0.0, 1.0)
        },
        {
            let c = color[2];
            let n = c * (2.51 * c + 0.03);
            let d = c * (2.43 * c + 0.59) + 0.14;
            (n / d).clamp(0.0, 1.0)
        },
    ]
}

fn apply_sunset_bias([r, g, b]: Vec3) -> Vec3 {
    let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let w = 1.0 / (1.0 + 2.0 * lum);
    let k = SUNSET_BIAS_STRENGTH;
    let rb = 1.0 + 0.5 * k * w;
    let gb = 1.0 - 0.5 * k * w;
    let bb = 1.0 + 1.0 * k * w;
    [r * rb, g * gb, b * bb]
}

// ---------- Phase functions ----------
fn rayleigh_phase(angle: f64) -> f64 {
    (3.0 * (1.0 + angle.cos().powi(2))) / (16.0 * PI)
}

fn mie_phase(angle: f64) -> f64 {
    let g = 0.8;
    let scale = 3.0 / (8.0 * PI);
    let num = (1.0 - g * g) * (1.0 + angle.cos().powi(2));
    let denom = (2.0 + g * g) * (1.0 + g * g - 2.0 * g * angle.cos()).powf(1.5);
    scale * num / denom
}

// ---------- Geometry ----------
fn intersect_sphere(p: Vec3, d: Vec3, r: f64) -> Option<f64> {
    let b = dot(p, d);
    let c = dot(p, p) - r * r;
    let discr = b * b - c;
    if discr < 0.0 {
        return None;
    }
    let t = -b - discr.sqrt();
    if t < 0.0 {
        Some(-b + discr.sqrt())
    } else {
        Some(t)
    }
}

// ---------- Optical depth ----------
fn compute_transmittance(height: f64, angle: f64) -> Vec3 {
    let ray_origin: Vec3 = [0.0, GROUND_RADIUS + height, 0.0];
    let ray_direction: Vec3 = [angle.sin(), angle.cos(), 0.0];

    let distance = match intersect_sphere(ray_origin, ray_direction, TOP_RADIUS) {
        Some(d) => d,
        None => return [1.0, 1.0, 1.0],
    };

    let segment_length = distance / SAMPLES as f64;
    let mut t = 0.5 * segment_length;

    let mut od_rayleigh = 0.0;
    let mut od_mie = 0.0;
    let mut od_ozone = 0.0;

    for _ in 0..SAMPLES {
        let pos = add(ray_origin, scale(ray_direction, t));
        let h = len(pos) - GROUND_RADIUS;

        let d_r = (-h / RAYLEIGH_SCALE_HEIGHT).exp();
        let d_m = (-h / MIE_SCALE_HEIGHT).exp();

        od_rayleigh += d_r * segment_length;
        let ozone_density = 1.0 - (h - 25e3).abs() / 15e3;
        let ozone_density = ozone_density.clamp(0.0, 1.0);
        od_ozone += ozone_density * segment_length;
        od_mie += d_m * segment_length;

        t += segment_length;
    }

    let tau_r = [
        RAYLEIGH_SCATTER[0] * od_rayleigh,
        RAYLEIGH_SCATTER[1] * od_rayleigh,
        RAYLEIGH_SCATTER[2] * od_rayleigh,
    ];
    let tau_m = [MIE_ABSORB * od_mie; 3];
    let tau_o = [
        OZONE_ABSORB[0] * od_ozone,
        OZONE_ABSORB[1] * od_ozone,
        OZONE_ABSORB[2] * od_ozone,
    ];

    exp([
        -(tau_r[0] + tau_m[0] + tau_o[0]),
        -(tau_r[1] + tau_m[1] + tau_o[1]),
        -(tau_r[2] + tau_m[2] + tau_o[2]),
    ])
}

// ---------- Solar position ----------
fn julian_day(dt: DateTime<Utc>) -> f64 {
    let year = dt.year();
    let month = dt.month() as i32;
    let day = dt.day() as i32;
    let hour = dt.hour() as f64 + dt.minute() as f64 / 60.0 + dt.second() as f64 / 3600.0;

    let mut y = year;
    let mut m = month;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = (y as f64 / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();

    (365.25 * (y as f64 + 4716.0)).floor() + (30.6001 * (m as f64 + 1.0)).floor() + day as f64 + b
        - 1524.5
        + hour / 24.0
}

fn sun_direction(lat: f64, lon: f64, dt: DateTime<Utc>) -> Vec3 {
    let jd = julian_day(dt);
    let d = jd - 2451545.0;

    let g = (357.529 + 0.98560028 * d).to_radians();
    let q = (280.459 + 0.98564736 * d).to_radians();
    let l = (q.to_degrees() + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).to_radians();

    let e = (23.439 - 0.00000036 * d).to_radians();

    let ra = (l.sin() * e.cos()).atan2(l.cos());
    let dec = (l.sin() * e.sin()).asin();

    let gmst = (18.697374558 + 24.06570982441908 * d).rem_euclid(24.0);
    let lst = (gmst * 15.0 + lon).to_radians();

    let ha = lst - ra;

    let lat_rad = lat.to_radians();
    let alt = (lat_rad.sin() * dec.sin() + lat_rad.cos() * dec.cos() * ha.cos()).asin();
    let az = (ha.sin()).atan2(lat_rad.cos() * dec.sin() - lat_rad.sin() * dec.cos() * ha.cos());

    // Convert to renderer coordinates (Y = up)
    let x = alt.cos() * az.cos();
    let y = alt.sin();
    let z = alt.cos() * az.sin();

    norm([x, y, z])
}

// ---------- Main renderer ----------
pub fn render_gradient(lat: f64, lon: f64, dt: DateTime<Utc>) -> (String, [u8; 3], [u8; 3]) {
    let camera_position: Vec3 = [0.0, GROUND_RADIUS, 0.0];
    let sun_dir = sun_direction(lat, lon, dt);

    let focal_z = 1.0 / ((FOV_DEG * 0.5 * PI) / 180.0).tan();

    let mut stops: Vec<(f64, [u8; 3])> = Vec::new();

    for i in 0..SAMPLES {
        let s = i as f64 / (SAMPLES as f64 - 1.0);
        let view_direction = norm([0.0, s, focal_z]);

        let mut inscattered = [0.0, 0.0, 0.0];

        if let Some(t_exit_top) = intersect_sphere(camera_position, view_direction, TOP_RADIUS) {
            if t_exit_top > 0.0 {
                let ray_origin = camera_position;
                let segment_length = t_exit_top / SAMPLES as f64;
                let mut t_ray = segment_length * 0.5;

                let ray_origin_radius = len(ray_origin);
                let is_ray_pointing_downward =
                    dot(ray_origin, view_direction) / ray_origin_radius < 0.0;
                let start_height = ray_origin_radius - GROUND_RADIUS;
                let start_ray_cos = clamp(
                    dot(
                        [
                            ray_origin[0] / ray_origin_radius,
                            ray_origin[1] / ray_origin_radius,
                            ray_origin[2] / ray_origin_radius,
                        ],
                        view_direction,
                    ),
                    -1.0,
                    1.0,
                );
                let start_ray_angle = start_ray_cos.abs().acos();
                let transmittance_camera_to_space =
                    compute_transmittance(start_height, start_ray_angle);

                for _ in 0..SAMPLES {
                    let sample_pos = add(ray_origin, scale(view_direction, t_ray));
                    let sample_radius = len(sample_pos);
                    let up_unit = [
                        sample_pos[0] / sample_radius,
                        sample_pos[1] / sample_radius,
                        sample_pos[2] / sample_radius,
                    ];
                    let sample_height = sample_radius - GROUND_RADIUS;

                    let view_cos = clamp(dot(up_unit, view_direction), -1.0, 1.0);
                    let sun_cos = clamp(dot(up_unit, sun_dir), -1.0, 1.0);
                    let view_angle = view_cos.abs().acos();
                    let sun_angle = sun_cos.acos();

                    let transmittance_to_space = compute_transmittance(sample_height, view_angle);
                    let mut transmittance_camera_to_sample = [0.0, 0.0, 0.0];
                    for k in 0..3 {
                        transmittance_camera_to_sample[k] = if is_ray_pointing_downward {
                            transmittance_to_space[k] / transmittance_camera_to_space[k]
                        } else {
                            transmittance_camera_to_space[k] / transmittance_to_space[k]
                        };
                    }

                    let transmittance_light = compute_transmittance(sample_height, sun_angle);

                    let optical_density_ray = (-sample_height / RAYLEIGH_SCALE_HEIGHT).exp();
                    let optical_density_mie = (-sample_height / MIE_SCALE_HEIGHT).exp();
                    let sun_view_cos = clamp(dot(sun_dir, view_direction), -1.0, 1.0);
                    let sun_view_angle = sun_view_cos.acos();
                    let phase_r = rayleigh_phase(sun_view_angle);
                    let phase_m = mie_phase(sun_view_angle);

                    let mut scattered_rgb = [0.0, 0.0, 0.0];
                    for k in 0..3 {
                        let rayleigh_term = RAYLEIGH_SCATTER[k] * optical_density_ray * phase_r;
                        let mie_term = MIE_SCATTER * optical_density_mie * phase_m;
                        scattered_rgb[k] = transmittance_light[k] * (rayleigh_term + mie_term);
                    }

                    for k in 0..3 {
                        inscattered[k] +=
                            transmittance_camera_to_sample[k] * scattered_rgb[k] * segment_length;
                    }

                    t_ray += segment_length;
                }

                for k in 0..3 {
                    inscattered[k] *= SUN_INTENSITY;
                }
            }
        }

        let mut color = inscattered;
        for k in 0..3 {
            color[k] *= EXPOSURE;
        }
        color = apply_sunset_bias(color);
        color = aces(color);
        for k in 0..3 {
            color[k] = color[k].powf(1.0 / GAMMA);
        }
        let rgb = [
            (clamp(color[0], 0.0, 1.0) * 255.0).round() as u8,
            (clamp(color[1], 0.0, 1.0) * 255.0).round() as u8,
            (clamp(color[2], 0.0, 1.0) * 255.0).round() as u8,
        ];

        let percent = (1.0 - s) * 100.0;
        stops.push((percent, rgb));
    }

    stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

    let color_stops: Vec<String> = stops
        .iter()
        .map(|(percent, rgb)| format!("rgb({}, {}, {}) {:.2}%", rgb[0], rgb[1], rgb[2], percent))
        .collect();

    let gradient = format!("linear-gradient(to bottom, {})", color_stops.join(", "));

    (gradient, stops.first().unwrap().1, stops.last().unwrap().1)
}

use colorgrad::{CatmullRomGradient, Color, Gradient, GradientBuilder};
use eyre::{Result, WrapErr};
use image::{imageops::FilterType, DynamicImage, GenericImageView, Rgba, RgbaImage};
use imageproc::filter::gaussian_blur_f32;
use std::path::Path;

pub fn gradiant_from_image(img: DynamicImage, output_path: &Path) -> Result<()> {
    // Step 1: Downsample to capture coarse color distribution
    let small = image::imageops::resize(&img, 50, 50, FilterType::Triangle);

    // Step 2: Apply Gaussian blur to smooth transitions
    let blurred = gaussian_blur_f32(&small, 5.0);

    // Step 3: Extract weighted average colors by row (vertical distribution)
    let mut colors = Vec::new();
    for y in 0..blurred.height() {
        let mut r_sum = 0u64;
        let mut g_sum = 0u64;
        let mut b_sum = 0u64;
        let mut count = 0u64;

        for x in 0..blurred.width() {
            let px = blurred.get_pixel(x, y);
            r_sum += px[0] as u64;
            g_sum += px[1] as u64;
            b_sum += px[2] as u64;
            count += 1;
        }

        if count > 0 {
            let r = (r_sum / count) as u8;
            let g = (g_sum / count) as u8;
            let b = (b_sum / count) as u8;
            colors.push(Color::from_rgba8(r, g, b, 255));
        }
    }

    // Step 4: Build a smooth gradient from sampled row colors
    let grad = GradientBuilder::new()
        .colors(&colors)
        .build::<CatmullRomGradient>()
        .wrap_err("Failed to build gradient")?;

    // Step 5: Render gradient to final image
    let width = 800;
    let height = 600;
    let mut out: RgbaImage = RgbaImage::new(width, height);

    for y in 0..height {
        let t = y as f32 / height as f32; // vertical mapping
        let c = grad.at(t).to_rgba8();
        for x in 0..width {
            out.put_pixel(x, y, Rgba(c));
        }
    }

    out.save(output_path)
        .wrap_err(format!("Failed to save output: {}", output_path.display()))?;

    println!("✅ Saved gradient to {}", output_path.display());

    Ok(())
}
