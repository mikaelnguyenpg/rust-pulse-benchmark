import { useEffect, useRef, useState } from "react";
import reactLogo from "./assets/react.svg";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

interface Particle {
  x: number;
  y: number;
}

interface SysStats {
  cpu_usage: number;
  memory_mb: number;
}

function App() {
  const [data, setData] = useState<{ particles: any[], stats: any }>({ particles: [], stats: { cpu_usage: 0, memory_mb: 0 } });
  const [fps, setFps] = useState(0);
  const [latency, setLatency] = useState(0);
  const frames = useRef(0);
  const lastSec = useRef(performance.now());

  useEffect(() => {
    let frameId: number;

    const fetchFrame = async () => {
      const start = performance.now();
      const [particles, stats]: any = await invoke("get_data");
      setLatency(performance.now() - start);

      setData({ particles, stats });
      frames.current++;

      const now = performance.now();
      const elapsed = now - lastSec.current;
      if (elapsed >= 1000) {
        setFps(Math.round((frames.current * 1000) / elapsed));
        frames.current = 0;
        lastSec.current = now;
      }

      frameId = requestAnimationFrame(fetchFrame);
    }

    fetchFrame();
    return () => {
      cancelAnimationFrame(frameId);
    };
  }, []);

  return (
    <main className="container">
      <h1>Tauri + React (JSON Bridge)</h1>
      <div className="stats">
        <p>FPS: {fps} | Latency: {latency.toFixed(2)}ms</p>
        <p>CPU: {data.stats.cpu_usage.toFixed(1)}% | RAM: {data.stats.memory_mb.toFixed(1)}MB</p>
      </div>

      <svg width="800" height="600" className="canvas">
        {data.particles.map((p, i) => (
          <circle key={i} cx={p.x} cy={p.y} r={2} fill="#61dafb" />
        ))}
      </svg>
    </main>
  );
}

export default App;
