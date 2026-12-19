//! Lightweight, opt-in performance instrumentation (`--features perf-metrics`) and
//! offline microbenchmarks for DSMaster's hot paths.
//!
//! When the `perf-metrics` feature is disabled, every runtime hook compiles away to a
//! zero-sized no-op with no `Instant::now()` calls or allocations.
//!
//! Run offline CPU kernel benchmarks at release optimization level with:
//! ```bash
//! cargo test --profile profiling -- --ignored --nocapture perf_bench
//! ```
//!
//! Run live runtime telemetry with:
//! ```bash
//! RUST_LOG=info cargo run --profile profiling --features perf-metrics
//! ```

#[cfg(any(feature = "perf-metrics", test))]
use std::time::{Duration, Instant};

#[cfg(feature = "perf-metrics")]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(feature = "perf-metrics")]
use tracing::info;

/// How often each subsystem emits a summary line when `perf-metrics` is enabled.
#[cfg(feature = "perf-metrics")]
const REPORT_INTERVAL: Duration = Duration::from_secs(5);

/// Fixed-size, allocation-free microsecond latency histogram.
///
/// Bucket resolution:
/// - `0..100` µs: 1 µs buckets (`0..100`)
/// - `100..1_000` µs: 10 µs buckets (`100..190`)
/// - `1_000..10_000` µs: 100 µs buckets (`190..280`)
/// - `10_000..100_000` µs: 1 ms buckets (`280..370`)
/// - `100_000..1_000_000` µs: 10 ms buckets (`370..460`)
/// - `>= 1_000_000` µs: overflow bucket (`460`)
#[cfg(any(feature = "perf-metrics", test))]
pub(crate) struct LatencyHist {
    buckets: [u32; 461],
    count: u64,
    sum_us: u64,
    min_us: u64,
    max_us: u64,
}

#[cfg(any(feature = "perf-metrics", test))]
impl LatencyHist {
    pub(crate) const fn new() -> Self {
        Self {
            buckets: [0; 461],
            count: 0,
            sum_us: 0,
            min_us: u64::MAX,
            max_us: 0,
        }
    }

    #[inline]
    pub(crate) fn record_us(&mut self, us: u64) {
        let idx = Self::bucket_index(us);
        self.buckets[idx] = self.buckets[idx].saturating_add(1);
        self.count += 1;
        self.sum_us = self.sum_us.saturating_add(us);
        if us < self.min_us {
            self.min_us = us;
        }
        if us > self.max_us {
            self.max_us = us;
        }
    }

    #[inline]
    #[allow(dead_code)]
    pub(crate) fn record_duration(&mut self, d: Duration) {
        self.record_us(d.as_micros().min(u64::MAX as u128) as u64);
    }

    #[inline]
    pub(crate) fn count(&self) -> u64 {
        self.count
    }

    #[inline]
    #[allow(dead_code)]
    pub(crate) fn min_us(&self) -> u64 {
        if self.count == 0 { 0 } else { self.min_us }
    }

    #[inline]
    pub(crate) fn max_us(&self) -> u64 {
        self.max_us
    }

    #[inline]
    #[allow(dead_code)]
    pub(crate) fn mean_us(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.sum_us as f64 / self.count as f64
        }
    }

    /// Approximate upper bound (in µs) for quantile `q` in `[0.0, 1.0]`.
    pub(crate) fn quantile_us(&self, q: f64) -> u64 {
        if self.count == 0 {
            return 0;
        }
        let target = ((self.count as f64 * q.clamp(0.0, 1.0)).ceil() as u64).max(1);
        let mut seen = 0u64;
        for (i, &c) in self.buckets.iter().enumerate() {
            seen += c as u64;
            if seen >= target {
                return Self::bucket_upper_us(i).min(self.max_us);
            }
        }
        self.max_us
    }

    pub(crate) fn reset(&mut self) {
        self.buckets.fill(0);
        self.count = 0;
        self.sum_us = 0;
        self.min_us = u64::MAX;
        self.max_us = 0;
    }

    #[inline]
    fn bucket_index(us: u64) -> usize {
        if us < 100 {
            us as usize
        } else if us < 1_000 {
            100 + ((us - 100) / 10) as usize
        } else if us < 10_000 {
            190 + ((us - 1_000) / 100) as usize
        } else if us < 100_000 {
            280 + ((us - 10_000) / 1_000) as usize
        } else if us < 1_000_000 {
            370 + ((us - 100_000) / 10_000) as usize
        } else {
            460
        }
    }

    #[inline]
    fn bucket_upper_us(idx: usize) -> u64 {
        if idx < 100 {
            idx as u64
        } else if idx < 190 {
            100 + (idx as u64 - 100 + 1) * 10
        } else if idx < 280 {
            1_000 + (idx as u64 - 190 + 1) * 100
        } else if idx < 370 {
            10_000 + (idx as u64 - 280 + 1) * 1_000
        } else if idx < 460 {
            100_000 + (idx as u64 - 370 + 1) * 10_000
        } else {
            1_000_000
        }
    }
}

// ============================================================================
// 1. HID / Emulation session loop (`ds-io-*`)
// ============================================================================

#[cfg(feature = "perf-metrics")]
pub(crate) struct SessionPerf {
    session_id: u64,
    window_start: Instant,
    proc_hist: LatencyHist,
    out_write_hist: LatencyHist,
    bt_mic_pkts: u64,
}

#[cfg(not(feature = "perf-metrics"))]
pub(crate) struct SessionPerf;

impl SessionPerf {
    #[inline(always)]
    pub(crate) fn new(_session_id: u64) -> Self {
        #[cfg(feature = "perf-metrics")]
        {
            Self {
                session_id: _session_id,
                window_start: Instant::now(),
                proc_hist: LatencyHist::new(),
                out_write_hist: LatencyHist::new(),
                bt_mic_pkts: 0,
            }
        }
        #[cfg(not(feature = "perf-metrics"))]
        {
            Self
        }
    }

    #[inline(always)]
    pub(crate) fn mark(&self) -> PerfStamp {
        PerfStamp::now()
    }

    #[inline(always)]
    pub(crate) fn record_bt_mic_pkt(&mut self) {
        #[cfg(feature = "perf-metrics")]
        {
            self.bt_mic_pkts += 1;
        }
    }

    #[inline(always)]
    pub(crate) fn record_output_write(&mut self, _start: PerfStamp) {
        #[cfg(feature = "perf-metrics")]
        {
            self.out_write_hist.record_duration(_start.elapsed());
        }
    }

    #[inline(always)]
    pub(crate) fn record_report(&mut self, _start: PerfStamp) {
        #[cfg(feature = "perf-metrics")]
        {
            self.proc_hist.record_duration(_start.elapsed());
            let elapsed = self.window_start.elapsed();
            if elapsed >= REPORT_INTERVAL {
                let secs = elapsed.as_secs_f64().max(1e-6);
                let hz = self.proc_hist.count() as f64 / secs;
                info!(
                    target: "dsmaster::perf",
                    subsystem = "ds-io",
                    session_id = self.session_id,
                    reports = self.proc_hist.count(),
                    hz = format_args!("{hz:.1}"),
                    proc_p50_us = self.proc_hist.quantile_us(0.50),
                    proc_p95_us = self.proc_hist.quantile_us(0.95),
                    proc_p99_us = self.proc_hist.quantile_us(0.99),
                    proc_max_us = self.proc_hist.max_us(),
                    out_writes = self.out_write_hist.count(),
                    out_p99_us = self.out_write_hist.quantile_us(0.99),
                    out_max_us = self.out_write_hist.max_us(),
                    bt_mic_pkts = self.bt_mic_pkts,
                    "perf summary"
                );
                self.proc_hist.reset();
                self.out_write_hist.reset();
                self.bt_mic_pkts = 0;
                self.window_start = Instant::now();
            }
        }
    }
}

// ============================================================================
// 2. Bluetooth audio & haptics worker (`bt_audio.rs`)
// ============================================================================

#[cfg(feature = "perf-metrics")]
pub(crate) struct BtAudioPerf {
    window_start: Instant,
    tick_hist: LatencyHist,
    overruns: u64,
    ring_trims: u64,
    ring_underruns: u64,
}

#[cfg(not(feature = "perf-metrics"))]
pub(crate) struct BtAudioPerf;

impl BtAudioPerf {
    #[inline(always)]
    pub(crate) fn new() -> Self {
        #[cfg(feature = "perf-metrics")]
        {
            Self {
                window_start: Instant::now(),
                tick_hist: LatencyHist::new(),
                overruns: 0,
                ring_trims: 0,
                ring_underruns: 0,
            }
        }
        #[cfg(not(feature = "perf-metrics"))]
        {
            Self
        }
    }

    #[inline(always)]
    pub(crate) fn mark(&self) -> PerfStamp {
        PerfStamp::now()
    }

    #[inline(always)]
    pub(crate) fn record_ring_trim(&mut self) {
        #[cfg(feature = "perf-metrics")]
        {
            self.ring_trims += 1;
        }
    }

    #[inline(always)]
    pub(crate) fn record_ring_underrun(&mut self) {
        #[cfg(feature = "perf-metrics")]
        {
            self.ring_underruns += 1;
        }
    }

    #[inline(always)]
    pub(crate) fn record_tick(&mut self, _start: PerfStamp, _overrun: bool) {
        #[cfg(feature = "perf-metrics")]
        {
            self.tick_hist.record_duration(_start.elapsed());
            if _overrun {
                self.overruns += 1;
            }
            let elapsed = self.window_start.elapsed();
            if elapsed >= REPORT_INTERVAL {
                let secs = elapsed.as_secs_f64().max(1e-6);
                let hz = self.tick_hist.count() as f64 / secs;
                info!(
                    target: "dsmaster::perf",
                    subsystem = "bt-audio",
                    ticks = self.tick_hist.count(),
                    hz = format_args!("{hz:.1}"),
                    work_p50_us = self.tick_hist.quantile_us(0.50),
                    work_p95_us = self.tick_hist.quantile_us(0.95),
                    work_p99_us = self.tick_hist.quantile_us(0.99),
                    work_max_us = self.tick_hist.max_us(),
                    overruns = self.overruns,
                    ring_trims = self.ring_trims,
                    ring_underruns = self.ring_underruns,
                    "perf summary"
                );
                self.tick_hist.reset();
                self.overruns = 0;
                self.ring_trims = 0;
                self.ring_underruns = 0;
                self.window_start = Instant::now();
            }
        }
    }
}

// ============================================================================
// 3. 3D software rasterizer (`ds-gyro-render`)
// ============================================================================

#[cfg(feature = "perf-metrics")]
static GYRO_SKIPPED_SAME_POSE: AtomicU64 = AtomicU64::new(0);

#[inline(always)]
pub(crate) fn record_gyro_pose_skipped() {
    #[cfg(feature = "perf-metrics")]
    {
        GYRO_SKIPPED_SAME_POSE.fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(feature = "perf-metrics")]
pub(crate) struct GyroRenderPerf {
    window_start: Instant,
    raster_hist: LatencyHist,
    total_hist: LatencyHist,
    last_w: u32,
    last_h: u32,
    last_ss: u32,
}

#[cfg(not(feature = "perf-metrics"))]
pub(crate) struct GyroRenderPerf;

impl GyroRenderPerf {
    #[inline(always)]
    pub(crate) fn new() -> Self {
        #[cfg(feature = "perf-metrics")]
        {
            Self {
                window_start: Instant::now(),
                raster_hist: LatencyHist::new(),
                total_hist: LatencyHist::new(),
                last_w: 0,
                last_h: 0,
                last_ss: 0,
            }
        }
        #[cfg(not(feature = "perf-metrics"))]
        {
            Self
        }
    }

    #[inline(always)]
    pub(crate) fn mark(&self) -> PerfStamp {
        PerfStamp::now()
    }

    #[inline(always)]
    pub(crate) fn record_frame(
        &mut self,
        _start: PerfStamp,
        _after_raster: PerfStamp,
        _w: u32,
        _h: u32,
        _ss: u32,
    ) {
        #[cfg(feature = "perf-metrics")]
        {
            let total = _start.elapsed();
            let raster = _after_raster.0.saturating_duration_since(_start.0);
            self.raster_hist.record_duration(raster);
            self.total_hist.record_duration(total);
            self.last_w = _w;
            self.last_h = _h;
            self.last_ss = _ss;

            let elapsed = self.window_start.elapsed();
            if elapsed >= REPORT_INTERVAL {
                let secs = elapsed.as_secs_f64().max(1e-6);
                let fps = self.total_hist.count() as f64 / secs;
                let skipped = GYRO_SKIPPED_SAME_POSE.swap(0, Ordering::Relaxed);
                info!(
                    target: "dsmaster::perf",
                    subsystem = "gyro-render",
                    rendered = self.total_hist.count(),
                    fps = format_args!("{fps:.1}"),
                    skipped_same_pose = skipped,
                    size = format_args!("{}x{}@{}x", self.last_w, self.last_h, self.last_ss),
                    raster_p50_us = self.raster_hist.quantile_us(0.50),
                    raster_p99_us = self.raster_hist.quantile_us(0.99),
                    total_p99_us = self.total_hist.quantile_us(0.99),
                    total_max_us = self.total_hist.max_us(),
                    "perf summary"
                );
                self.raster_hist.reset();
                self.total_hist.reset();
                self.window_start = Instant::now();
            }
        }
    }
}

// ============================================================================
// 4. GPUI main UI render loop (`DsMasterView::render`)
// ============================================================================

#[cfg(feature = "perf-metrics")]
struct UiPerfState {
    window_start: Instant,
    render_hist: LatencyHist,
    animated_frames: u64,
}

#[cfg(feature = "perf-metrics")]
thread_local! {
    static UI_PERF: std::cell::RefCell<UiPerfState> = std::cell::RefCell::new(UiPerfState {
        window_start: Instant::now(),
        render_hist: LatencyHist::new(),
        animated_frames: 0,
    });
}

#[cfg(feature = "perf-metrics")]
pub(crate) struct UiRenderGuard {
    start: Instant,
    animated: bool,
}

#[cfg(not(feature = "perf-metrics"))]
pub(crate) struct UiRenderGuard;

impl UiRenderGuard {
    #[inline(always)]
    pub(crate) fn mark_animated(&mut self) {
        #[cfg(feature = "perf-metrics")]
        {
            self.animated = true;
        }
    }
}

#[cfg(feature = "perf-metrics")]
impl Drop for UiRenderGuard {
    fn drop(&mut self) {
        let dur = self.start.elapsed();
        let animated = self.animated;
        UI_PERF.with(|cell| {
            let mut st = cell.borrow_mut();
            st.render_hist.record_duration(dur);
            if animated {
                st.animated_frames += 1;
            }
            let elapsed = st.window_start.elapsed();
            if elapsed >= REPORT_INTERVAL {
                let secs = elapsed.as_secs_f64().max(1e-6);
                let fps = st.render_hist.count() as f64 / secs;
                info!(
                    target: "dsmaster::perf",
                    subsystem = "ui-render",
                    frames = st.render_hist.count(),
                    fps = format_args!("{fps:.1}"),
                    animated_frames = st.animated_frames,
                    render_p50_us = st.render_hist.quantile_us(0.50),
                    render_p95_us = st.render_hist.quantile_us(0.95),
                    render_p99_us = st.render_hist.quantile_us(0.99),
                    render_max_us = st.render_hist.max_us(),
                    "perf summary"
                );
                st.render_hist.reset();
                st.animated_frames = 0;
                st.window_start = Instant::now();
            }
        });
    }
}

#[inline(always)]
pub(crate) fn ui_render_scope() -> UiRenderGuard {
    #[cfg(feature = "perf-metrics")]
    {
        UiRenderGuard {
            start: Instant::now(),
            animated: false,
        }
    }
    #[cfg(not(feature = "perf-metrics"))]
    {
        UiRenderGuard
    }
}

/// Zero-sized timestamp handle when `perf-metrics` is disabled.
#[derive(Clone, Copy)]
pub(crate) struct PerfStamp(#[cfg(feature = "perf-metrics")] Instant);

impl PerfStamp {
    #[inline(always)]
    pub(crate) fn now() -> Self {
        #[cfg(feature = "perf-metrics")]
        {
            Self(Instant::now())
        }
        #[cfg(not(feature = "perf-metrics"))]
        {
            Self()
        }
    }

    #[cfg(feature = "perf-metrics")]
    #[inline(always)]
    fn elapsed(self) -> Duration {
        self.0.elapsed()
    }
}

// ============================================================================
// Tests & Offline Microbenchmarks
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latency_hist_percentiles_and_reset() {
        let mut h = LatencyHist::new();
        assert_eq!(h.count(), 0);
        assert_eq!(h.quantile_us(0.5), 0);

        for us in 1..=100u64 {
            h.record_us(us);
        }
        assert_eq!(h.count(), 100);
        assert_eq!(h.min_us(), 1);
        assert_eq!(h.max_us(), 100);
        assert_eq!(h.quantile_us(0.50), 50);
        assert_eq!(h.quantile_us(0.95), 95);
        assert_eq!(h.quantile_us(0.99), 99);

        // Exercise coarser buckets up to >1s.
        for us in [250, 2_500, 25_000, 250_000, 1_500_000] {
            h.record_us(us);
        }
        assert_eq!(h.max_us(), 1_500_000);
        assert!(h.quantile_us(0.99) >= 250_000);

        h.reset();
        assert_eq!(h.count(), 0);
        assert_eq!(h.max_us(), 0);
    }

    fn bench_loop<F: FnMut()>(name: &str, warmup: usize, iters: usize, budget_us: Option<f64>, mut f: F) {
        for _ in 0..warmup {
            f();
        }
        let mut hist = LatencyHist::new();
        let total_start = Instant::now();
        for _ in 0..iters {
            let t0 = Instant::now();
            f();
            hist.record_duration(t0.elapsed());
        }
        let total = total_start.elapsed();
        let avg_ns = total.as_nanos() as f64 / iters as f64;
        let avg_us = avg_ns / 1_000.0;
        let budget_str = match budget_us {
            Some(b) => format!("{:6.2}% of {:>6.1} µs", (avg_us / b) * 100.0, b),
            None => String::from("-"),
        };
        println!(
            "{name:<40} | avg {avg_us:>9.3} µs ({avg_ns:>9.1} ns) | p50 {:>6} µs | p99 {:>6} µs | max {:>6} µs | {budget_str}",
            hist.quantile_us(0.50),
            hist.quantile_us(0.99),
            hist.max_us(),
        );
    }

    /// Runs offline benchmarks for DSMaster's hot CPU kernels (protocol, processing, IMU,
    /// BT audio DSP + Opus, and 3D software rasterizer).
    ///
    /// Invoke with release optimizations:
    /// `cargo test --profile profiling -- --ignored --nocapture perf_bench_all`
    #[test]
    #[ignore = "performance benchmark; run with: cargo test --profile profiling -- --ignored --nocapture perf_bench_all"]
    fn perf_bench_all() {
        use std::hint::black_box;

        use crate::engine::bt_audio::{StereoBiquadLpf, create_ds5_opus_encoder};
        use crate::engine::imu::{OrientationFilter, Quat};
        use crate::engine::processing::process_input;
        use crate::engine::profile::{ControllerProfile, DeadzoneShape, ResponseCurve};
        use crate::protocol::constants::{
            DS_BT_AUDIO_BUFFER_LEN_DEFAULT, DS_BT_AUDIO_OPUS_BYTES, DS_BT_HAPTICS_PCM_BYTES,
            DS_INPUT_REPORT_BT, DS_INPUT_REPORT_BT_SIZE, DS_INPUT_REPORT_USB_SIZE,
            DS_OUTPUT_REPORT_BT_AUDIO_SIZE, DS_OUTPUT_REPORT_BT_SIZE, DS_OUTPUT_REPORT_USB_MIN_SIZE,
            PS_INPUT_CRC32_SEED, crc32_with_seed,
        };
        use crate::protocol::input::{TouchPoint, encode_usb_input_report};
        use crate::protocol::{
            AdaptiveTriggerEffect, BatteryStatus, BtAudioRoute, DPad, DualSenseButtons,
            ImuCalibration, OutputState, RawInputState, Transport, decimate_haptics_48k_to_3k,
            encode_bt_combined_report_35, encode_output_report, fold_stereo_to_mono_in_place,
            parse_input_report, time_compress_512_to_480,
        };
        use crate::ui::gyro_view::raster::{Pose, Renderer};

        println!();
        println!("================ DSMaster Offline Kernel Benchmarks ================");
        println!(
            "{:<40} | {:<29} | {:<9} | {:<9} | {:<9} | budget",
            "kernel", "average", "p50", "p99", "max"
        );
        println!("{}", "-".repeat(126));

        // 1. Protocol parsing & encoding (budget: 1000 µs @ 1000 Hz USB, 2000 µs @ 500 Hz BT)
        let sample_raw = RawInputState {
            left_x: 180,
            left_y: 72,
            right_x: 96,
            right_y: 164,
            l2_analog: 140,
            r2_analog: 220,
            seq_number: 42,
            dpad: DPad::NorthEast,
            buttons: DualSenseButtons::CROSS | DualSenseButtons::R1 | DualSenseButtons::L2_DIGITAL,
            gyro: [412, -880, 125],
            accel: [120, 8192, -310],
            sensor_timestamp: 123_456,
            touch: [
                TouchPoint {
                    active: true,
                    id: 1,
                    x: 960,
                    y: 540,
                },
                TouchPoint::default(),
            ],
            battery_percent: 80,
            battery_status: BatteryStatus::Discharging,
            headphone_connected: true,
            mic_connected: true,
            mic_muted_hw: false,
        };
        let mut usb_in = [0u8; DS_INPUT_REPORT_USB_SIZE];
        encode_usb_input_report(&sample_raw, &mut usb_in);

        let mut bt_in = [0u8; DS_INPUT_REPORT_BT_SIZE];
        bt_in[0] = DS_INPUT_REPORT_BT;
        bt_in[1] = 0x00;
        bt_in[2..65].copy_from_slice(&usb_in[1..64]);
        let crc = crc32_with_seed(PS_INPUT_CRC32_SEED, &bt_in[0..74]);
        bt_in[74..78].copy_from_slice(&crc.to_le_bytes());

        bench_loop("protocol::parse_input_report (USB 64B)", 1_000, 100_000, Some(1_000.0), || {
            black_box(parse_input_report(black_box(&usb_in), Transport::Usb, true).unwrap());
        });
        bench_loop("protocol::parse_input_report (BT 78B)", 1_000, 100_000, Some(2_000.0), || {
            black_box(parse_input_report(black_box(&bt_in), Transport::Bluetooth, true).unwrap());
        });

        let out_state = OutputState {
            update_rumble: true,
            motor_left: 160,
            motor_right: 90,
            update_lightbar: true,
            lightbar_rgb: [0, 112, 255],
            update_left_trigger: true,
            left_trigger: AdaptiveTriggerEffect::Weapon {
                start_position: 2,
                end_position: 6,
                strength: 6,
            },
            update_right_trigger: true,
            right_trigger: AdaptiveTriggerEffect::Vibration {
                position: 3,
                amplitude: 5,
                frequency: 40,
            },
            ..Default::default()
        };
        let mut usb_out = [0u8; DS_OUTPUT_REPORT_USB_MIN_SIZE];
        let mut bt_out = [0u8; DS_OUTPUT_REPORT_BT_SIZE];
        let mut seq = 0u8;
        bench_loop("protocol::encode_output_report (USB)", 1_000, 100_000, Some(1_000.0), || {
            black_box(encode_output_report(black_box(&out_state), Transport::Usb, seq, &mut usb_out).unwrap());
            seq = seq.wrapping_add(1);
        });
        bench_loop("protocol::encode_output_report (BT+CRC)", 1_000, 100_000, Some(2_000.0), || {
            black_box(encode_output_report(black_box(&out_state), Transport::Bluetooth, seq, &mut bt_out).unwrap());
            seq = seq.wrapping_add(1);
        });

        // 2. Engine input processing + IMU orientation fusion
        let cal = ImuCalibration::default();
        let mut prof = ControllerProfile::default();
        prof.left_stick.shape = DeadzoneShape::Radial;
        prof.left_stick.curve = ResponseCurve::Cubic;
        prof.right_stick.shape = DeadzoneShape::Radial;
        prof.right_stick.curve = ResponseCurve::Aggressive;

        bench_loop("engine::process_input (radial+curves)", 1_000, 100_000, Some(1_000.0), || {
            black_box(process_input(black_box(&sample_raw), black_box(&cal), black_box(&prof)));
        });

        let mut imu_filter = OrientationFilter::new();
        bench_loop("engine::imu::OrientationFilter::update", 1_000, 100_000, Some(1_000.0), || {
            imu_filter.update(black_box([18.5, -42.0, 9.2]), black_box([0.04, 0.98, -0.06]), 0.001);
            black_box(imu_filter.quat());
        });

        // 3. Bluetooth audio DSP + Opus encode + packet pack (hard deadline: 10,667 µs)
        let mut pcm_512 = [0.0f32; 512 * 2];
        for i in 0..512 {
            let t = i as f32 / 48_000.0;
            pcm_512[i * 2] = (2.0 * std::f32::consts::PI * 220.0 * t).sin() * 0.5;
            pcm_512[i * 2 + 1] = (2.0 * std::f32::consts::PI * 330.0 * t).cos() * 0.5;
        }
        let mut lpf = StereoBiquadLpf::new(48_000.0, 200.0);
        let mut work_512 = pcm_512;
        let mut spk_480 = [0.0f32; 480 * 2];
        let mut hap_64 = [0u8; DS_BT_HAPTICS_PCM_BYTES];
        let mut opus_enc = create_ds5_opus_encoder().expect("opus encoder");
        let mut opus_out = [0u8; DS_BT_AUDIO_OPUS_BYTES];
        let mut bt_audio_pkt = [0u8; DS_OUTPUT_REPORT_BT_AUDIO_SIZE];

        bench_loop("bt_audio::dsp (lpf+compress+decimate)", 200, 10_000, Some(10_667.0), || {
            work_512.copy_from_slice(&pcm_512);
            lpf.process_in_place(&mut work_512);
            decimate_haptics_48k_to_3k(&work_512, 1.0, &mut hap_64);
            time_compress_512_to_480(&pcm_512, &mut spk_480);
            fold_stereo_to_mono_in_place(&mut spk_480);
            black_box((hap_64[0], spk_480[0]));
        });

        bench_loop("bt_audio::full_tick (dsp+opus+pkt35)", 50, 1_000, Some(10_667.0), || {
            work_512.copy_from_slice(&pcm_512);
            lpf.process_in_place(&mut work_512);
            decimate_haptics_48k_to_3k(&work_512, 1.0, &mut hap_64);
            time_compress_512_to_480(&pcm_512, &mut spk_480);
            fold_stereo_to_mono_in_place(&mut spk_480);
            let n = opus_enc.encode(&spk_480, 480, &mut opus_out).unwrap();
            let sz = encode_bt_combined_report_35(
                seq & 0x0F,
                seq,
                DS_BT_AUDIO_BUFFER_LEN_DEFAULT,
                false,
                BtAudioRoute::Speaker,
                &hap_64,
                &opus_out[..n],
                &mut bt_audio_pkt,
            )
            .unwrap();
            seq = seq.wrapping_add(1);
            black_box(sz);
        });

        // 4. 3D software rasterizer + BGRA swizzle (budget: 14,000 µs MIN_FRAME_INTERVAL)
        let mut renderer = Renderer::new();
        let deg = std::f32::consts::PI / 180.0;
        let pose = Pose {
            orientation: Quat::from_ypr(-35.0 * deg, 20.0 * deg, -25.0 * deg),
            left_stick: [220, 40],
            right_stick: [64, 192],
            l2: 180,
            r2: 255,
            buttons: DualSenseButtons::CROSS | DualSenseButtons::CIRCLE,
            lightbar: Some([0.23, 0.51, 0.96]),
            ..Pose::default()
        };

        for (label, w, h, ss) in [
            ("gyro_3d::render+bgra (480x300 @3x)", 480u32, 300u32, 3u32),
            ("gyro_3d::render+bgra (640x480 @2x)", 640u32, 480u32, 2u32),
            ("gyro_3d::render+bgra (960x600 @2x)", 960u32, 600u32, 2u32),
            ("gyro_3d::render+bgra (1200x750 @1x)", 1200u32, 750u32, 1u32),
        ] {
            bench_loop(label, 5, 30, Some(14_000.0), || {
                let bgra = renderer.render_bgra(black_box(&pose), w, h, ss);
                black_box(bgra.len());
            });
        }
        println!("====================================================================");
    }
}
