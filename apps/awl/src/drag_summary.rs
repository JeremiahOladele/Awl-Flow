use std::io::Write;
use std::time::Instant;

pub struct Summary {
    started: Instant,
    cpu: Vec<u64>,
    wall: Vec<u64>,
    pub regions: u64,
    pub rebuilds: u64,
    pub position_rebuilds: u64,
    pub contours: u64,
    pub preparation_us: u64,
    pub region_us: u64,
    pub submission_us: u64,
}

impl Summary {
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
            cpu: Vec::new(),
            wall: Vec::new(),
            regions: 0,
            rebuilds: 0,
            position_rebuilds: 0,
            contours: 0,
            preparation_us: 0,
            region_us: 0,
            submission_us: 0,
        }
    }

    pub fn record(&mut self, elapsed: u128, present_wait: u128) {
        self.wall.push((elapsed / 1000) as u64);
        self.cpu
            .push((elapsed.saturating_sub(present_wait) / 1000) as u64);
    }

    pub fn write(mut self, log: &mut impl Write, monitor: usize, width: i32, height: i32) {
        self.cpu.sort_unstable();
        self.wall.sort_unstable();
        let n = self.cpu.len();
        if n == 0 {
            return;
        }
        let median = (n.div_ceil(2) - 1).min(n - 1);
        let p99 = (n.saturating_mul(99).div_ceil(100) - 1).min(n - 1);
        let _ = writeln!(
            log,
            "drag_summary monitor={monitor} resolution={width}x{height} updates={n} cpu_median_us={} cpu_p99_us={} cpu_max_us={} wall_median_us={} wall_p99_us={} region_reinstalls={} strip_rebuilds={} position_rebuilds={} contour_extractions={} preparation_us_total={} region_us_total={} submission_us_total={} gesture_ms={}",
            self.cpu[median],
            self.cpu[p99],
            self.cpu[n - 1],
            self.wall[median],
            self.wall[p99],
            self.regions,
            self.rebuilds,
            self.position_rebuilds,
            self.contours,
            self.preparation_us,
            self.region_us,
            self.submission_us,
            self.started.elapsed().as_millis()
        );
    }
}
