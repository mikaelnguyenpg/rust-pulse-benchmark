use serde::{Deserialize, Serialize};
use sysinfo::{Pid, System};

#[derive(Serialize, Deserialize, Clone, Debug, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

pub struct Simulation {
    pub particles: Vec<Particle>,
    width: f32,
    height: f32,
}

impl Simulation {
    pub fn new(count: usize, width: f32, height: f32) -> Self {
        let particles = (0..count)
            .map(|i| Particle {
                x: (i as f32 / 100.0) * (width / 100.0),
                y: (i as f32 / 100.0) * (height / 100.0),
                vx: 2.0,
                vy: 2.0,
            })
            .collect();

        Self {
            particles,
            width,
            height,
        }
    }

    pub fn update(&mut self) {
        for p in &mut self.particles {
            p.x += p.vx;
            p.y += p.vy;

            if p.x < 0.0 || p.x > self.width {
                p.vx *= -1.0;
            }
            if p.y < 0.0 || p.y > self.height {
                p.vy *= -1.0;
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct SysStats {
    pub cpu_usage: f32,
    pub memory_mb: f64,
}

pub struct MetricsCollector {
    sys: System,
    pid: Pid,
}

impl MetricsCollector {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        let pid = sysinfo::get_current_pid().expect("PID failed");
        sys.refresh_process(pid);
        Self { sys, pid }
    }

    pub fn collect(&mut self) -> SysStats {
        self.sys.refresh_process(self.pid);
        if let Some(process) = self.sys.process(self.pid) {
            SysStats {
                cpu_usage: process.cpu_usage(),
                memory_mb: process.memory() as f64 / 1024.0 / 1024.0,
            }
        } else {
            SysStats::default()
        }
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
