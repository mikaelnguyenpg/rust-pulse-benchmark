import { useEffect, useRef, useState } from "react";
import reactLogo from "./assets/react.svg";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

interface Particle {
  x: number;
  y: number;
}

function App() {
  const [particles, setParticles] = useState<Particle[]>([]);
  const [fps, setFps] = useState(0);
  const [bridgeLatency, setBridgeLatency] = useState(0);

  const frames = useRef(0);
  const lastFpsUpdate = useRef(performance.now());

  useEffect(() => {
    let frameId: number;

    const fetchFrame = async () => {
      const startBridge = performance.now();
      const data: Particle[] = await invoke("get_next_frame");

      const endBridge = performance.now();
      setBridgeLatency(endBridge - startBridge);

      setParticles(data);
      frames.current++;

      const now = performance.now();
      const elapsed = now - lastFpsUpdate.current;
      if (elapsed > 1000) {
        setFps(Math.round((frames.current * 1000)/ elapsed));
        frames.current = 0;
        lastFpsUpdate.current = now;
      }

      frameId = requestAnimationFrame(fetchFrame);
    }

    fetchFrame();
    return () => cancelAnimationFrame(frameId);
  }, []);

  return (
    <main className="container">
      <h1>Tauri + React (JSON Bridge)</h1>
      <p>FPS: <b style={{color: fps < 30 ? 'red' : 'green'}}>{fps}</b></p>

      <svg width="800" height="600" style={{background: "#1a1a1a", border: "2px solid #61dafb"}}>
        {particles.map((p, i) => (
          <circle key={i} cx={p.x} cy={p.y} r={2} fill="#61dafb" />
        ))}
      </svg>
    </main>
  );
}

export default App;
